
use crate::module_cells::{LexicalCellKind, ModuleCellInventory, inspect_module_cells};
use crate::module_graph::{
    AliasRule, GraphEdgeKind, ModuleGraph, ModuleSource, inspect_module_graph_for_numeric_cells,
};
use crate::module_semantics::dependency_first_order;
use crate::project::{has_module_cycle, module_name};
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    AssignmentOperator, AssignmentTarget, BinaryOperator, BindingPattern, Declaration, Expression,
    Function, Statement as AstStmt, UnaryOperator, VariableDeclaration, VariableDeclarationKind,
};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};
use rustify_core::ir::SymbolId;
use rustify_core::{Analysis, SourceLanguage};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::path::Path;

pub const NATIVE_NUMERIC_CELLS_SCHEMA: &str = "rustify/native-numeric-cells@4";

#[must_use]
pub fn native_numeric_module_name(path: &str) -> String {
    module_name(path)
}

const MAX_INITIALIZER_DEPTH: usize = 32;
const MAX_INITIALIZER_NODES: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumericInitializerOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumericInitializerUnaryOperator {
    Plus,
    Negate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumericCellInitializer {
    LiteralBits {
        bits: u64,
    },
    CellReference {
        owner: SymbolId,
    },
    Unary {
        operator: NumericInitializerUnaryOperator,
        value: Box<NumericCellInitializer>,
    },
    Binary {
        operator: NumericInitializerOperator,
        left: Box<NumericCellInitializer>,
        right: Box<NumericCellInitializer>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeNumericCell {
    pub source: String,
    pub name: String,
    pub symbol: SymbolId,
    pub initializer: NumericCellInitializer,
    pub mutable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NativeNumericAction {
    Read { owner: SymbolId },
    AddOwner { owner: SymbolId, amount_bits: u64 },
    SubtractOwner { owner: SymbolId, amount_bits: u64 },
    SetOwner { owner: SymbolId, value_bits: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeNumericFunction {
    pub source: String,
    pub name: String,
    pub action: NativeNumericAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeNumericCellProject {
    pub schema: String,
    pub root: String,
    pub source_files: usize,
    pub graph: ModuleGraph,
    pub cells: ModuleCellInventory,
    pub source_entrypoint: Option<String>,
    #[serde(default)]
    pub candidate_startup_order: Vec<String>,
    #[serde(default)]
    pub entrypoint_startup_order: Vec<String>,
    pub source_paths: Vec<String>,
    pub state: Vec<NativeNumericCell>,
    pub functions: Vec<NativeNumericFunction>,
    pub blockers: Vec<String>,
    pub source_executed: bool,
    pub source_parity_verified: bool,
    pub native_cell_lowering_supported: bool,
    pub runtime_entrypoint_verified: bool,
}

impl NativeNumericCellProject {
    #[must_use]
    pub fn complete(&self) -> bool {
        !self.source_paths.is_empty()
            && !self.state.is_empty()
            && !self.candidate_startup_order.is_empty()
            && !self.functions.is_empty()
            && self.blockers.is_empty()
    }
}

fn numeric_startup_orders(
    graph: &ModuleGraph,
    paths: &[String],
    entry: Option<&str>,
) -> Result<(Vec<String>, Vec<String>), String> {
    if !graph.blockers.is_empty() || graph.modules.len() != paths.len() || paths.is_empty() {
        return Err("numeric module graph is incomplete".into());
    }
    if paths.len() > 256 {
        return Err("numeric module startup dependency depth safety limit (256 files)".into());
    }
    let set = paths.iter().cloned().collect::<BTreeSet<_>>();
    if set.len() != paths.len()
        || graph
            .modules
            .iter()
            .any(|module| !set.contains(&module.path))
        || graph.edges.iter().any(|edge| {
            edge.external
                || !set.contains(&edge.source)
                || edge
                    .resolved
                    .as_ref()
                    .is_none_or(|target| !set.contains(target))
        })
    {
        return Err("numeric module graph contains untrusted source/target links".into());
    }
    let all = dependency_first_order(graph, &set, None)?;
    let reachable = entry.map_or_else(
        || Ok(Vec::new()),
        |selected| dependency_first_order(graph, &set, Some(selected)),
    )?;
    Ok((all, reachable))
}

fn native_ident(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !matches!(
            name,
            "as" | "break"
                | "const"
                | "continue"
                | "crate"
                | "else"
                | "enum"
                | "extern"
                | "false"
                | "fn"
                | "for"
                | "if"
                | "impl"
                | "in"
                | "let"
                | "loop"
                | "match"
                | "mod"
                | "move"
                | "mut"
                | "pub"
                | "ref"
                | "return"
                | "self"
                | "Self"
                | "static"
                | "struct"
                | "super"
                | "trait"
                | "true"
                | "type"
                | "unsafe"
                | "use"
                | "where"
                | "while"
                | "async"
                | "await"
                | "dyn"
                | "try"
                | "union"
                | "gen"
                | "yield"
        )
        && name.len() <= 100
        && !name.starts_with("__rustify")
}

fn number_annotation(text: &str, span: oxc_span::Span) -> bool {
    text.get(span.start as usize..span.end as usize)
        .is_some_and(|value| value.trim() == "number")
}

fn literal_bits(expr: &Expression<'_>) -> Result<u64, String> {
    let Expression::NumericLiteral(number) = expr else {
        return Err("only pure numeric literal initializers and increments supported".into());
    };
    if !number.value.is_finite() {
        return Err("non-finite numeric source literal unsupported".into());
    }
    Ok(number.value.to_bits())
}

fn signed_literal_bits(expr: &Expression<'_>) -> Result<u64, String> {
    let mut current = expr;
    let mut negative = false;
    for _ in 0..=MAX_INITIALIZER_DEPTH {
        match current {
            Expression::NumericLiteral(_) => {
                let bits = literal_bits(current)?;
                return Ok(if negative { bits ^ (1_u64 << 63) } else { bits });
            }
            Expression::UnaryExpression(unary) => {
                match unary.operator {
                    UnaryOperator::UnaryPlus => {}
                    UnaryOperator::UnaryNegation => negative = !negative,
                    _ => return Err("only signed numeric literal updates are supported".into()),
                }
                current = &unary.argument;
            }
            Expression::ParenthesizedExpression(group) => {
                current = &group.expression;
            }
            _ => return Err("mutation value must be a finite signed numeric literal".into()),
        }
    }
    Err("signed numeric literal expression exceeds audited depth limit".into())
}

fn numeric_initializer(
    source: &str,
    expr: &Expression<'_>,
    inventory: &ModuleCellInventory,
) -> Result<NumericCellInitializer, String> {
    let mut nodes = 0;
    lower_numeric_initializer(source, expr, inventory, 0, &mut nodes)
}

fn lower_numeric_initializer(
    source: &str,
    expr: &Expression<'_>,
    inventory: &ModuleCellInventory,
    depth: usize,
    nodes: &mut usize,
) -> Result<NumericCellInitializer, String> {
    if depth > MAX_INITIALIZER_DEPTH || *nodes >= MAX_INITIALIZER_NODES {
        return Err("numeric initializer tree exceeds audited depth/node limit".into());
    }
    *nodes += 1;
    match expr {
        Expression::NumericLiteral(_) => Ok(NumericCellInitializer::LiteralBits {
            bits: literal_bits(expr)?,
        }),
        Expression::Identifier(id) => Ok(NumericCellInitializer::CellReference {
            owner: owner_for(source, id.name.as_str(), inventory)?,
        }),
        Expression::UnaryExpression(unary) => {
            let operator = match unary.operator {
                UnaryOperator::UnaryPlus => NumericInitializerUnaryOperator::Plus,
                UnaryOperator::UnaryNegation => NumericInitializerUnaryOperator::Negate,
                _ => return Err("only numeric unary plus and negation supported".into()),
            };
            Ok(NumericCellInitializer::Unary {
                operator,
                value: Box::new(lower_numeric_initializer(
                    source,
                    &unary.argument,
                    inventory,
                    depth + 1,
                    nodes,
                )?),
            })
        }
        Expression::ParenthesizedExpression(group) => {
            lower_numeric_initializer(source, &group.expression, inventory, depth + 1, nodes)
        }
        Expression::BinaryExpression(binary) => {
            let operator = match binary.operator {
                BinaryOperator::Addition => NumericInitializerOperator::Add,
                BinaryOperator::Subtraction => NumericInitializerOperator::Subtract,
                BinaryOperator::Multiplication => NumericInitializerOperator::Multiply,
                BinaryOperator::Division => NumericInitializerOperator::Divide,
                _ => return Err("unsupported typed numeric initializer operator".into()),
            };
            Ok(NumericCellInitializer::Binary {
                operator,
                left: Box::new(lower_numeric_initializer(
                    source,
                    &binary.left,
                    inventory,
                    depth + 1,
                    nodes,
                )?),
                right: Box::new(lower_numeric_initializer(
                    source,
                    &binary.right,
                    inventory,
                    depth + 1,
                    nodes,
                )?),
            })
        }
        _ => Err("initializer must be a pure static number expression".into()),
    }
}

fn lexical_source_declaration<'a>(
    declaration: &'a VariableDeclaration<'a>,
    source: &str,
    text: &str,
    inventory: &ModuleCellInventory,
) -> Result<Vec<NativeNumericCell>, String> {
    if declaration.declare {
        return Err("ambient module state cannot be emitted".into());
    }
    let mutable = match declaration.kind {
        VariableDeclarationKind::Let => true,
        VariableDeclarationKind::Const => false,
        _ => return Err("var/using module state requires a different runtime proof".into()),
    };
    let mut cells = Vec::new();
    for item in &declaration.declarations {
        let BindingPattern::BindingIdentifier(id) = &item.id else {
            return Err("destructured module state unsupported".into());
        };
        if !native_ident(id.name.as_str()) {
            return Err(format!("unsafe lexical name {:?}", id.name));
        }
        if !item
            .type_annotation
            .as_ref()
            .is_some_and(|ty| number_annotation(text, ty.type_annotation.span()))
        {
            return Err(format!(
                "module state {}: explicit : number type required",
                id.name
            ));
        }
        let value = item
            .init
            .as_ref()
            .ok_or("uninitialized module let/const unsupported")?;
        let initializer = numeric_initializer(source, value, inventory)?;
        let symbol = inventory
            .cells
            .iter()
            .find(|cell| cell.source == source && cell.name == id.name.as_str())
            .ok_or("declared cell missing from provenance inventory")?
            .symbol
            .clone();
        cells.push(NativeNumericCell {
            source: source.to_owned(),
            name: id.name.to_string(),
            symbol,
            initializer,
            mutable,
        });
    }
    Ok(cells)
}

fn owner_for(source: &str, name: &str, cells: &ModuleCellInventory) -> Result<SymbolId, String> {
    if let Some(cell) = cells
        .cells
        .iter()
        .find(|cell| cell.source == source && cell.name == name)
    {
        return Ok(cell.symbol.clone());
    }
    cells
        .aliases
        .iter()
        .find(|alias| alias.source == source && alias.local == name)
        .map(|alias| alias.origin_symbol.clone())
        .ok_or_else(|| format!("{source}: unknown source lexical cell {name}"))
}

fn validate_numeric_initializer_tree(
    expr: &NumericCellInitializer,
    state: &NativeNumericCell,
    declaration_offset: u32,
    owners: &BTreeMap<&SymbolId, &NativeNumericCell>,
    inventory: &ModuleCellInventory,
    depth: usize,
    nodes: &mut usize,
) -> Result<(), String> {
    if depth > MAX_INITIALIZER_DEPTH || *nodes >= MAX_INITIALIZER_NODES {
        return Err("numeric initializer proof exceeds audited depth/node limit".into());
    }
    *nodes += 1;
    match expr {
        NumericCellInitializer::LiteralBits { bits } => {
            if !f64::from_bits(*bits).is_finite() {
                return Err("numeric initializer literal must be finite".into());
            }
        }
        NumericCellInitializer::CellReference { owner } => {
            let target = owners
                .get(owner)
                .ok_or("initializer references an untyped/unavailable owner")?;
            if target.source == state.source {
                let target_declared = inventory
                    .cells
                    .iter()
                    .find(|cell| cell.symbol == *owner)
                    .ok_or("initializer local owner has no declaration")?;
                if target_declared.source_offset >= declaration_offset {
                    return Err(format!(
                        "initializer {} references its own or a later lexical declaration (TDZ)",
                        state.name
                    ));
                }
            } else if !inventory
                .aliases
                .iter()
                .any(|alias| alias.source == state.source && alias.origin_symbol == *owner)
            {
                return Err(
                    "initializer references an imported owner without an explicit alias".into(),
                );
            }
        }
        NumericCellInitializer::Unary { value, .. } => {
            validate_numeric_initializer_tree(
                value,
                state,
                declaration_offset,
                owners,
                inventory,
                depth + 1,
                nodes,
            )?;
        }
        NumericCellInitializer::Binary { left, right, .. } => {
            validate_numeric_initializer_tree(
                left,
                state,
                declaration_offset,
                owners,
                inventory,
                depth + 1,
                nodes,
            )?;
            validate_numeric_initializer_tree(
                right,
                state,
                declaration_offset,
                owners,
                inventory,
                depth + 1,
                nodes,
            )?;
        }
    }
    Ok(())
}

fn validate_numeric_initializers(
    states: &[NativeNumericCell],
    inventory: &ModuleCellInventory,
) -> Result<(), String> {
    if states.len() != inventory.cells.len() {
        return Err("numeric initializer proof does not cover every lexical source cell".into());
    }
    let mut owners = BTreeMap::new();
    for state in states {
        if owners.insert(&state.symbol, state).is_some() {
            return Err("duplicate numeric initializer owner".into());
        }
    }
    for state in states {
        let declared = inventory
            .cells
            .iter()
            .find(|cell| {
                cell.symbol == state.symbol
                    && cell.source == state.source
                    && cell.name == state.name
            })
            .ok_or("numeric initializer lacks a matching lexical declaration")?;
        let mut nodes = 0;
        validate_numeric_initializer_tree(
            &state.initializer,
            state,
            declared.source_offset,
            &owners,
            inventory,
            0,
            &mut nodes,
        )?;
    }
    Ok(())
}

fn owned_cell<'a>(
    source: &str,
    symbol: &SymbolId,
    cells: &'a [NativeNumericCell],
) -> Option<&'a NativeNumericCell> {
    cells
        .iter()
        .find(|cell| cell.source == source && &cell.symbol == symbol)
}

fn source_function(
    source: &str,
    text: &str,
    function: &Function<'_>,
    inventory: &ModuleCellInventory,
    cells: &[NativeNumericCell],
) -> Result<NativeNumericFunction, String> {
    let id = function
        .id
        .as_ref()
        .ok_or("anonymous native state function unsupported")?;
    let name = id.name.as_str();
    if !native_ident(name)
        || function.r#async
        || function.generator
        || function.declare
        || function.type_parameters.is_some()
        || function.this_param.is_some()
        || function.params.rest.is_some()
        || !function.params.items.is_empty()
    {
        return Err(format!(
            "function {name}: only sync, zero-arg non-generic declarations supported"
        ));
    }
    if !function
        .return_type
        .as_ref()
        .is_some_and(|ty| number_annotation(text, ty.type_annotation.span()))
    {
        return Err(format!(
            "function {name}: explicit : number return required"
        ));
    }
    let body = function
        .body
        .as_ref()
        .ok_or("function implementation absent")?;
    if !body.directives.is_empty() {
        return Err("function directives require runtime evaluation semantics".into());
    }
    let action = match body.statements.as_slice() {
        [AstStmt::ReturnStatement(ret)] => {
            let Some(Expression::Identifier(id)) = ret.argument.as_ref() else {
                return Err(format!(
                    "function {name}: only direct cell return supported"
                ));
            };
            NativeNumericAction::Read {
                owner: owner_for(source, id.name.as_str(), inventory)?,
            }
        }
        [
            AstStmt::ExpressionStatement(statement),
            AstStmt::ReturnStatement(ret),
        ] => {
            let Expression::AssignmentExpression(assignment) = &statement.expression else {
                return Err("state mutation must be a bare assignment".into());
            };
            if !matches!(assignment.operator, AssignmentOperator::Assign) {
                return Err("only plain '=' state assignment supported".into());
            }
            let AssignmentTarget::AssignmentTargetIdentifier(left) = &assignment.left else {
                return Err("only an owned lexical identifier may be assigned".into());
            };
            let Some(Expression::Identifier(output)) = ret.argument.as_ref() else {
                return Err("mutation function must return the updated cell".into());
            };
            let original = left.name.as_str();
            if output.name != original {
                return Err("mutation must return the same owned cell".into());
            }
            let symbol = owner_for(source, original, inventory)?;
            let owned = owned_cell(source, &symbol, cells)
                .ok_or("assigning through an imported binding is forbidden")?;
            if !owned.mutable {
                return Err("const module cell cannot be reassigned".into());
            }
            match &assignment.right {
                Expression::NumericLiteral(_)
                | Expression::UnaryExpression(_)
                | Expression::ParenthesizedExpression(_) => NativeNumericAction::SetOwner {
                    owner: symbol,
                    value_bits: signed_literal_bits(&assignment.right)?,
                },
                Expression::BinaryExpression(binary) => {
                    let Expression::Identifier(input) = &binary.left else {
                        return Err("numeric update source must reference its owner cell".into());
                    };
                    if input.name != original {
                        return Err("numeric update must use its own owner cell".into());
                    }
                    let amount_bits = signed_literal_bits(&binary.right)?;
                    match binary.operator {
                        BinaryOperator::Addition => NativeNumericAction::AddOwner {
                            owner: symbol,
                            amount_bits,
                        },
                        BinaryOperator::Subtraction => NativeNumericAction::SubtractOwner {
                            owner: symbol,
                            amount_bits,
                        },
                        _ => {
                            return Err(
                                "only numeric addition and subtraction updates supported".into()
                            );
                        }
                    }
                }
                _ => {
                    return Err(
                        "mutation requires a numeric literal or owner +/- numeric literal".into(),
                    );
                }
            }
        }
        _ => {
            return Err(format!(
                "function {name}: unsupported statements or side effects"
            ));
        }
    };
    Ok(NativeNumericFunction {
        source: source.to_owned(),
        name: name.to_owned(),
        action,
    })
}

#[must_use]
pub fn translate_numeric_cell_project<E: Display>(
    analysis: &Analysis,
    mut load: impl FnMut(&str) -> Result<String, E>,
    aliases: &[AliasRule],
    source_entrypoint: Option<&str>,
) -> NativeNumericCellProject {
    let mut result = NativeNumericCellProject {
        schema: NATIVE_NUMERIC_CELLS_SCHEMA.into(),
        root: analysis.root.clone(),
        source_files: analysis.files.len(),
        graph: ModuleGraph::default(),
        cells: ModuleCellInventory::default(),
        source_entrypoint: source_entrypoint.map(str::to_owned),
        candidate_startup_order: Vec::new(),
        entrypoint_startup_order: Vec::new(),
        source_paths: Vec::new(),
        state: Vec::new(),
        functions: Vec::new(),
        blockers: Vec::new(),
        source_executed: false,
        source_parity_verified: false,
        native_cell_lowering_supported: true,
        runtime_entrypoint_verified: false,
    };
    if analysis.unscanned_sources > 0 {
        result
            .blockers
            .push("unreadable/oversized source inventory is incomplete".into());
    }
    let mut files = analysis.files.iter().collect::<Vec<_>>();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let mut sources = Vec::new();
    for file in files {
        if file.language != SourceLanguage::TypeScript
            || !matches!(
                Path::new(&file.path).extension().and_then(|e| e.to_str()),
                Some("ts" | "mts" | "cts")
            )
        {
            result.blockers.push(format!(
                "{:?}: numeric cell compiler requires typed TypeScript",
                file.path
            ));
            continue;
        }
        if file.bytes > 4 * 1024 * 1024 {
            result
                .blockers
                .push(format!("{:?}: source exceeds 4 MiB limit", file.path));
            continue;
        }
        match load(&file.path) {
            Ok(source) => {
                result.source_paths.push(file.path.clone());
                sources.push((file.path.clone(), source));
            }
            Err(error) => result
                .blockers
                .push(format!("{:?}: could not load source: {error}", file.path)),
        }
    }
    let units = sources
        .iter()
        .map(|(path, content)| ModuleSource { path, content })
        .collect::<Vec<_>>();
    result.graph = inspect_module_graph_for_numeric_cells(&units, aliases);
    result.cells = inspect_module_cells(&units, &result.graph);
    result.blockers.extend(
        result
            .graph
            .blockers
            .iter()
            .map(|issue| format!("{}:{}: {}", issue.file, issue.line, issue.reason)),
    );
    result
        .blockers
        .extend(result.cells.blockers.iter().cloned());
    if has_module_cycle(&result.graph) {
        result
            .blockers
            .push("cyclic module evaluation and TDZ are not supported".into());
    }
    if let Some(entry) = source_entrypoint {
        if !result.source_paths.iter().any(|path| path == entry) {
            result.blockers.push(format!(
                "entrypoint {entry:?} is not an inventoried source-relative path"
            ));
        }
    }
    if sources.is_empty() {
        result.blockers.push("empty typed project inventory".into());
    }

    for (path, text) in &sources {
        let Ok(mode) = SourceType::from_path(path) else {
            result
                .blockers
                .push(format!("{path:?}: unsupported source mode"));
            continue;
        };
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, text, mode).parse();
        if !parsed.diagnostics.is_empty() {
            result
                .blockers
                .push(format!("{path:?}: parser diagnostics block native state"));
            continue;
        }
        if !parsed.program.directives.is_empty() {
            result
                .blockers
                .push(format!("{path:?}: source directives unsupported"));
        }
        for stmt in &parsed.program.body {
            let declaration = match stmt {
                AstStmt::VariableDeclaration(decl) => Some(decl.as_ref()),
                AstStmt::ExportDeclaration(export) => match &export.declaration {
                    Declaration::VariableDeclaration(decl) => Some(decl.as_ref()),
                    _ => None,
                },
                _ => None,
            };
            if let Some(decl) = declaration {
                match lexical_source_declaration(decl, path, text, &result.cells) {
                    Ok(cells) => result.state.extend(cells),
                    Err(reason) => result.blockers.push(format!("{path:?}: {reason}")),
                }
            }
        }
    }
    let mut native_static_names = BTreeSet::new();
    for cell in &result.state {
        let key = (cell.source.clone(), cell.name.to_ascii_uppercase());
        if !native_static_names.insert(key) {
            result.blockers.push(format!(
                "{:?}: lexical cells collide after native static naming",
                cell.source
            ));
        }
    }
    let mut known = BTreeSet::new();
    for cell in &result.state {
        if !known.insert(cell.symbol.clone()) {
            result
                .blockers
                .push(format!("{:?}: duplicate owned numeric state", cell.symbol));
        }
    }
    let mut used_local_aliases = BTreeSet::new();
    for alias in &result.cells.aliases {
        if !used_local_aliases.insert((alias.source.clone(), alias.local.clone())) {
            result.blockers.push(format!(
                "{:?}: duplicate numeric alias binding {:?}",
                alias.source, alias.local
            ));
        }
        if !known.contains(&alias.origin_symbol) {
            result.blockers.push(format!(
                "{:?}: imported cell alias {:?} has no typed numeric owner",
                alias.source, alias.local
            ));
        }
    }
    for edge in &result.graph.edges {
        let Some(target) = edge.resolved.as_ref() else {
            continue;
        };
        let exported = result.cells.exported_cell_symbols.get(target);
        match edge.kind {
            GraphEdgeKind::Import => {
                if !edge.namespace_imports.is_empty() || edge.named_imports.is_empty() {
                    result.blockers.push(format!(
                        "{:?}: only explicit named numeric cell imports supported",
                        edge.source
                    ));
                }
                for item in &edge.named_imports {
                    if exported
                        .and_then(|names| names.get(&item.imported))
                        .is_none()
                    {
                        result.blockers.push(format!(
                            "{:?}: named import {:?} has no source-owned numeric cell",
                            edge.source, item.imported
                        ));
                    }
                }
            }
            GraphEdgeKind::NamedReexport => {
                for item in &edge.named_reexports {
                    if exported
                        .and_then(|names| names.get(&item.imported))
                        .is_none()
                    {
                        result.blockers.push(format!(
                            "{:?}: named reexport {:?} has no numeric cell",
                            edge.source, item.imported
                        ));
                    }
                }
            }
            GraphEdgeKind::StarReexport => result.blockers.push(format!(
                "{:?}: star export requires separate complete namespace collision proof",
                edge.source
            )),
        }
    }

    let mut exported_functions = BTreeSet::new();
    for (path, text) in &sources {
        let Ok(mode) = SourceType::from_path(path) else {
            continue;
        };
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, text, mode).parse();
        if !parsed.diagnostics.is_empty() {
            continue;
        }
        for stmt in &parsed.program.body {
            let function = match stmt {
                AstStmt::ExportDeclaration(export) => match &export.declaration {
                    Declaration::FunctionDeclaration(function) => Some(function.as_ref()),
                    Declaration::VariableDeclaration(_) => None,
                    _ => {
                        result
                            .blockers
                            .push(format!("{path:?}: unsupported exported declaration"));
                        None
                    }
                },
                _ => None,
            };
            if let Some(function) = function {
                match source_function(path, text, function, &result.cells, &result.state) {
                    Ok(lowered) => {
                        if !exported_functions.insert((path.clone(), lowered.name.clone()))
                            || result
                                .state
                                .iter()
                                .any(|cell| cell.source == *path && cell.name == lowered.name)
                        {
                            result.blockers.push(format!(
                                "{path:?}: duplicate function or lexical name {:?}",
                                lowered.name
                            ));
                        } else {
                            result.functions.push(lowered);
                        }
                    }
                    Err(reason) => result.blockers.push(format!("{path:?}: {reason}")),
                }
            } else if !matches!(
                stmt,
                AstStmt::VariableDeclaration(_)
                    | AstStmt::ExportDeclaration(_)
                    | AstStmt::ImportDeclaration(_)
                    | AstStmt::ExportFromDeclaration(_)
                    | AstStmt::EmptyStatement(_)
            ) {
                result.blockers.push(format!(
                    "{path:?}: unsupported top-level module evaluation or declaration"
                ));
            }
        }
    }
    if let Err(reason) = validate_numeric_initializers(&result.state, &result.cells) {
        result
            .blockers
            .push(format!("numeric initializer dependency proof: {reason}"));
    }
    result
        .state
        .sort_by(|a, b| (&a.source, &a.name).cmp(&(&b.source, &b.name)));
    result
        .functions
        .sort_by(|a, b| (&a.source, &a.name).cmp(&(&b.source, &b.name)));
    match numeric_startup_orders(
        &result.graph,
        &result.source_paths,
        result.source_entrypoint.as_deref(),
    ) {
        Ok((all, reachable)) => {
            result.candidate_startup_order = all;
            result.entrypoint_startup_order = reachable;
        }
        Err(reason) => result
            .blockers
            .push(format!("numeric startup proof: {reason}")),
    }
    result.blockers.sort();
    result.blockers.dedup();
    result
}

fn cell_static_name(name: &str) -> String {
    format!("__RUSTIFY_CELL_{}", name.to_ascii_uppercase())
}
fn cell_reader_name(name: &str) -> String {
    format!("__rustify_read_{name}")
}

fn cell_peek_name(name: &str) -> String {
    format!("__rustify_peek_{name}")
}

fn render_numeric_initializer(
    source: &str,
    initializer: &NumericCellInitializer,
    owners: &BTreeMap<SymbolId, &NativeNumericCell>,
) -> Result<String, String> {
    render_numeric_initializer_node(source, initializer, owners, 0)
}

fn render_numeric_initializer_node(
    source: &str,
    initializer: &NumericCellInitializer,
    owners: &BTreeMap<SymbolId, &NativeNumericCell>,
    depth: usize,
) -> Result<String, String> {
    if depth > MAX_INITIALIZER_DEPTH {
        return Err("numeric initializer emission exceeds audited depth limit".into());
    }
    match initializer {
        NumericCellInitializer::LiteralBits { bits } => {
            if !f64::from_bits(*bits).is_finite() {
                return Err("non-finite numeric initializer literal".into());
            }
            Ok(format!("f64::from_bits(0x{bits:016x})"))
        }
        NumericCellInitializer::CellReference { owner } => {
            let target = owners.get(owner).ok_or("initializer owner not emitted")?;
            if target.source == source {
                Ok(format!("{}()", cell_peek_name(&target.name)))
            } else {
                Ok(format!(
                    "super::{}::{}()",
                    module_name(&target.source),
                    cell_reader_name(&target.name)
                ))
            }
        }
        NumericCellInitializer::Unary { operator, value } => {
            let inner = render_numeric_initializer_node(source, value, owners, depth + 1)?;
            match operator {
                NumericInitializerUnaryOperator::Plus => Ok(inner),
                NumericInitializerUnaryOperator::Negate => Ok(format!("-({inner})")),
            }
        }
        NumericCellInitializer::Binary {
            operator,
            left,
            right,
        } => {
            let lhs = render_numeric_initializer_node(source, left, owners, depth + 1)?;
            let rhs = render_numeric_initializer_node(source, right, owners, depth + 1)?;
            let op = match operator {
                NumericInitializerOperator::Add => "+",
                NumericInitializerOperator::Subtract => "-",
                NumericInitializerOperator::Multiply => "*",
                NumericInitializerOperator::Divide => "/",
            };
            Ok(format!("({lhs}) {op} ({rhs})"))
        }
    }
}

pub fn emit_numeric_cell_project(report: &NativeNumericCellProject) -> Result<String, String> {
    if !report.complete()
        || report.graph.modules.len() != report.source_paths.len()
        || !report.graph.blockers.is_empty()
        || !report.cells.blockers.is_empty()
        || has_module_cycle(&report.graph)
    {
        return Err("numeric cell project has unresolved source semantics".into());
    }
    let (verified_all, verified_reachable) = numeric_startup_orders(
        &report.graph,
        &report.source_paths,
        report.source_entrypoint.as_deref(),
    )?;
    if report.candidate_startup_order != verified_all
        || report.entrypoint_startup_order != verified_reachable
    {
        return Err("numeric startup dependency plan is missing or stale".into());
    }
    validate_numeric_initializers(&report.state, &report.cells)?;
    let mut owners = BTreeMap::new();
    for cell in &report.state {
        if !native_ident(&cell.name)
            || report
                .cells
                .cells
                .iter()
                .filter(|decl| decl.symbol == cell.symbol)
                .count()
                != 1
        {
            return Err("unverified or unsafe numeric cell owner".into());
        }
        let inventory = report
            .cells
            .cells
            .iter()
            .find(|decl| decl.symbol == cell.symbol)
            .ok_or("cell provenance not found")?;
        if inventory.source != cell.source
            || inventory.name != cell.name
            || inventory.kind
                != (if cell.mutable {
                    LexicalCellKind::Let
                } else {
                    LexicalCellKind::Const
                })
        {
            return Err("native cell differs from typed provenance".into());
        }
        if owners.insert(cell.symbol.clone(), cell).is_some() {
            return Err("duplicate owner cell symbol".into());
        }
    }
    let mut code = String::from(
        "//! Rustify opt-in numeric module cells (original-source parity UNVERIFIED).\n\
         #![forbid(unsafe_code)]\n\n",
    );
    for path in &report.source_paths {
        let rust_mod = module_name(path);
        code.push_str(&format!("pub mod {rust_mod} {{\n"));
        code.push_str(
            "    static __RUSTIFY_INIT_ONCE: std::sync::Once = std::sync::Once::new();\n\
             \n    pub fn __rustify_module_initialized() -> bool { __RUSTIFY_INIT_ONCE.is_completed() }\n",
        );
        for state in report.state.iter().filter(|cell| cell.source == *path) {
            let static_name = cell_static_name(&state.name);
            let reader = cell_reader_name(&state.name);
            let peek = cell_peek_name(&state.name);
            let visibility = if report
                .cells
                .cells
                .iter()
                .any(|cell| cell.symbol == state.symbol && cell.exported)
            {
                "pub"
            } else {
                "pub(crate)"
            };
            code.push_str(&format!(
                "    static {static_name}: std::sync::Mutex<Option<f64>> = \
                    std::sync::Mutex::new(None);\n"
            ));
            code.push_str(&format!(
                "    #[allow(dead_code, non_snake_case)]\n    fn {peek}() -> f64 {{ \
                    *{static_name}.lock().expect(\"module cell mutex poisoned\") \
                      .as_ref().expect(\"lexical cell read before initialization (TDZ)\") \
                }}\n\
                 #[allow(dead_code, non_snake_case)]\n    {visibility} fn {reader}() -> f64 {{ \
                    __rustify_initialize_module(); {peek}() \
                }}\n"
            ));
        }
        code.push_str("    pub fn __rustify_initialize_module() {\n");
        code.push_str("        __RUSTIFY_INIT_ONCE.call_once(|| {\n");
        let mut deps = report
            .graph
            .edges
            .iter()
            .filter(|edge| edge.source == *path)
            .collect::<Vec<_>>();
        deps.sort_by_key(|edge| edge.source_offset);
        let mut initialized_dependencies = BTreeSet::new();
        for edge in deps {
            let target = edge
                .resolved
                .as_ref()
                .ok_or("unresolved module during startup emission")?;
            if initialized_dependencies.insert(target.clone()) {
                code.push_str(&format!(
                    "            super::{}::__rustify_initialize_module();\n",
                    module_name(target)
                ));
            }
        }
        for declared in report
            .cells
            .cells
            .iter()
            .filter(|cell| cell.source == *path)
        {
            let state = owners
                .get(&declared.symbol)
                .ok_or("lexical cell from inventory has no compiled finite literal initializer")?;
            let initializer = render_numeric_initializer(path, &state.initializer, &owners)?;
            code.push_str(&format!(
                "            *{}.lock().expect(\"module cell mutex poisoned\") = \
                 Some({initializer});\n",
                cell_static_name(&state.name)
            ));
        }
        code.push_str("        });\n    }\n");
        for function in report
            .functions
            .iter()
            .filter(|function| function.source == *path)
        {
            if !native_ident(&function.name) {
                return Err("invalid native function name".into());
            }
            let body = match &function.action {
                NativeNumericAction::Read { owner } => {
                    let target = owners
                        .get(owner)
                        .ok_or("cell function reads missing state owner")?;
                    let reader = cell_reader_name(&target.name);
                    if target.source == *path {
                        format!("{reader}()")
                    } else {
                        format!("super::{}::{reader}()", module_name(&target.source))
                    }
                }
                NativeNumericAction::AddOwner { owner, amount_bits } => {
                    let target = owners.get(owner).ok_or("mutation target cell missing")?;
                    if target.source != *path || !target.mutable {
                        return Err("native mutation must target a mutable owner cell".into());
                    }
                    let static_name = cell_static_name(&target.name);
                    format!(
                        "let mut cell = {static_name}.lock().expect(\"module cell mutex poisoned\"); \
                         let value = cell.as_mut().expect(\"module cell accessed in TDZ\"); \
                         *value += f64::from_bits(0x{amount_bits:016x}); *value"
                    )
                }
                NativeNumericAction::SubtractOwner { owner, amount_bits } => {
                    let target = owners.get(owner).ok_or("subtraction target cell missing")?;
                    if target.source != *path || !target.mutable {
                        return Err("native subtraction must target a mutable owner cell".into());
                    }
                    let static_name = cell_static_name(&target.name);
                    format!(
                        "let mut cell = {static_name}.lock().expect(\"module cell mutex poisoned\"); \
                         let value = cell.as_mut().expect(\"module cell accessed in TDZ\"); \
                         *value -= f64::from_bits(0x{amount_bits:016x}); *value"
                    )
                }
                NativeNumericAction::SetOwner { owner, value_bits } => {
                    let target = owners.get(owner).ok_or("assignment target cell missing")?;
                    if target.source != *path || !target.mutable {
                        return Err("native assignment must target a mutable owner cell".into());
                    }
                    let static_name = cell_static_name(&target.name);
                    format!(
                        "let mut cell = {static_name}.lock().expect(\"module cell mutex poisoned\"); \
                         let value = cell.as_mut().expect(\"module cell accessed in TDZ\"); \
                         *value = f64::from_bits(0x{value_bits:016x}); *value"
                    )
                }
            };
            if function.name.bytes().any(|c| c.is_ascii_uppercase()) {
                code.push_str("    #[allow(non_snake_case)]\n");
            }
            code.push_str(&format!(
                "    pub fn {}() -> f64 {{ __rustify_initialize_module(); {body} }}\n",
                function.name
            ));
        }
        code.push_str("}\n\n");
    }
    if let Some(entry) = &report.source_entrypoint {
        code.push_str(&format!(
            "pub fn __rustify_initialize_selected_entrypoint() {{ \
             {}::__rustify_initialize_module(); }}\n",
            module_name(entry)
        ));
    }
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustify_core::{ANALYSIS_SCHEMA, SourceFile};

    fn report(items: &[(&str, &str)], entry: Option<&str>) -> NativeNumericCellProject {
        let analysis = Analysis {
            schema: ANALYSIS_SCHEMA.into(),
            root: "fixture".into(),
            files: items
                .iter()
                .map(|(path, text)| SourceFile {
                    path: (*path).to_owned(),
                    language: SourceLanguage::TypeScript,
                    bytes: text.len() as u64,
                })
                .collect(),
            risks: vec![],
            unscanned_sources: 0,
        };
        translate_numeric_cell_project(
            &analysis,
            |path| -> Result<String, String> {
                Ok(items
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            },
            &[],
            entry,
        )
    }

    #[test]
    fn live_read_through_named_reexport_emits_owner_accessor_not_snapshot() {
        let items = [
            (
                "state.ts",
                "export let count: number = 2; export function advance(): number {count = count + 3; return count;}",
            ),
            ("barrel.ts", "export {count as current} from './state';"),
            (
                "entry.ts",
                "import {current as now} from './barrel'; export function read(): number {return now;}",
            ),
        ];
        let compilation = report(&items, Some("entry.ts"));
        assert!(compilation.complete(), "{:?}", compilation.blockers);
        assert_eq!(compilation.state.len(), 1);
        assert_eq!(compilation.functions.len(), 2);
        assert_eq!(compilation.cells.aliases.len(), 2);
        assert_eq!(
            compilation.cells.aliases[0].origin_symbol,
            compilation.state[0].symbol
        );
        assert_eq!(
            compilation.cells.aliases[1].origin_symbol,
            compilation.state[0].symbol
        );
        let native = emit_numeric_cell_project(&compilation).unwrap();
        assert!(native.contains("std::sync::Mutex<Option<f64>>"));
        assert!(
            native.contains(&format!(
                "super::{}::__rustify_read_count()",
                module_name("state.ts")
            )),
            "{native}"
        );
        assert!(!compilation.source_executed);
        assert!(!compilation.source_parity_verified);
        assert!(!compilation.runtime_entrypoint_verified);
    }

    #[test]
    fn numeric_startup_plan_follows_selected_dependency_order_and_has_tdz_slots() {
        let items = [
            (
                "a.ts",
                "import {z} from './z'; import {b} from './b'; export function read(): number {return z;}",
            ),
            ("b.ts", "export const b: number = 2;"),
            ("z.ts", "export let z: number = 3;"),
            ("unused.ts", "export let absent: number = 5;"),
        ];
        let project = report(&items, Some("a.ts"));
        assert!(project.complete(), "{:?}", project.blockers);
        assert_eq!(
            project.entrypoint_startup_order,
            vec!["z.ts", "b.ts", "a.ts"]
        );
        assert_eq!(project.candidate_startup_order.len(), 4);
        let generated = emit_numeric_cell_project(&project).unwrap();
        assert!(generated.contains("std::sync::Once"));
        assert!(generated.contains("std::sync::Mutex<Option<f64>>"));
        assert!(generated.contains("lexical cell read before initialization (TDZ)"));
        assert!(generated.contains("pub fn __rustify_initialize_selected_entrypoint()"));
        assert!(!project.source_executed);
        assert!(!project.source_parity_verified);
    }

    #[test]
    fn numeric_startup_proof_is_recomputed_before_native_emission() {
        let items = [
            (
                "entry.ts",
                "import {n} from './state'; export function read(): number {return n;}",
            ),
            ("state.ts", "export let n: number = 4;"),
        ];
        let mut project = report(&items, Some("entry.ts"));
        assert!(project.complete(), "{:?}", project.blockers);
        assert!(emit_numeric_cell_project(&project).is_ok());
        project.entrypoint_startup_order.reverse();
        assert!(emit_numeric_cell_project(&project).is_err());
        project.entrypoint_startup_order.reverse();
        project.candidate_startup_order.clear();
        assert!(emit_numeric_cell_project(&project).is_err());
    }

    #[test]
    fn numeric_initializer_local_and_reexported_cell_dependencies_are_resolved() {
        let items = [
            (
                "state.ts",
                "export let count: number = 2; export const extra: number = 5;",
            ),
            (
                "barrel.ts",
                "export {count as current, extra} from './state';",
            ),
            (
                "derived.ts",
                "import {current as left, extra as right} from './barrel'; export const combined: number = left + right; export const difference: number = combined - left; export function get(): number {return difference;}",
            ),
            (
                "entry.ts",
                "import {difference} from './derived'; export function read(): number {return difference;}",
            ),
        ];
        let project = report(&items, Some("entry.ts"));
        assert!(project.complete(), "{:?}", project.blockers);
        assert_eq!(
            project.entrypoint_startup_order,
            vec!["state.ts", "barrel.ts", "derived.ts", "entry.ts"]
        );
        let combined = project
            .state
            .iter()
            .find(|state| state.name == "combined")
            .unwrap();
        let lhs = project
            .state
            .iter()
            .find(|state| state.name == "count")
            .unwrap();
        let rhs = project
            .state
            .iter()
            .find(|state| state.name == "extra")
            .unwrap();
        assert_eq!(
            combined.initializer,
            NumericCellInitializer::Binary {
                operator: NumericInitializerOperator::Add,
                left: Box::new(NumericCellInitializer::CellReference {
                    owner: lhs.symbol.clone()
                }),
                right: Box::new(NumericCellInitializer::CellReference {
                    owner: rhs.symbol.clone()
                }),
            }
        );
        let generated = emit_numeric_cell_project(&project).unwrap();
        assert!(
            generated.contains(&format!(
                "super::{}::__rustify_read_count()",
                module_name("state.ts")
            )),
            "{generated}"
        );
        assert!(
            generated.contains("__RUSTIFY_CELL_COMBINED.lock()"),
            "{generated}"
        );
        assert!(!project.source_parity_verified);
        assert!(!project.source_executed);
    }

    #[test]
    fn numeric_initializer_forward_self_unknown_and_dynamic_effects_fail_closed() {
        let cases = [
            "export const value: number = later + 1; export const later: number = 3; export function read(): number {return value;}",
            "export let value: number = value + 1; export function read(): number {return value;}",
            "export let value: number = unknown + 1; export function read(): number {return value;}",
            "export let value: number = getValue() + 1; export function read(): number {return value;}",
            "export let value: number = Date.now() + 1; export function read(): number {return value;}",
            "export let value: number = 2 + 'x'; export function read(): number {return value;}",
        ];
        for source in cases {
            let items = [("state.ts", source)];
            let project = report(&items, Some("state.ts"));
            assert!(!project.complete(), "unsafe initializer accepted: {source}");
            assert!(!project.blockers.is_empty(), "silent blocker: {source}");
            assert!(emit_numeric_cell_project(&project).is_err());
        }
    }

    #[test]
    fn typed_multiply_divide_initializers_preserve_f64_operations() {
        let items = [(
            "state.ts",
            "export const a: number = 6 * 7; export const b: number = a / 2; export const c: number = 1 / 0; export function read(): number {return b;}",
        )];
        let project = report(&items, Some("state.ts"));
        assert!(project.complete(), "{:?}", project.blockers);
        let b = project
            .state
            .iter()
            .find(|state| state.name == "b")
            .unwrap();
        assert!(matches!(
            b.initializer,
            NumericCellInitializer::Binary {
                operator: NumericInitializerOperator::Divide,
                ..
            }
        ));
        let emitted = emit_numeric_cell_project(&project).unwrap();
        assert!(emitted.contains(") * ("));
        assert!(emitted.contains(") / ("));
        assert!(emitted.contains("f64::from_bits("));
        assert!((1.0_f64 / 0.0).is_infinite());
        assert!(!project.source_parity_verified);
    }

    #[test]
    fn nested_numeric_expression_tree_respects_grouping_and_repeated_owner_reads() {
        let items = [(
            "state.ts",
            "export const a: number = 3; export const b: number = 10; \
             export const nested: number = (a + 2) * (b - (a / 2)); \
             export const repeated: number = a + a + a; \
             export const grouped: number = 1 + (2 * 3); \
             export function read(): number {return nested;}",
        )];
        let project = report(&items, Some("state.ts"));
        assert!(project.complete(), "{:?}", project.blockers);
        let nested = project
            .state
            .iter()
            .find(|item| item.name == "nested")
            .unwrap();
        assert!(matches!(
            nested.initializer,
            NumericCellInitializer::Binary {
                operator: NumericInitializerOperator::Multiply,
                ..
            }
        ));
        let native = emit_numeric_cell_project(&project).unwrap();
        assert!(native.contains("__rustify_peek_a()"));
        assert!(native.contains(") * ("));
        assert!(native.contains(") / ("));
        assert!(!project.source_parity_verified);
    }

    #[test]
    fn nested_numeric_initializers_fail_closed_on_deep_tdz_and_effects() {
        for source in [
            "export const x: number = 1 + (2 * (later + 3)); export const later: number = 4; export function read(): number {return x;}",
            "export const x: number = 1 + (2 * (x + 3)); export function read(): number {return x;}",
            "export const x: number = (1 + unknown()) * 2; export function read(): number {return x;}",
            "export const x: number = (1 + '2') * 3; export function read(): number {return x;}",
        ] {
            let project = report(&[("state.ts", source)], Some("state.ts"));
            assert!(
                !project.complete(),
                "unsafe nested initializer accepted: {source}"
            );
            assert!(emit_numeric_cell_project(&project).is_err());
        }
        let deep = format!(
            "export const x: number = {}1; export function read(): number {{return x;}}",
            "1 + ".repeat(40)
        );
        let project = report(&[("state.ts", &deep)], Some("state.ts"));
        assert!(!project.complete(), "unbounded parentheses accepted");
    }

    #[test]
    fn signed_zero_unary_literal_and_nested_numeric_ir_keep_f64_sign_bits() {
        let items = [(
            "state.ts",
            "export const positive: number = +0; \
             export const negative: number = -0; \
             export const stillNegative: number = +(-0); \
             export const flipped: number = -(-0); \
             export const fromCell: number = -positive; \
             export const negInfinity: number = 1 / negative; \
             export const nanValue: number = negative / positive; \
             export let mutableValue: number = -0; \
             export function read(): number {return fromCell;} \
             export function reset(): number {mutableValue = -0; return mutableValue;} \
             export function push(): number {mutableValue = mutableValue + -0; return mutableValue;} \
             export function pop(): number {mutableValue = mutableValue - -0; return mutableValue;}",
        )];
        let report = report(&items, Some("state.ts"));
        assert!(report.complete(), "{:?}", report.blockers);
        let minus_zero = report
            .state
            .iter()
            .find(|cell| cell.name == "negative")
            .unwrap();
        assert_eq!(
            minus_zero.initializer,
            NumericCellInitializer::Unary {
                operator: NumericInitializerUnaryOperator::Negate,
                value: Box::new(NumericCellInitializer::LiteralBits {
                    bits: 0.0_f64.to_bits(),
                }),
            }
        );
        let reset = report.functions.iter().find(|f| f.name == "reset").unwrap();
        assert!(matches!(
            reset.action,
            NativeNumericAction::SetOwner { value_bits, .. } if value_bits == (-0.0_f64).to_bits()
        ));
        let generated = emit_numeric_cell_project(&report).unwrap();
        assert!(generated.contains("-(f64::from_bits(0x0000000000000000))"));
        assert!(generated.contains("0x8000000000000000"));
        assert!(!report.source_parity_verified);
    }

    #[test]
    fn signed_numeric_coercion_effects_and_deep_unaries_are_blocked() {
        for source in [
            "export const v: number = -'1'; export function read(): number {return v;}",
            "export const v: number = -sideEffect(); export function read(): number {return v;}",
            "export const v: number = ~1; export function read(): number {return v;}",
            "export const v: number = !1; export function read(): number {return v;}",
            "export const v: number = void 0; export function read(): number {return v;}",
            "export let v: number = 0; export function bad(): number {v = -sideEffect(); return v;}",
            "export let v: number = 0; export function bad(): number {v = v + -danger(); return v;}",
        ] {
            let report = report(&[("state.ts", source)], Some("state.ts"));
            assert!(
                !report.complete(),
                "unsafe signed expression accepted: {source}"
            );
            assert!(emit_numeric_cell_project(&report).is_err());
        }
        let deep = format!(
            "export const v: number = {}1{}; export function read(): number {{return v;}}",
            "-(".repeat(40),
            ")".repeat(40)
        );
        let report = report(&[("state.ts", &deep)], Some("state.ts"));
        assert!(!report.complete(), "unbounded unary chain accepted");
    }

    #[test]
    fn forged_negative_zero_unary_ir_cannot_hide_future_tdz_reference() {
        let items = [(
            "state.ts",
            "export const early: number = 1; export const later: number = 2; export function read(): number {return early;}",
        )];
        let mut report = report(&items, Some("state.ts"));
        assert!(report.complete(), "{:?}", report.blockers);
        let owner = report
            .state
            .iter()
            .find(|item| item.name == "later")
            .unwrap()
            .symbol
            .clone();
        let early = report
            .state
            .iter_mut()
            .find(|item| item.name == "early")
            .unwrap();
        early.initializer = NumericCellInitializer::Unary {
            operator: NumericInitializerUnaryOperator::Negate,
            value: Box::new(NumericCellInitializer::CellReference { owner }),
        };
        assert!(emit_numeric_cell_project(&report).is_err());
    }

    #[test]
    fn tampered_numeric_initializer_cannot_reference_unverified_owner() {
        let items = [(
            "state.ts",
            "export const earlier: number = 3; export let value: number = earlier + 1; export function read(): number {return value;}",
        )];
        let mut project = report(&items, Some("state.ts"));
        assert!(project.complete(), "{:?}", project.blockers);
        assert!(emit_numeric_cell_project(&project).is_ok());
        let target = project
            .state
            .iter_mut()
            .find(|state| state.name == "value")
            .unwrap();
        target.initializer = NumericCellInitializer::Binary {
            operator: NumericInitializerOperator::Add,
            left: Box::new(NumericCellInitializer::CellReference {
                owner: SymbolId("state.ts::ghost::module-cell".to_owned()),
            }),
            right: Box::new(NumericCellInitializer::LiteralBits {
                bits: 1_f64.to_bits(),
            }),
        };
        assert!(emit_numeric_cell_project(&project).is_err());
    }

    #[test]
    fn owner_literal_reset_and_subtraction_preserve_exact_original_cell() {
        let items = [
            (
                "state.ts",
                "export let count: number = 2; export function reset(): number { count = 11; return count; } export function retreat(): number { count = count - 2; return count; }",
            ),
            ("barrel.ts", "export {count as current} from './state';"),
            (
                "entry.ts",
                "import {current as now} from './barrel'; export function read(): number {return now;}",
            ),
        ];
        let compilation = report(&items, Some("entry.ts"));
        assert!(compilation.complete(), "{:?}", compilation.blockers);
        let owner = compilation.state[0].symbol.clone();
        assert_eq!(compilation.functions.len(), 3);
        assert!(compilation.functions.iter().any(|function| {
            function.name == "reset"
                && function.action
                    == NativeNumericAction::SetOwner {
                        owner: owner.clone(),
                        value_bits: 11_f64.to_bits(),
                    }
        }));
        assert!(compilation.functions.iter().any(|function| {
            function.name == "retreat"
                && function.action
                    == NativeNumericAction::SubtractOwner {
                        owner: owner.clone(),
                        amount_bits: 2_f64.to_bits(),
                    }
        }));
        let native = emit_numeric_cell_project(&compilation).unwrap();
        assert!(native.contains("*value = f64::from_bits("), "{native}");
        assert!(native.contains("*value -= f64::from_bits("), "{native}");
        assert!(native.contains(&format!(
            "super::{}::__rustify_read_count()",
            module_name("state.ts")
        )));
    }

    #[test]
    fn unsupported_initializers_const_mutation_effects_and_expression_bodies_are_blocked() {
        let invalid = [
            "export const fixed: number = 1; export function bad(): number {fixed=fixed+1; return fixed;}",
            "export let fixed: number = sideEffect(); export function read(): number {return fixed;}",
            "export let fixed = 1; export function read(): number {return fixed;}",
            "export let fixed: number = 1; sideEffect(); export function read(): number {return fixed;}",
            "export let fixed: number = 1; export function read(): number {return fixed+1;}",
            "export let fixed: number = 1; export function change(): number {fixed++; return fixed;}",
            "export const fixed: number = 1; export function assign(): number {fixed = 9; return fixed;}",
            "export let fixed: number = 1; export function multiply(): number {fixed = fixed * 2; return fixed;}",
            "export let fixed: number = 1; export function wrong(): number {fixed = other + 2; return fixed;}",
            "export let fixed: number = 1; export function call(): number {fixed = dangerous(); return fixed;}",
            "export let count: number = 1; export let COUNT: number = 2; export function read(): number {return count;}",
        ];
        for source in invalid {
            let items = [("state.ts", source)];
            let compilation = report(&items, Some("state.ts"));
            assert!(!compilation.complete(), "unsafe source accepted: {source}");
            assert!(!compilation.blockers.is_empty());
            assert!(emit_numeric_cell_project(&compilation).is_err());
        }
    }

    #[test]
    fn missing_entrypoint_and_cyclic_graph_are_not_native_eligible() {
        let items = [(
            "state.ts",
            "export let count: number = 2; export function read(): number {return count;}",
        )];
        let missing = report(&items, Some("../outside.ts"));
        assert!(!missing.complete());
        assert!(
            missing
                .blockers
                .iter()
                .any(|issue| issue.contains("entrypoint"))
        );
        assert!(emit_numeric_cell_project(&missing).is_err());

        let cycle = [
            (
                "a.ts",
                "export {b as a} from './b'; export let value: number = 1;",
            ),
            (
                "b.ts",
                "export {a as b} from './a'; export let other: number = 2; export function read(): number {return other;}",
            ),
        ];
        let compilation = report(&cycle, None);
        assert!(!compilation.complete());
        assert!(
            compilation
                .blockers
                .iter()
                .any(|issue| issue.contains("cyclic"))
        );
        assert!(emit_numeric_cell_project(&compilation).is_err());
    }
}
