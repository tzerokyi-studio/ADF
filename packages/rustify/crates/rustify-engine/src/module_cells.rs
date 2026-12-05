
use crate::module_graph::{GraphEdgeKind, ModuleGraph, ModuleSource};
use oxc_allocator::Allocator;
use oxc_ast::ast::{BindingPattern, Declaration, Statement as AstStmt, VariableDeclarationKind};
use oxc_parser::Parser;
use oxc_span::SourceType;
use rustify_core::ir::SymbolId;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const MODULE_CELLS_SCHEMA: &str = "rustify/module-cells@1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LexicalCellKind {
    Const,
    Let,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LexicalCell {
    pub source: String,
    pub name: String,
    pub symbol: SymbolId,
    pub kind: LexicalCellKind,
    pub exported: bool,
    pub tdz_at_instantiation: bool,
    pub has_initializer: bool,
    pub has_type_annotation: bool,
    pub source_offset: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CellAliasKind {
    NamedImport,
    NamespaceMember,
    NamedReexport,
    StarReexport,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellAlias {
    pub source: String,
    pub local: String,
    pub origin_module: String,
    pub origin_name: String,
    pub origin_symbol: SymbolId,
    pub kind: CellAliasKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleCellInventory {
    pub schema: String,
    pub cells: Vec<LexicalCell>,
    pub aliases: Vec<CellAlias>,
    pub exported_cell_symbols: BTreeMap<String, BTreeMap<String, SymbolId>>,
    pub blockers: Vec<String>,
    pub native_cell_lowering_supported: bool,
    pub runtime_initialization_verified: bool,
}

impl Default for ModuleCellInventory {
    fn default() -> Self {
        Self {
            schema: MODULE_CELLS_SCHEMA.into(),
            cells: Vec::new(),
            aliases: Vec::new(),
            exported_cell_symbols: BTreeMap::new(),
            blockers: Vec::new(),
            native_cell_lowering_supported: false,
            runtime_initialization_verified: false,
        }
    }
}

#[must_use]
pub fn inspect_module_cells(
    units: &[ModuleSource<'_>],
    graph: &ModuleGraph,
) -> ModuleCellInventory {
    let mut result = ModuleCellInventory::default();
    let mut source_files = BTreeSet::new();
    for unit in units {
        if !source_files.insert(unit.path) {
            result
                .blockers
                .push(format!("duplicate source {:?}", unit.path));
            continue;
        }
        let Ok(mode) = SourceType::from_path(unit.path) else {
            result
                .blockers
                .push(format!("cannot parse cell declarations in {:?}", unit.path));
            continue;
        };
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, unit.content, mode).parse();
        if !parsed.diagnostics.is_empty() {
            result
                .blockers
                .push(format!("invalid syntax in {:?}", unit.path));
            continue;
        }
        let mut seen = BTreeSet::new();
        for stmt in &parsed.program.body {
            let declaration = match stmt {
                AstStmt::VariableDeclaration(value) => Some((value.as_ref(), false)),
                AstStmt::ExportDeclaration(export) => match &export.declaration {
                    Declaration::VariableDeclaration(value) => Some((value.as_ref(), true)),
                    _ => None,
                },
                _ => None,
            };
            let Some((declaration, exported)) = declaration else {
                continue;
            };
            let kind = match declaration.kind {
                VariableDeclarationKind::Const => LexicalCellKind::Const,
                VariableDeclarationKind::Let => LexicalCellKind::Let,
                _ => {
                    result.blockers.push(format!(
                        "{:?}: var/using module bindings require separate lifetime semantics",
                        unit.path
                    ));
                    continue;
                }
            };
            if declaration.declare {
                result.blockers.push(format!(
                    "{:?}: ambient module cell has no runtime implementation",
                    unit.path
                ));
                continue;
            }
            for binding in &declaration.declarations {
                let BindingPattern::BindingIdentifier(id) = &binding.id else {
                    result.blockers.push(format!(
                        "{:?}: destructured module cells not yet tracked",
                        unit.path
                    ));
                    continue;
                };
                let name = id.name.to_string();
                if !seen.insert(name.clone()) {
                    result
                        .blockers
                        .push(format!("{:?}: duplicate module cell {name}", unit.path));
                    continue;
                }
                if kind == LexicalCellKind::Const && binding.init.is_none() {
                    result
                        .blockers
                        .push(format!("{:?}: uninitialized const {name}", unit.path));
                }
                let symbol = SymbolId(format!("{}::{name}::module-cell", unit.path));
                if exported {
                    result
                        .exported_cell_symbols
                        .entry(unit.path.to_owned())
                        .or_default()
                        .insert(name.clone(), symbol.clone());
                }
                result.cells.push(LexicalCell {
                    source: unit.path.to_owned(),
                    name,
                    symbol,
                    kind: kind.clone(),
                    exported,
                    tdz_at_instantiation: true,
                    has_initializer: binding.init.is_some(),
                    has_type_annotation: binding.type_annotation.is_some(),
                    source_offset: binding.span.start,
                });
            }
        }
    }

    let steps = graph.modules.len().saturating_add(1);
    for _ in 0..steps {
        let mut changed = false;
        for edge in &graph.edges {
            let Some(target) = edge.resolved.as_ref() else {
                continue;
            };
            let target_exports = result
                .exported_cell_symbols
                .get(target)
                .cloned()
                .unwrap_or_default();
            let source_exports = result
                .exported_cell_symbols
                .entry(edge.source.clone())
                .or_default();
            let candidates = match edge.kind {
                GraphEdgeKind::NamedReexport => edge
                    .named_reexports
                    .iter()
                    .filter_map(|binding| {
                        target_exports
                            .get(&binding.imported)
                            .map(|symbol| (binding.exported.clone(), symbol.clone()))
                    })
                    .collect::<Vec<_>>(),
                GraphEdgeKind::StarReexport => target_exports
                    .into_iter()
                    .filter(|(name, _)| name != "default")
                    .collect::<Vec<_>>(),
                GraphEdgeKind::Import => Vec::new(),
            };
            for (name, symbol) in candidates {
                match source_exports.get(&name) {
                    Some(existing) if existing != &symbol => {
                        let diagnostic =
                            format!("{:?}: conflicting lexical cell export {name}", edge.source);
                        if !result.blockers.contains(&diagnostic) {
                            result.blockers.push(diagnostic);
                        }
                    }
                    Some(_) => {}
                    None => {
                        source_exports.insert(name, symbol);
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }

    for edge in &graph.edges {
        let Some(target) = edge.resolved.as_ref() else {
            continue;
        };
        let target_exports = result
            .exported_cell_symbols
            .get(target)
            .cloned()
            .unwrap_or_default();
        let mut alias = |imported: &str, local: &str, kind: CellAliasKind| {
            if let Some(symbol) = target_exports.get(imported) {
                let suffix = symbol.0.strip_suffix("::module-cell").unwrap_or_default();
                let (origin_module, origin_name) = suffix.rsplit_once("::").unwrap_or(("", ""));
                result.aliases.push(CellAlias {
                    source: edge.source.clone(),
                    local: local.to_owned(),
                    origin_module: origin_module.to_owned(),
                    origin_name: origin_name.to_owned(),
                    origin_symbol: symbol.clone(),
                    kind,
                });
            }
        };
        match edge.kind {
            GraphEdgeKind::Import => {
                for item in &edge.named_imports {
                    alias(&item.imported, &item.local, CellAliasKind::NamedImport);
                }
                for ns in &edge.namespace_imports {
                    for exported in target_exports.keys() {
                        alias(
                            exported,
                            &format!("{ns}.{exported}"),
                            CellAliasKind::NamespaceMember,
                        );
                    }
                }
            }
            GraphEdgeKind::NamedReexport => {
                for item in &edge.named_reexports {
                    alias(&item.imported, &item.exported, CellAliasKind::NamedReexport);
                }
            }
            GraphEdgeKind::StarReexport => {
                for exported in target_exports
                    .keys()
                    .filter(|name| name.as_str() != "default")
                {
                    alias(exported, exported, CellAliasKind::StarReexport);
                }
            }
        }
    }
    result.cells.sort_by(|a, b| {
        (&a.source, a.source_offset, &a.name).cmp(&(&b.source, b.source_offset, &b.name))
    });
    result.aliases.sort_by(|a, b| {
        (&a.source, &a.local, &a.origin_symbol.0).cmp(&(&b.source, &b.local, &b.origin_symbol.0))
    });
    result.blockers.sort();
    result
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CellValue {
    Undefined,
    NumberBits(u64),
    Boolean(bool),
    Utf16(Vec<u16>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellAccessError {
    UnknownBinding,
    TemporalDeadZone,
    AlreadyInitialized,
    ImmutableBinding,
    ImportedBindingReadOnly,
}

#[derive(Debug)]
struct CellSlot {
    mutable: bool,
    value: Option<CellValue>,
}

#[derive(Debug)]
pub struct ModuleCellState {
    owners: BTreeMap<(String, String), SymbolId>,
    slots: BTreeMap<SymbolId, CellSlot>,
    aliases: BTreeMap<(String, String), SymbolId>,
}

impl ModuleCellState {
    pub fn from_inventory(inventory: &ModuleCellInventory) -> Result<Self, String> {
        if !inventory.blockers.is_empty() {
            return Err("lexical cell inventory is incomplete".into());
        }
        let mut owners = BTreeMap::new();
        let mut slots = BTreeMap::new();
        for cell in &inventory.cells {
            if owners
                .insert(
                    (cell.source.clone(), cell.name.clone()),
                    cell.symbol.clone(),
                )
                .is_some()
                || slots
                    .insert(
                        cell.symbol.clone(),
                        CellSlot {
                            mutable: matches!(cell.kind, LexicalCellKind::Let),
                            value: None,
                        },
                    )
                    .is_some()
            {
                return Err("duplicate original lexical cell identity".into());
            }
        }
        let mut aliases = BTreeMap::new();
        for alias in &inventory.aliases {
            if !slots.contains_key(&alias.origin_symbol) {
                return Err(format!("alias {} lacks a source-owned cell", alias.local));
            }
            if aliases
                .insert(
                    (alias.source.clone(), alias.local.clone()),
                    alias.origin_symbol.clone(),
                )
                .is_some()
            {
                return Err(format!(
                    "duplicate live cell alias {} in {}",
                    alias.local, alias.source
                ));
            }
        }
        Ok(Self {
            owners,
            slots,
            aliases,
        })
    }

    fn owner_symbol(&self, source: &str, name: &str) -> Result<&SymbolId, CellAccessError> {
        self.owners
            .get(&(source.to_owned(), name.to_owned()))
            .ok_or(CellAccessError::UnknownBinding)
    }

    pub fn initialize_owner(
        &mut self,
        source: &str,
        name: &str,
        value: CellValue,
    ) -> Result<(), CellAccessError> {
        let symbol = self.owner_symbol(source, name)?.clone();
        let slot = self
            .slots
            .get_mut(&symbol)
            .ok_or(CellAccessError::UnknownBinding)?;
        if slot.value.is_some() {
            return Err(CellAccessError::AlreadyInitialized);
        }
        slot.value = Some(value);
        Ok(())
    }

    pub fn assign_owner(
        &mut self,
        source: &str,
        name: &str,
        value: CellValue,
    ) -> Result<(), CellAccessError> {
        let symbol = self.owner_symbol(source, name)?.clone();
        let slot = self
            .slots
            .get_mut(&symbol)
            .ok_or(CellAccessError::UnknownBinding)?;
        if slot.value.is_none() {
            return Err(CellAccessError::TemporalDeadZone);
        }
        if !slot.mutable {
            return Err(CellAccessError::ImmutableBinding);
        }
        slot.value = Some(value);
        Ok(())
    }

    pub fn read_owner(&self, source: &str, name: &str) -> Result<&CellValue, CellAccessError> {
        let symbol = self.owner_symbol(source, name)?;
        self.slots
            .get(symbol)
            .and_then(|slot| slot.value.as_ref())
            .ok_or(CellAccessError::TemporalDeadZone)
    }

    pub fn read_import(&self, source: &str, local: &str) -> Result<&CellValue, CellAccessError> {
        let symbol = self
            .aliases
            .get(&(source.to_owned(), local.to_owned()))
            .ok_or(CellAccessError::UnknownBinding)?;
        self.slots
            .get(symbol)
            .and_then(|slot| slot.value.as_ref())
            .ok_or(CellAccessError::TemporalDeadZone)
    }

    pub fn assign_import(
        &mut self,
        source: &str,
        local: &str,
        _value: CellValue,
    ) -> Result<(), CellAccessError> {
        if !self
            .aliases
            .contains_key(&(source.to_owned(), local.to_owned()))
        {
            return Err(CellAccessError::UnknownBinding);
        }
        Err(CellAccessError::ImportedBindingReadOnly)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module_graph::inspect_module_graph;

    #[test]
    fn mutable_cell_aliases_retain_original_identity_without_snapshotting() {
        let units = [
            ModuleSource {
                path: "base.ts",
                content: "export let count: number = 0; export const initial: number = 1;",
            },
            ModuleSource {
                path: "barrel.ts",
                content: "export {count as current} from './base';",
            },
            ModuleSource {
                path: "entry.ts",
                content: "import {current as now} from './barrel'; export function read(): number {return now;}",
            },
        ];
        let graph = inspect_module_graph(&units);
        let inventory = inspect_module_cells(&units, &graph);
        assert_eq!(inventory.cells.len(), 2);
        assert_eq!(inventory.aliases.len(), 2);
        assert_eq!(
            inventory
                .cells
                .iter()
                .filter(|cell| cell.kind == LexicalCellKind::Let)
                .count(),
            1
        );
        assert!(inventory.cells.iter().all(|cell| cell.tdz_at_instantiation));
        assert_eq!(
            inventory.exported_cell_symbols["barrel.ts"]["current"],
            inventory.cells[0].symbol
        );
        assert_eq!(
            inventory
                .aliases
                .iter()
                .find(|alias| alias.local == "now")
                .unwrap()
                .origin_symbol,
            inventory.cells[0].symbol
        );
        assert!(!inventory.native_cell_lowering_supported);
        assert!(!inventory.runtime_initialization_verified);
    }

    #[test]
    fn unsafe_hoisted_var_and_destructured_cells_are_reported() {
        let units = [ModuleSource {
            path: "x.ts",
            content: "var old = 1; export const {left} = object; export let value;",
        }];
        let inventory = inspect_module_cells(&units, &inspect_module_graph(&units));
        assert!(
            inventory
                .blockers
                .iter()
                .any(|blocker| blocker.contains("var/using"))
        );
        assert!(
            inventory
                .blockers
                .iter()
                .any(|blocker| blocker.contains("destructured"))
        );
        assert_eq!(inventory.cells.len(), 1);
        assert_eq!(inventory.cells[0].name, "value");
        assert!(!inventory.cells[0].has_initializer);
    }

    #[test]
    fn module_state_live_alias_reads_track_owner_writes_without_snapshots() {
        let units = [
            ModuleSource {
                path: "base.ts",
                content: "export let count: number = 0; export const fixed: number = 1;",
            },
            ModuleSource {
                path: "barrel.ts",
                content: "export {count as current} from './base';",
            },
            ModuleSource {
                path: "entry.ts",
                content: "import {current as now} from './barrel'; export function read(): number {return now;}",
            },
        ];
        let inventory = inspect_module_cells(&units, &inspect_module_graph(&units));
        let mut state = ModuleCellState::from_inventory(&inventory).unwrap();
        assert_eq!(
            state.read_import("entry.ts", "now"),
            Err(CellAccessError::TemporalDeadZone)
        );
        assert_eq!(
            state.assign_owner("base.ts", "count", CellValue::NumberBits(7_f64.to_bits())),
            Err(CellAccessError::TemporalDeadZone)
        );
        state
            .initialize_owner("base.ts", "count", CellValue::NumberBits(0_f64.to_bits()))
            .unwrap();
        assert_eq!(
            state.read_import("entry.ts", "now"),
            Ok(&CellValue::NumberBits(0_f64.to_bits()))
        );
        state
            .assign_owner("base.ts", "count", CellValue::NumberBits(7_f64.to_bits()))
            .unwrap();
        assert_eq!(
            state.read_import("entry.ts", "now"),
            Ok(&CellValue::NumberBits(7_f64.to_bits()))
        );
        assert_eq!(
            state.assign_import("entry.ts", "now", CellValue::NumberBits(10_f64.to_bits())),
            Err(CellAccessError::ImportedBindingReadOnly)
        );
        assert_eq!(
            state.initialize_owner("base.ts", "count", CellValue::NumberBits(1_f64.to_bits())),
            Err(CellAccessError::AlreadyInitialized)
        );
        state
            .initialize_owner("base.ts", "fixed", CellValue::NumberBits(1_f64.to_bits()))
            .unwrap();
        assert_eq!(
            state.assign_owner("base.ts", "fixed", CellValue::NumberBits(2_f64.to_bits())),
            Err(CellAccessError::ImmutableBinding)
        );
    }

    #[test]
    fn module_cell_state_rejects_broken_or_ambiguous_alias_ownership() {
        let units = [
            ModuleSource {
                path: "base.ts",
                content: "export let count: number = 0;",
            },
            ModuleSource {
                path: "entry.ts",
                content: "import {count as now} from './base';",
            },
        ];
        let mut inventory = inspect_module_cells(&units, &inspect_module_graph(&units));
        assert!(ModuleCellState::from_inventory(&inventory).is_ok());
        inventory.aliases[0].origin_symbol = SymbolId("ghost::cell".into());
        assert!(ModuleCellState::from_inventory(&inventory).is_err());
    }

    #[test]
    fn zero_module_cells_remains_explicitly_non_runtime() {
        let units = [ModuleSource {
            path: "math.ts",
            content: "export function plus(n: number): number {return n+1;}",
        }];
        let inventory = inspect_module_cells(&units, &inspect_module_graph(&units));
        assert!(inventory.cells.is_empty());
        assert!(inventory.aliases.is_empty());
        assert!(!inventory.native_cell_lowering_supported);
    }
}
