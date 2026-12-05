
use oxc_allocator::Allocator;
use oxc_ast::ast::{
    Declaration, ExportDefaultDeclarationKind, ImportDeclarationSpecifier, ImportOrExportKind,
    ModuleExportName, Statement as AstStmt,
};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;

pub const MODULE_GRAPH_SCHEMA: &str = "rustify/module-graph@1";

#[derive(Debug, Clone, Copy)]
pub struct ModuleSource<'a> {
    pub path: &'a str,
    pub content: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AliasRule {
    pub specifier: String,
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphModule {
    pub path: String,
    pub direct_function_exports: Vec<String>,
    #[serde(default)]
    pub pure_declaration_evaluation: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GraphEdgeKind {
    Import,
    NamedReexport,
    StarReexport,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedImport {
    pub imported: String,
    pub local: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedReexport {
    pub imported: String,
    pub exported: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphEdge {
    pub source: String,
    pub line: usize,
    #[serde(default)]
    pub source_offset: u32,
    pub specifier: String,
    pub resolved: Option<String>,
    pub external: bool,
    pub kind: GraphEdgeKind,
    #[serde(default)]
    pub named_imports: Vec<NamedImport>,
    #[serde(default)]
    pub namespace_imports: Vec<String>,
    #[serde(default)]
    pub named_reexports: Vec<NamedReexport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphBlocker {
    pub file: String,
    pub line: usize,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleGraph {
    pub schema: String,
    pub modules: Vec<GraphModule>,
    pub edges: Vec<GraphEdge>,
    pub blockers: Vec<GraphBlocker>,
}

impl Default for ModuleGraph {
    fn default() -> Self {
        Self {
            schema: MODULE_GRAPH_SCHEMA.into(),
            modules: Vec::new(),
            edges: Vec::new(),
            blockers: Vec::new(),
        }
    }
}

impl ModuleGraph {
    #[must_use]
    pub fn paths_resolved(&self) -> bool {
        !self.modules.is_empty() && self.blockers.is_empty()
    }

    fn block(&mut self, file: &str, line: usize, reason: impl Into<String>) {
        self.blockers.push(GraphBlocker {
            file: file.into(),
            line,
            reason: reason.into(),
        });
    }
}

fn source_line(source: &str, start: u32) -> usize {
    let offset = (start as usize).min(source.len());
    source.as_bytes()[..offset]
        .iter()
        .filter(|byte| **byte == b'\n')
        .count()
        + 1
}

fn module_export_name(name: &ModuleExportName<'_>) -> Option<String> {
    match name {
        ModuleExportName::IdentifierName(name) => Some(name.name.to_string()),
        ModuleExportName::IdentifierReference(name) => Some(name.name.to_string()),
        ModuleExportName::StringLiteral(_) => None,
    }
}

fn valid_relative_source(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && path
            .split('/')
            .all(|component| !matches!(component, "" | "." | ".."))
}

fn normalize_relative_import(source: &str, specifier: &str) -> Result<String, &'static str> {
    if !specifier.starts_with("./") && !specifier.starts_with("../") {
        return Err("not a relative ES module specifier");
    }
    let mut parts: Vec<&str> = source.split('/').collect();
    parts.pop();
    for part in specifier.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err("relative import escapes the analyzed source root");
                }
            }
            _ if part.contains('\\') || part.contains('?') || part.contains('#') => {
                return Err("non-file/escaped module specifier requires explicit resolver");
            }
            _ => parts.push(part),
        }
    }
    if parts.is_empty() {
        return Err("import specifier does not identify a source file");
    }
    Ok(parts.join("/"))
}

fn resolve_normalized_path(normalized: &str, paths: &BTreeSet<String>) -> Result<String, String> {
    let mut candidates = vec![normalized.to_owned()];
    if let Some(base) = normalized.strip_suffix(".js") {
        candidates.push(format!("{base}.ts"));
    } else if let Some(base) = normalized.strip_suffix(".mjs") {
        candidates.push(format!("{base}.mts"));
    } else if let Some(base) = normalized.strip_suffix(".cjs") {
        candidates.push(format!("{base}.cts"));
    } else if Path::new(&normalized).extension().is_none() {
        for suffix in [".ts", ".mts", ".cts", ".js", ".mjs"] {
            candidates.push(format!("{normalized}{suffix}"));
            candidates.push(format!("{normalized}/index{suffix}"));
        }
    }
    let found: Vec<_> = candidates
        .into_iter()
        .filter(|candidate| paths.contains(candidate))
        .collect();
    match found.as_slice() {
        [only] => Ok(only.clone()),
        [] => Err(format!(
            "source target {normalized:?} is absent from the inventory"
        )),
        _ => Err(format!(
            "source target {normalized:?} is ambiguous among {} units",
            found.len()
        )),
    }
}

fn resolve_candidate(
    source: &str,
    specifier: &str,
    paths: &BTreeSet<String>,
) -> Result<String, String> {
    let normalized = normalize_relative_import(source, specifier).map_err(str::to_owned)?;
    resolve_normalized_path(&normalized, paths)
}

fn alias_expansion(rule: &AliasRule, specifier: &str) -> Option<String> {
    if let Some(prefix) = rule.specifier.strip_suffix('*') {
        let captured = specifier.strip_prefix(prefix)?;
        let target_prefix = rule.target.strip_suffix('*')?;
        Some(format!("{target_prefix}{captured}"))
    } else if rule.specifier == specifier {
        Some(rule.target.clone())
    } else {
        None
    }
}

fn valid_alias_rule(rule: &AliasRule) -> bool {
    let name = rule.specifier.as_str();
    let target = rule.target.as_str();
    if name.is_empty()
        || name.starts_with('.')
        || name.starts_with('/')
        || name.contains('\\')
        || name.contains('?')
        || name.contains('#')
        || target.starts_with('/')
        || target.contains('\\')
        || target.contains('?')
        || target.contains('#')
        || name.len() > 200
        || target.len() > 500
    {
        return false;
    }
    let wildcard = name.ends_with("/*");
    if name.contains('*') != wildcard
        || target.contains('*') != wildcard
        || (wildcard && !target.ends_with("/*"))
    {
        return false;
    }
    let stem = target.trim_start_matches("./").trim_end_matches("/*");
    valid_relative_source(stem)
}

fn resolve_alias(
    specifier: &str,
    aliases: &[AliasRule],
    paths: &BTreeSet<String>,
) -> Result<Option<String>, String> {
    let mut matches = aliases
        .iter()
        .filter_map(|rule| alias_expansion(rule, specifier))
        .collect::<Vec<_>>();
    match matches.len() {
        0 => Ok(None),
        1 => {
            let normalized = matches.remove(0);
            let normalized = normalized.trim_start_matches("./");
            if !valid_relative_source(normalized) {
                return Err("alias resolves to unsafe or escaping source path".into());
            }
            resolve_normalized_path(normalized, paths).map(Some)
        }
        _ => Err(format!(
            "alias {specifier:?} matches multiple explicit path rules"
        )),
    }
}

#[must_use]
pub fn inspect_module_graph(units: &[ModuleSource<'_>]) -> ModuleGraph {
    inspect_module_graph_with_aliases(units, &[])
}

#[must_use]
pub fn inspect_module_graph_with_aliases(
    units: &[ModuleSource<'_>],
    aliases: &[AliasRule],
) -> ModuleGraph {
    inspect_module_graph_impl(units, aliases, false)
}

#[must_use]
pub fn inspect_module_graph_for_numeric_cells(
    units: &[ModuleSource<'_>],
    aliases: &[AliasRule],
) -> ModuleGraph {
    inspect_module_graph_impl(units, aliases, true)
}

fn inspect_module_graph_impl(
    units: &[ModuleSource<'_>],
    aliases: &[AliasRule],
    numeric_cells_allowed: bool,
) -> ModuleGraph {
    let mut result = ModuleGraph::default();
    if aliases.len() > 128 {
        result.block("tsconfig.json", 1, "too many alias rules (limit 128)");
    }
    let mut seen_aliases = BTreeSet::new();
    for rule in aliases {
        if !valid_alias_rule(rule) || !seen_aliases.insert(rule.specifier.as_str()) {
            result.block(
                "tsconfig.json",
                1,
                format!("unsafe/duplicate alias rule {:?}", rule.specifier),
            );
        }
    }
    let mut paths = BTreeSet::new();
    for unit in units {
        if !valid_relative_source(unit.path) {
            result.block(
                unit.path,
                1,
                "source path must be a normalized relative path",
            );
        } else if !paths.insert(unit.path.to_owned()) {
            result.block(unit.path, 1, "duplicate source unit path");
        }
    }

    for unit in units {
        if !valid_relative_source(unit.path) {
            continue;
        }
        let mode = match SourceType::from_path(unit.path) {
            Ok(mode) => mode,
            Err(_) => {
                result.block(
                    unit.path,
                    1,
                    "unsupported source extension for ES module parser",
                );
                continue;
            }
        };
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, unit.content, mode).parse();
        if !parsed.diagnostics.is_empty() {
            result.block(
                unit.path,
                1,
                format!(
                    "Oxc parser reported {} diagnostics",
                    parsed.diagnostics.len()
                ),
            );
            continue;
        }

        let mut exports = BTreeSet::new();
        let mut pure_declaration_evaluation = parsed.program.directives.is_empty();
        if !pure_declaration_evaluation {
            result.block(
                unit.path,
                1,
                "module directives require separate initialization semantics",
            );
        }
        for statement in &parsed.program.body {
            match statement {
                AstStmt::ExportDeclaration(export) => {
                    if numeric_cells_allowed
                        && matches!(export.declaration, Declaration::VariableDeclaration(_))
                    {
                        pure_declaration_evaluation = false;
                    } else if let Declaration::FunctionDeclaration(function) = &export.declaration {
                        if let Some(identifier) = &function.id {
                            exports.insert(identifier.name.to_string());
                        } else {
                            pure_declaration_evaluation = false;
                            result.block(
                                unit.path,
                                source_line(unit.content, statement.span().start),
                                "anonymous exported declaration requires explicit binding",
                            );
                        }
                    } else {
                        pure_declaration_evaluation = false;
                        result.block(
                            unit.path,
                            source_line(unit.content, statement.span().start),
                            "non-function export may evaluate state or have module side effects",
                        );
                    }
                }
                AstStmt::ExportDefaultDeclaration(export) => {
                    if let ExportDefaultDeclarationKind::FunctionDeclaration(function) =
                        &export.declaration
                    {
                        if function.id.is_some() {
                            exports.insert("default".to_owned());
                        } else {
                            pure_declaration_evaluation = false;
                            result.block(
                                unit.path,
                                source_line(unit.content, statement.span().start),
                                "anonymous default function not supported by native symbol binding",
                            );
                        }
                    } else {
                        pure_declaration_evaluation = false;
                        result.block(
                            unit.path,
                            source_line(unit.content, statement.span().start),
                            "default expression/class may evaluate module state",
                        );
                    }
                }
                AstStmt::ImportDeclaration(_)
                | AstStmt::ExportFromDeclaration(_)
                | AstStmt::ExportAllDeclaration(_)
                | AstStmt::EmptyStatement(_) => {}
                AstStmt::VariableDeclaration(_) if numeric_cells_allowed => {
                    pure_declaration_evaluation = false;
                }
                _ => {
                    pure_declaration_evaluation = false;
                    result.block(
                        unit.path,
                        source_line(unit.content, statement.span().start),
                        "top-level evaluation/initialization effect unsupported by native project",
                    );
                }
            }
        }
        result.modules.push(GraphModule {
            path: unit.path.into(),
            direct_function_exports: exports.into_iter().collect(),
            pure_declaration_evaluation,
        });

        for statement in &parsed.program.body {
            let edge = match statement {
                AstStmt::ImportDeclaration(declaration) => Some((
                    declaration.source.value.as_str(),
                    declaration.span.start,
                    GraphEdgeKind::Import,
                )),
                AstStmt::ExportFromDeclaration(declaration) => Some((
                    declaration.source.value.as_str(),
                    declaration.span.start,
                    GraphEdgeKind::NamedReexport,
                )),
                AstStmt::ExportAllDeclaration(declaration) => Some((
                    declaration.source.value.as_str(),
                    declaration.span.start,
                    GraphEdgeKind::StarReexport,
                )),
                _ => None,
            };
            if let Some((specifier, start, kind)) = edge {
                let line = source_line(unit.content, start);
                let Some(specifier) = specifier else {
                    result.block(unit.path, line, "module specifier is not a static string");
                    continue;
                };
                let mut named_imports = Vec::new();
                let mut namespace_imports = Vec::new();
                let mut named_reexports = Vec::new();
                if let AstStmt::ExportFromDeclaration(export) = statement {
                    if !matches!(export.export_kind, ImportOrExportKind::Value)
                        || export.with_clause.is_some()
                        || export.specifiers.is_empty()
                    {
                        result.block(
                            unit.path,
                            line,
                            "type-only/attributed/empty re-export unsupported",
                        );
                    }
                    for item in &export.specifiers {
                        if !matches!(item.export_kind, ImportOrExportKind::Value) {
                            result.block(
                                unit.path,
                                line,
                                "type-only re-export binding unsupported",
                            );
                            continue;
                        }
                        match (
                            module_export_name(&item.local),
                            module_export_name(&item.exported),
                        ) {
                            (Some(imported), Some(exported)) => {
                                named_reexports.push(NamedReexport { imported, exported });
                            }
                            _ => result.block(
                                unit.path,
                                line,
                                "string-keyed re-export requires separate native contract",
                            ),
                        }
                    }
                }
                if let AstStmt::ExportAllDeclaration(export) = statement {
                    if export.exported.is_some()
                        || export.with_clause.is_some()
                        || !matches!(export.export_kind, ImportOrExportKind::Value)
                    {
                        result.block(
                            unit.path,
                            line,
                            "namespace/attributed/type-only star export requires separate semantics",
                        );
                    }
                }
                if let AstStmt::ImportDeclaration(import) = statement {
                    if import.phase.is_some()
                        || import.with_clause.is_some()
                        || !matches!(import.import_kind, ImportOrExportKind::Value)
                    {
                        result.block(
                            unit.path,
                            line,
                            "import attributes/phases/type-only declarations unsupported",
                        );
                    }
                    match import.specifiers.as_ref() {
                        Some(specifiers) if !specifiers.is_empty() => {
                            for item in specifiers {
                                if let ImportDeclarationSpecifier::ImportSpecifier(named) = item {
                                    if !matches!(named.import_kind, ImportOrExportKind::Value) {
                                        result.block(
                                            unit.path,
                                            line,
                                            "type-only imported binding unsupported",
                                        );
                                        continue;
                                    }
                                    let imported = match &named.imported {
                                        ModuleExportName::IdentifierName(ident) => {
                                            Some(ident.name.to_string())
                                        }
                                        _ => None,
                                    };
                                    if let Some(imported) = imported {
                                        named_imports.push(NamedImport {
                                            imported,
                                            local: named.local.name.to_string(),
                                        });
                                    } else {
                                        result.block(
                                            unit.path,
                                            line,
                                            "non-identifier imported name unsupported",
                                        );
                                    }
                                } else if let ImportDeclarationSpecifier::ImportDefaultSpecifier(
                                    default,
                                ) = item
                                {
                                    named_imports.push(NamedImport {
                                        imported: "default".to_owned(),
                                        local: default.local.name.to_string(),
                                    });
                                } else if let ImportDeclarationSpecifier::ImportNamespaceSpecifier(
                                    namespace,
                                ) = item
                                {
                                    namespace_imports.push(namespace.local.name.to_string());
                                }
                            }
                        }
                        _ => {
                            result.block(
                                unit.path,
                                line,
                                "side-effect-only/empty import not safe to erase",
                            );
                        }
                    }
                }
                let relative = specifier.starts_with('.');
                let candidate = if relative {
                    resolve_candidate(unit.path, specifier, &paths).map(Some)
                } else {
                    resolve_alias(specifier, aliases, &paths)
                };
                let (resolved, external) = match candidate {
                    Ok(Some(target)) => (Some(target), false),
                    Ok(None) => {
                        result.block(
                            unit.path,
                            line,
                            format!(
                                "external/unmapped package {specifier:?} needs native replacement"
                            ),
                        );
                        (None, true)
                    }
                    Err(reason) => {
                        result.block(unit.path, line, format!("{specifier:?}: {reason}"));
                        (None, !relative)
                    }
                };
                result.edges.push(GraphEdge {
                    source: unit.path.into(),
                    line,
                    source_offset: start,
                    specifier: specifier.into(),
                    resolved,
                    external,
                    kind,
                    named_imports,
                    namespace_imports,
                    named_reexports,
                });
            }
        }
    }
    result.modules.sort_by(|a, b| a.path.cmp(&b.path));
    result.edges.sort_by(|a, b| {
        (&a.source, a.source_offset, &a.specifier).cmp(&(&b.source, b.source_offset, &b.specifier))
    });
    result
        .blockers
        .sort_by(|a, b| (&a.file, a.line, &a.reason).cmp(&(&b.file, b.line, &b.reason)));
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_relative_import_and_js_specifier_to_ts_source() {
        let graph = inspect_module_graph(&[
            ModuleSource {
                path: "src/use.ts",
                content: "import { plus as local } from './math.js';\nexport function answer(): number {return local(1, 2);}",
            },
            ModuleSource {
                path: "src/math.ts",
                content: "export function plus(a: number, b: number): number {return a+b;}",
            },
        ]);
        assert!(graph.paths_resolved(), "{:?}", graph.blockers);
        assert_eq!(graph.edges.len(), 1);
        assert_eq!(graph.edges[0].resolved.as_deref(), Some("src/math.ts"));
        assert_eq!(graph.edges[0].line, 1);
        assert_eq!(
            graph.edges[0].named_imports,
            vec![NamedImport {
                imported: "plus".into(),
                local: "local".into(),
            }]
        );
        assert_eq!(
            graph.modules[0].direct_function_exports,
            vec!["plus".to_owned()]
        );
    }

    #[test]
    fn unknown_external_ambiguous_and_root_escapes_remain_blockers() {
        let graph = inspect_module_graph(&[
            ModuleSource {
                path: "src/user.ts",
                content: "import './missing';\nimport 'npm-package';\nimport './both';\nimport '../../escape';\nexport function safe(): number {return 3;}",
            },
            ModuleSource {
                path: "src/both.js",
                content: "export function x() {return 1;}",
            },
            ModuleSource {
                path: "src/both.ts",
                content: "export function x(): number {return 1;}",
            },
        ]);
        assert!(!graph.paths_resolved());
        assert_eq!(graph.edges.len(), 4);
        assert!(graph.blockers.len() >= 4);
        assert!(
            graph
                .blockers
                .iter()
                .any(|b| b.reason.contains("ambiguous"))
        );
        assert!(graph.blockers.iter().any(|b| b.reason.contains("escapes")));
        assert!(
            graph
                .blockers
                .iter()
                .any(|b| b.reason.contains("native replacement"))
        );
    }

    #[test]
    fn strict_alias_maps_only_inventory_backed_sources() {
        let units = [
            ModuleSource {
                path: "src/entry.ts",
                content: "import { twice } from '@calc/math';\nexport function score(n: number): number {return twice(n);}",
            },
            ModuleSource {
                path: "src/math.ts",
                content: "export function twice(n: number): number {return n*2;}",
            },
        ];
        let aliases = [AliasRule {
            specifier: "@calc/*".into(),
            target: "src/*".into(),
        }];
        let resolved = inspect_module_graph_with_aliases(&units, &aliases);
        assert!(resolved.paths_resolved(), "{:?}", resolved.blockers);
        assert_eq!(resolved.edges[0].resolved.as_deref(), Some("src/math.ts"));
        assert!(!resolved.edges[0].external);
        let none = inspect_module_graph(&units);
        assert!(!none.paths_resolved());
        assert!(none.edges[0].external);
    }

    #[test]
    fn unsafe_or_ambiguous_aliases_are_never_silently_selected() {
        let units = [
            ModuleSource {
                path: "src/entry.ts",
                content: "import { x } from '@lib/math';",
            },
            ModuleSource {
                path: "src/math.ts",
                content: "export function x(): number {return 1;}",
            },
        ];
        let aliases = [
            AliasRule {
                specifier: "@lib/*".into(),
                target: "src/*".into(),
            },
            AliasRule {
                specifier: "@lib/math".into(),
                target: "src/math".into(),
            },
        ];
        let ambiguous = inspect_module_graph_with_aliases(&units, &aliases);
        assert!(!ambiguous.paths_resolved());
        assert!(
            ambiguous
                .blockers
                .iter()
                .any(|b| b.reason.contains("multiple explicit"))
        );
        let escape = [AliasRule {
            specifier: "@lib/*".into(),
            target: "../*".into(),
        }];
        let bad = inspect_module_graph_with_aliases(&units, &escape);
        assert!(
            bad.blockers
                .iter()
                .any(|b| b.reason.contains("unsafe/duplicate"))
        );
    }

    #[test]
    fn side_effect_and_namespace_imports_have_explicit_blockers() {
        let graph = inspect_module_graph(&[
            ModuleSource {
                path: "entry.ts",
                content: "import './side';\nimport * as lib from './side';",
            },
            ModuleSource {
                path: "side.ts",
                content: "export function side(): number {return 1;}",
            },
        ]);
        assert!(!graph.paths_resolved());
        assert!(
            graph
                .blockers
                .iter()
                .any(|b| b.reason.contains("side-effect"))
        );
        assert_eq!(
            graph
                .edges
                .iter()
                .find(|edge| edge.specifier == "./side" && !edge.namespace_imports.is_empty())
                .unwrap()
                .namespace_imports,
            vec!["lib".to_owned()]
        );
    }

    #[test]
    fn default_function_import_is_resolved_without_running_modules() {
        let graph = inspect_module_graph(&[
            ModuleSource {
                path: "src/app.ts",
                content: "import double from './math';\nexport function run(n: number): number {return double(n);}",
            },
            ModuleSource {
                path: "src/math.ts",
                content: "export default function twice(n: number): number {return n*2;}",
            },
        ]);
        assert!(graph.paths_resolved(), "{:?}", graph.blockers);
        assert_eq!(
            graph.edges[0].named_imports,
            vec![NamedImport {
                imported: "default".into(),
                local: "double".into(),
            }]
        );
        assert!(
            graph
                .modules
                .iter()
                .all(|module| module.pure_declaration_evaluation)
        );
        assert_eq!(
            graph
                .modules
                .iter()
                .find(|module| module.path == "src/math.ts")
                .unwrap()
                .direct_function_exports,
            vec!["default".to_owned()]
        );
    }

    #[test]
    fn module_init_effects_are_refused_as_a_graph_blocker() {
        let graph = inspect_module_graph(&[
            ModuleSource {
                path: "src/app.ts",
                content: "import { twice } from './math';\nexport function run(n: number): number {return twice(n);}",
            },
            ModuleSource {
                path: "src/math.ts",
                content: "const token = globalThis.token;\nexport function twice(n: number): number {return n*2;}",
            },
        ]);
        assert!(!graph.paths_resolved());
        assert!(
            graph
                .blockers
                .iter()
                .any(|issue| issue.reason.contains("top-level evaluation"))
        );
        assert!(
            !graph
                .modules
                .iter()
                .find(|module| module.path == "src/math.ts")
                .unwrap()
                .pure_declaration_evaluation
        );
    }

    #[test]
    fn anonymous_default_expression_or_namespace_is_not_assumed_pure() {
        let graph = inspect_module_graph(&[
            ModuleSource {
                path: "a.ts",
                content: "export default (() => { return 2; })();",
            },
            ModuleSource {
                path: "b.ts",
                content: "export default function (n: number): number {return n;}",
            },
        ]);
        assert!(!graph.paths_resolved());
        assert!(
            graph
                .blockers
                .iter()
                .any(|issue| issue.reason.contains("default expression"))
        );
        assert!(
            graph
                .blockers
                .iter()
                .any(|issue| issue.reason.contains("anonymous default"))
        );
    }

    #[test]
    fn namespace_import_records_static_alias_but_not_a_runtime_vm() {
        let graph = inspect_module_graph(&[
            ModuleSource {
                path: "entry.ts",
                content: "import * as math from './math';\nexport function twice(n: number): number {return math.double(n);}",
            },
            ModuleSource {
                path: "math.ts",
                content: "export function double(n: number): number {return n*2;}",
            },
        ]);
        assert!(graph.paths_resolved(), "{:?}", graph.blockers);
        assert_eq!(graph.edges[0].namespace_imports, vec!["math".to_owned()]);
        assert_eq!(graph.edges[0].resolved.as_deref(), Some("math.ts"));
    }

    #[test]
    fn named_reexport_keeps_local_and_public_names() {
        let graph = inspect_module_graph(&[
            ModuleSource {
                path: "barrel.ts",
                content: "export { twice as double } from './math';",
            },
            ModuleSource {
                path: "math.ts",
                content: "export function twice(n: number): number {return n*2;}",
            },
        ]);
        assert!(graph.paths_resolved(), "{:?}", graph.blockers);
        assert_eq!(graph.edges[0].kind, GraphEdgeKind::NamedReexport);
        assert_eq!(
            graph.edges[0].named_reexports,
            vec![NamedReexport {
                imported: "twice".into(),
                exported: "double".into(),
            }]
        );
    }

    #[test]
    fn preserves_reexport_edges_and_rejects_invalid_inventory() {
        let graph = inspect_module_graph(&[
            ModuleSource {
                path: "a.ts",
                content: "export { foo } from './b';\nexport * from './b';",
            },
            ModuleSource {
                path: "b.ts",
                content: "export function foo(): number {return 2;}",
            },
            ModuleSource {
                path: "../invalid.ts",
                content: "",
            },
            ModuleSource {
                path: "b.ts",
                content: "",
            },
        ]);
        assert_eq!(graph.edges.len(), 2);
        assert!(
            graph
                .edges
                .iter()
                .all(|edge| edge.resolved.as_deref() == Some("b.ts"))
        );
        assert_eq!(graph.blockers.len(), 2);
    }

    #[test]
    fn plain_star_is_inventory_edge_but_namespace_form_is_blocked() {
        let units = [
            ModuleSource {
                path: "barrel.ts",
                content: "export * from './math';",
            },
            ModuleSource {
                path: "math.ts",
                content: "export function double(x: number): number {return x*2;}",
            },
        ];
        let graph = inspect_module_graph(&units);
        assert!(graph.paths_resolved(), "{:?}", graph.blockers);
        assert_eq!(graph.edges[0].kind, GraphEdgeKind::StarReexport);
        assert_eq!(graph.edges[0].resolved.as_deref(), Some("math.ts"));

        let forbidden = inspect_module_graph(&[
            ModuleSource {
                path: "barrel.ts",
                content: "export * as namespace from './math';",
            },
            units[1],
        ]);
        assert!(!forbidden.paths_resolved());
        assert!(
            forbidden
                .blockers
                .iter()
                .any(|issue| issue.reason.contains("namespace"))
        );
    }
}
