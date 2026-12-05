use crate::ir::{NumericFunction, emit_rust};
use crate::transpile::translate_typescript;
use rustify_core::{Analysis, SourceLanguage};
use serde::{Deserialize, Serialize};
use std::fmt::Display;

pub const PROJECT_SCHEMA: &str = "rustify/project-translate@1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectModule {
    pub source: String,
    pub module: String,
    pub source_fingerprint: String,
    pub functions: Vec<NumericFunction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectBlocker {
    pub file: String,
    pub line: usize,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectTranslation {
    pub schema: String,
    pub source_root: String,
    pub source_files: usize,
    pub translated_files: usize,
    pub modules: Vec<ProjectModule>,
    pub blockers: Vec<ProjectBlocker>,
    pub verified_against_original: bool,
    pub final_app_ready: bool,
}

impl ProjectTranslation {
    #[must_use]
    pub fn complete(&self) -> bool {
        !self.modules.is_empty() && self.blockers.is_empty()
    }
}

fn fingerprint(bytes: &[u8]) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

pub(crate) fn module_name(path: &str) -> String {
    let leaf = path.rsplit('/').next().unwrap_or("source");
    let stem = leaf.split('.').next().unwrap_or("source");
    let mut base = stem
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .map(|c| c.to_ascii_lowercase())
        .take(36)
        .collect::<String>();
    if base.is_empty() {
        base = "source".to_owned();
    }
    format!("unit_{}_{}", base, fingerprint(path.as_bytes()))
}

fn push_block(report: &mut ProjectTranslation, file: &str, line: usize, reason: &str) {
    report.blockers.push(ProjectBlocker {
        file: file.to_owned(),
        line,
        reason: reason.to_owned(),
    });
}

#[must_use]
pub fn translate_project<E: Display>(
    analysis: &Analysis,
    mut load: impl FnMut(&str) -> Result<String, E>,
) -> ProjectTranslation {
    let mut report = ProjectTranslation {
        schema: PROJECT_SCHEMA.to_owned(),
        source_root: analysis.root.clone(),
        source_files: 0,
        translated_files: 0,
        modules: Vec::new(),
        blockers: Vec::new(),
        verified_against_original: false,
        final_app_ready: false,
    };
    let mut files = analysis.files.iter().collect::<Vec<_>>();
    files.sort_by(|a, b| a.path.cmp(&b.path));

    for file in files {
        if file.language == SourceLanguage::Unknown {
            continue;
        }
        report.source_files += 1;
        if file.language != SourceLanguage::TypeScript
            || ![".ts", ".mts", ".cts"]
                .iter()
                .any(|ext| file.path.ends_with(ext))
        {
            push_block(
                &mut report,
                &file.path,
                1,
                "source language/JSX not supported in this automatic converter; port manually",
            );
            continue;
        }
        if file.bytes > 4 * 1024 * 1024 {
            push_block(&mut report, &file.path, 1, "source file exceeds 4 MiB");
            continue;
        }
        match load(&file.path) {
            Err(error) => push_block(
                &mut report,
                &file.path,
                1,
                &format!("cannot read source for IR conversion: {error}"),
            ),
            Ok(source) => {
                let lowered = translate_typescript(&file.path, &source);
                for blocker in lowered.blockers {
                    push_block(
                        &mut report,
                        &file.path,
                        blocker.source_line,
                        &blocker.reason,
                    );
                }
                if !lowered.functions.is_empty() {
                    report.translated_files += 1;
                    report.modules.push(ProjectModule {
                        source: file.path.clone(),
                        module: module_name(&file.path),
                        source_fingerprint: fingerprint(source.as_bytes()),
                        functions: lowered.functions,
                    });
                }
            }
        }
    }
    if report.source_files == 0 {
        push_block(
            &mut report,
            &analysis.root,
            1,
            "no supported source files found",
        );
    }
    if analysis.unscanned_sources > 0 {
        push_block(
            &mut report,
            &analysis.root,
            1,
            &format!(
                "{} files were not lexically scanned by the initial inventory",
                analysis.unscanned_sources
            ),
        );
    }
    report
}

#[must_use]
pub fn emit_project_lib(report: &ProjectTranslation) -> String {
    let mut rust = String::from(
        "//! Rustify generated native library. Manual review and behavior replay required.\n         #![forbid(unsafe_code)]\n\n",
    );
    for unit in &report.modules {
        rust.push_str(&format!(
            "/// Ported from {:?} (source fingerprint {}).\npub mod {} {{\n",
            unit.source, unit.source_fingerprint, unit.module
        ));
        rust.push_str(&emit_rust(&unit.functions));
        rust.push_str("}\n\n");
    }
    rust
}

#[must_use]
pub fn emit_project_manifest(package_name: &str) -> String {
    let safe = package_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect::<String>();
    let package_name = if safe.is_empty() {
        "rustify_port"
    } else {
        &safe
    };
    format!(
        "[package]\nname = \"{package_name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n         publish = false\n\n[lib]\npath = \"src/lib.rs\"\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustify_core::{ANALYSIS_SCHEMA, SourceFile};

    fn analysis(files: &[(&str, SourceLanguage)]) -> Analysis {
        Analysis {
            schema: ANALYSIS_SCHEMA.to_owned(),
            root: "fixture".to_owned(),
            files: files
                .iter()
                .map(|(path, language)| SourceFile {
                    path: (*path).to_owned(),
                    language: *language,
                    bytes: 42,
                })
                .collect(),
            risks: Vec::new(),
            unscanned_sources: 0,
        }
    }

    #[test]
    fn translates_multiple_files_into_stable_rust_modules() {
        let inventory = analysis(&[
            ("b.ts", SourceLanguage::TypeScript),
            ("a.ts", SourceLanguage::TypeScript),
        ]);
        let report = translate_project(&inventory, |path| -> Result<String, String> {
            Ok(format!(
                "export function {}(x: number): number {{ return x + 1; }}",
                if path == "a.ts" { "alpha" } else { "beta" }
            ))
        });
        assert!(report.complete(), "{:?}", report.blockers);
        assert_eq!(report.modules.len(), 2);
        assert_eq!(report.modules[0].source, "a.ts");
        assert!(emit_project_lib(&report).contains("pub fn alpha(x: f64) -> f64"));
        assert!(!emit_project_manifest("rustify_port").contains("node"));
    }

    #[test]
    fn unsupported_files_make_partial_output_explicit() {
        let inventory = analysis(&[
            ("one.ts", SourceLanguage::TypeScript),
            ("two.js", SourceLanguage::JavaScript),
        ]);
        let report = translate_project(&inventory, |_| -> Result<String, String> {
            Ok("export function alpha(x: number): number {return x;}".into())
        });
        assert!(!report.complete());
        assert_eq!(report.modules.len(), 1);
        assert_eq!(report.blockers.len(), 1);
        assert!(!report.final_app_ready);
    }

    #[test]
    fn generated_manifest_and_comments_reject_text_injection() {
        let manifest = emit_project_manifest("ok\"\n[dependencies]\ninjected = \"*\"");
        assert!(manifest.contains("name = \"okdependenciesinjected\""));
        assert!(!manifest.contains("[dependencies]"));

        let report = ProjectTranslation {
            schema: PROJECT_SCHEMA.to_owned(),
            source_root: "fixture".to_owned(),
            source_files: 1,
            translated_files: 1,
            modules: vec![ProjectModule {
                source: "safe.ts\n#[unsafe(no_mangle)]".into(),
                module: "unit_safe_0".into(),
                source_fingerprint: "00000000".into(),
                functions: vec![],
            }],
            blockers: vec![],
            verified_against_original: false,
            final_app_ready: false,
        };
        let emitted = emit_project_lib(&report);
        assert!(emitted.contains("safe.ts\\n"));
        assert!(!emitted.contains("safe.ts\n#[unsafe(no_mangle)]"));
    }

    #[test]
    fn empty_input_is_never_a_success() {
        let inventory = analysis(&[]);
        let report =
            translate_project(&inventory, |_| -> Result<String, String> { unreachable!() });
        assert!(!report.complete());
    }
}

use crate::module_cells::{ModuleCellInventory, inspect_module_cells};
use crate::module_graph::{
    AliasRule, GraphEdgeKind, ModuleGraph, ModuleSource, inspect_module_graph_with_aliases,
};
use crate::module_semantics::{ModuleSemanticsPlan, plan_static_module_semantics_for_entrypoint};
use crate::structured::{
    ResolvedImport, ResolvedReexport, STRUCTURED_SCHEMA, StructuredReport,
    emit_native_items_with_externals, lower_pure_js, lower_typed_ts_with_imports,
    scan_typed_export_signatures,
};
use rustify_core::ir::{
    Dependency, EffectSummary, ErrorSemantics, Function as NativeFunction,
    Module as UniversalModule, NumberSemantics, Project as UniversalProject, SourceSemantics,
    StringSemantics, SymbolId, UNIVERSAL_IR_SCHEMA, UnitCoverage, validate_project,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const TYPED_PROJECT_SCHEMA: &str = "rustify/project-structured@1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TypedProjectModule {
    pub source: String,
    pub module: String,
    pub source_fingerprint: String,
    pub functions: Vec<NativeFunction>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TypedProjectTranslation {
    pub schema: String,
    #[serde(default)]
    pub module_graph: ModuleGraph,
    #[serde(default)]
    pub module_cells: ModuleCellInventory,
    #[serde(default)]
    pub module_semantics: Option<ModuleSemanticsPlan>,
    #[serde(default)]
    pub requested_entrypoint: Option<String>,
    #[serde(default)]
    pub resolved_exports: BTreeMap<String, BTreeMap<String, SymbolId>>,
    #[serde(default)]
    pub reexport_only_files: Vec<String>,
    #[serde(default)]
    pub applied_aliases: Vec<AliasRule>,
    pub source_root: String,
    pub source_files: usize,
    pub translated_files: usize,
    pub modules: Vec<TypedProjectModule>,
    pub blockers: Vec<ProjectBlocker>,
    pub verified_against_original: bool,
    pub final_app_ready: bool,
}

impl TypedProjectTranslation {
    #[must_use]
    pub fn complete(&self) -> bool {
        !self.modules.is_empty() && self.blockers.is_empty()
    }
}

#[must_use]
pub fn translate_typed_project<E: Display>(
    analysis: &Analysis,
    load: impl FnMut(&str) -> Result<String, E>,
) -> TypedProjectTranslation {
    translate_typed_project_with_aliases(analysis, load, &[])
}

#[must_use]
pub fn translate_typed_project_with_aliases<E: Display>(
    analysis: &Analysis,
    load: impl FnMut(&str) -> Result<String, E>,
    aliases: &[AliasRule],
) -> TypedProjectTranslation {
    translate_typed_project_with_entrypoint(analysis, load, aliases, None)
}

#[must_use]
pub fn translate_typed_project_with_entrypoint<E: Display>(
    analysis: &Analysis,
    mut load: impl FnMut(&str) -> Result<String, E>,
    aliases: &[AliasRule],
    requested_entrypoint: Option<&str>,
) -> TypedProjectTranslation {
    let mut result = TypedProjectTranslation {
        schema: TYPED_PROJECT_SCHEMA.into(),
        module_graph: ModuleGraph::default(),
        module_cells: ModuleCellInventory::default(),
        module_semantics: None,
        requested_entrypoint: requested_entrypoint.map(str::to_owned),
        resolved_exports: BTreeMap::new(),
        reexport_only_files: Vec::new(),
        applied_aliases: aliases.to_vec(),
        source_root: analysis.root.clone(),
        source_files: 0,
        translated_files: 0,
        modules: Vec::new(),
        blockers: Vec::new(),
        verified_against_original: false,
        final_app_ready: false,
    };
    let mut files = analysis.files.iter().collect::<Vec<_>>();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let mut input_sources = Vec::new();
    for file in files {
        if file.language == SourceLanguage::Unknown {
            continue;
        }
        result.source_files += 1;
        if !matches!(
            file.language,
            SourceLanguage::TypeScript | SourceLanguage::JavaScript
        ) || ![".ts", ".mts", ".cts", ".js", ".mjs"]
            .iter()
            .any(|ext| file.path.ends_with(ext))
        {
            result.blockers.push(ProjectBlocker {
                file: file.path.clone(),
                line: 1,
                reason: "unsupported language or source extension for owned TS/JS lowering".into(),
            });
            continue;
        }
        if file.bytes > 4 * 1024 * 1024 {
            result.blockers.push(ProjectBlocker {
                file: file.path.clone(),
                line: 1,
                reason: "file exceeds 4 MiB typed TypeScript limit".into(),
            });
            continue;
        }
        match load(&file.path) {
            Err(err) => result.blockers.push(ProjectBlocker {
                file: file.path.clone(),
                line: 1,
                reason: format!("source file could not be read: {err}"),
            }),
            Ok(source) => {
                input_sources.push((file.path.clone(), source));
            }
        }
    }
    if result.source_files == 0 {
        result.blockers.push(ProjectBlocker {
            file: analysis.root.clone(),
            line: 1,
            reason: "no source units discovered in input project".into(),
        });
    }
    if analysis.unscanned_sources > 0 {
        result.blockers.push(ProjectBlocker {
            file: analysis.root.clone(),
            line: 1,
            reason: format!(
                "{} unreadable or oversized source units skipped by initial analysis",
                analysis.unscanned_sources
            ),
        });
    }
    let graph_units = input_sources
        .iter()
        .map(|(path, source)| ModuleSource {
            path,
            content: source,
        })
        .collect::<Vec<_>>();
    result.module_graph = inspect_module_graph_with_aliases(&graph_units, aliases);
    result.module_cells = inspect_module_cells(&graph_units, &result.module_graph);
    for blocker in &result.module_cells.blockers {
        result.blockers.push(ProjectBlocker {
            file: analysis.root.clone(),
            line: 1,
            reason: format!("module lexical cell inventory: {blocker}"),
        });
    }
    for blocker in &result.module_graph.blockers {
        result.blockers.push(ProjectBlocker {
            file: blocker.file.clone(),
            line: blocker.line,
            reason: format!("module graph: {}", blocker.reason),
        });
    }
    if has_module_cycle(&result.module_graph) {
        result.blockers.push(ProjectBlocker {
            file: analysis.root.clone(),
            line: 1,
            reason: "cyclic static module imports require a separate initialization proof".into(),
        });
    }

    let mut available = BTreeMap::new();
    for (path, source) in &input_sources {
        if matches!(
            SourceLanguage::from_path(Path::new(path)),
            SourceLanguage::TypeScript
        ) {
            match scan_typed_export_signatures(path, source) {
                Ok(signatures) => {
                    available.insert(path.clone(), signatures);
                }
                Err(reason) => result.blockers.push(ProjectBlocker {
                    file: path.clone(),
                    line: 1,
                    reason: format!("typed export signatures: {reason}"),
                }),
            }
        }
    }

    let reexport_edges = result
        .module_graph
        .edges
        .iter()
        .filter(|edge| {
            matches!(
                edge.kind,
                GraphEdgeKind::NamedReexport | GraphEdgeKind::StarReexport
            )
        })
        .collect::<Vec<_>>();
    let explicit_names = available
        .iter()
        .map(|(path, signatures)| {
            (
                path.clone(),
                signatures.keys().cloned().collect::<BTreeSet<_>>(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut seen_named_reexports = BTreeSet::new();
    for edge in &reexport_edges {
        if edge.kind == GraphEdgeKind::NamedReexport {
            for binding in &edge.named_reexports {
                if !seen_named_reexports.insert((edge.source.clone(), binding.exported.clone()))
                    || explicit_names
                        .get(&edge.source)
                        .is_some_and(|names| names.contains(&binding.exported))
                {
                    result.blockers.push(ProjectBlocker {
                        file: edge.source.clone(),
                        line: edge.line,
                        reason: format!(
                            "duplicate/redeclared re-exported name {}",
                            binding.exported
                        ),
                    });
                }
            }
        }
    }

    let max_passes = result.module_graph.modules.len().saturating_add(1);
    for _ in 0..max_passes {
        let mut progressed = false;
        for edge in &reexport_edges {
            let Some(target) = edge.resolved.as_ref() else {
                continue;
            };
            match edge.kind {
                GraphEdgeKind::NamedReexport => {
                    for binding in &edge.named_reexports {
                        let signature = available
                            .get(target)
                            .and_then(|exports| exports.get(&binding.imported))
                            .cloned();
                        if let Some(mut signature) = signature {
                            let bindings = available.entry(edge.source.clone()).or_default();
                            if !bindings.contains_key(&binding.exported) {
                                signature.name = binding.exported.clone();
                                bindings.insert(binding.exported.clone(), signature);
                                progressed = true;
                            }
                        }
                    }
                }
                GraphEdgeKind::StarReexport => {
                    if let Some(exports) = available.get(target).cloned() {
                        let bindings = available.entry(edge.source.clone()).or_default();
                        for (name, mut signature) in exports {
                            if name == "default" {
                                continue;
                            }
                            if let std::collections::btree_map::Entry::Vacant(slot) =
                                bindings.entry(name.clone())
                            {
                                signature.name = name;
                                slot.insert(signature);
                                progressed = true;
                            }
                        }
                    }
                }
                GraphEdgeKind::Import => {}
            }
        }
        if !progressed {
            break;
        }
    }

    let mut star_names = BTreeMap::<(String, String), Vec<String>>::new();
    for edge in &reexport_edges {
        match edge.kind {
            GraphEdgeKind::NamedReexport => {
                for binding in &edge.named_reexports {
                    let actual = available
                        .get(&edge.source)
                        .and_then(|exports| exports.get(&binding.exported))
                        .map(|signature| &signature.symbol);
                    let expected = edge
                        .resolved
                        .as_ref()
                        .and_then(|target| available.get(target))
                        .and_then(|exports| exports.get(&binding.imported))
                        .map(|signature| &signature.symbol);
                    if expected.is_none() || expected != actual {
                        result.blockers.push(ProjectBlocker {
                            file: edge.source.clone(),
                            line: edge.line,
                            reason: format!(
                                "re-export {} as {} does not resolve to one typed native function",
                                binding.imported, binding.exported
                            ),
                        });
                    }
                }
            }
            GraphEdgeKind::StarReexport => {
                let exports = edge
                    .resolved
                    .as_ref()
                    .and_then(|target| available.get(target));
                if exports.is_none_or(|functions| functions.is_empty()) {
                    result.blockers.push(ProjectBlocker {
                        file: edge.source.clone(),
                        line: edge.line,
                        reason: format!(
                            "star re-export from {:?} has no typed function exports",
                            edge.specifier
                        ),
                    });
                    continue;
                }
                if let Some(exports) = exports {
                    for (name, target_signature) in exports {
                        if name == "default" {
                            continue;
                        }
                        star_names
                            .entry((edge.source.clone(), name.clone()))
                            .or_default()
                            .push(edge.specifier.clone());
                        let actual = available
                            .get(&edge.source)
                            .and_then(|bindings| bindings.get(name))
                            .map(|signature| &signature.symbol);
                        if actual != Some(&target_signature.symbol) {
                            result.blockers.push(ProjectBlocker {
                                file: edge.source.clone(),
                                line: edge.line,
                                reason: format!(
                                    "star re-export {name} resolves to conflicting symbols"
                                ),
                            });
                        }
                    }
                }
            }
            GraphEdgeKind::Import => {}
        }
    }
    for ((path, name), routes) in star_names {
        let explicit = explicit_names
            .get(&path)
            .is_some_and(|names| names.contains(&name))
            || seen_named_reexports.contains(&(path.clone(), name.clone()));
        if routes.len() > 1 || explicit {
            result.blockers.push(ProjectBlocker {
                file: path,
                line: 1,
                reason: format!(
                    "ambiguous star re-export {name}: {} routes or an explicit same-name export",
                    routes.len()
                ),
            });
        }
    }
    result.resolved_exports = available
        .iter()
        .map(|(path, signatures)| {
            (
                path.clone(),
                signatures
                    .iter()
                    .map(|(name, signature)| (name.clone(), signature.symbol.clone()))
                    .collect(),
            )
        })
        .collect();

    for (path, source) in &input_sources {
        let mut imports = Vec::new();
        let mut reexports = Vec::new();
        let mut star_reexports = Vec::new();
        for edge in result
            .module_graph
            .edges
            .iter()
            .filter(|edge| edge.source == *path)
        {
            if edge.kind == GraphEdgeKind::NamedReexport {
                for binding in &edge.named_reexports {
                    if let Some(target) = edge.resolved.as_ref() {
                        if result
                            .resolved_exports
                            .get(target)
                            .and_then(|exports| exports.get(&binding.imported))
                            .is_some()
                        {
                            reexports.push(ResolvedReexport {
                                specifier: edge.specifier.clone(),
                                imported: binding.imported.clone(),
                                exported: binding.exported.clone(),
                            });
                        }
                    }
                }
                continue;
            }
            if edge.kind == GraphEdgeKind::StarReexport {
                if let Some(target) = &edge.resolved {
                    if available
                        .get(target)
                        .is_some_and(|exports| !exports.is_empty())
                    {
                        star_reexports.push(edge.specifier.clone());
                    }
                }
                continue;
            }
            let Some(target) = edge.resolved.as_deref() else {
                continue;
            };
            for namespace in &edge.namespace_imports {
                let exports = available.get(target);
                if exports.is_none_or(
                    |functions: &BTreeMap<String, crate::structured::Signature>| {
                        functions.is_empty()
                    },
                ) {
                    result.blockers.push(ProjectBlocker {
                        file: path.clone(),
                        line: edge.line,
                        reason: format!(
                            "namespace {namespace} from {target:?} has no typed exported functions"
                        ),
                    });
                    continue;
                }
                if let Some(exports) = exports {
                    for (name, signature) in exports {
                        imports.push(ResolvedImport {
                            specifier: edge.specifier.clone(),
                            imported: name.clone(),
                            local: format!("{namespace}.{name}"),
                            target: signature.symbol.clone(),
                            parameters: signature.params.iter().map(|(_, ty)| ty.clone()).collect(),
                            returns: signature.returns.clone(),
                        });
                    }
                }
            }
            for named in &edge.named_imports {
                let target_signature = available.get(target).and_then(
                    |signatures: &BTreeMap<String, crate::structured::Signature>| {
                        signatures.get(&named.imported)
                    },
                );
                if let Some(signature) = target_signature {
                    imports.push(ResolvedImport {
                        specifier: edge.specifier.clone(),
                        imported: named.imported.clone(),
                        local: named.local.clone(),
                        target: signature.symbol.clone(),
                        parameters: signature.params.iter().map(|(_, ty)| ty.clone()).collect(),
                        returns: signature.returns.clone(),
                    });
                } else {
                    result.blockers.push(ProjectBlocker {
                        file: path.clone(),
                        line: edge.line,
                        reason: format!(
                            "import {} from {:?} has no typed direct exported function",
                            named.imported, target
                        ),
                    });
                }
            }
        }
        let lowered = if matches!(
            SourceLanguage::from_path(Path::new(path)),
            SourceLanguage::JavaScript
        ) {
            lower_pure_js(path, source)
        } else {
            lower_typed_ts_with_imports(path, source, &imports, &reexports, &star_reexports)
        };
        let lowered_unblocked = lowered.blockers.is_empty();
        for issue in lowered.blockers {
            result.blockers.push(ProjectBlocker {
                file: issue.span.file,
                line: issue.span.line as usize,
                reason: format!("{}: {}", issue.construct, issue.reason),
            });
        }
        if !lowered.functions.is_empty() {
            result.translated_files += 1;
            result.modules.push(TypedProjectModule {
                source: path.clone(),
                module: module_name(path),
                source_fingerprint: fingerprint(source.as_bytes()),
                functions: lowered.functions,
            });
        } else if lowered_unblocked && (!reexports.is_empty() || !star_reexports.is_empty()) {
            result.translated_files += 1;
            result.reexport_only_files.push(path.clone());
        }
    }
    match plan_static_module_semantics_for_entrypoint(
        &result.module_graph,
        &result.resolved_exports,
        requested_entrypoint,
    ) {
        Ok(plan) => result.module_semantics = Some(plan),
        Err(reason) => {
            result.blockers.push(ProjectBlocker {
                file: result.source_root.clone(),
                line: 1,
                reason: format!("module instantiation/evaluation proof: {reason}"),
            });
        }
    }
    result
}

pub(crate) fn has_module_cycle(graph: &ModuleGraph) -> bool {
    let mut incoming = BTreeMap::<&str, usize>::new();
    let mut dependents = BTreeMap::<&str, Vec<&str>>::new();
    for module in &graph.modules {
        incoming.insert(&module.path, 0);
    }
    for edge in &graph.edges {
        if let Some(target) = edge.resolved.as_deref() {
            if let Some(count) = incoming.get_mut(edge.source.as_str()) {
                *count += 1;
                dependents.entry(target).or_default().push(&edge.source);
            }
        }
    }
    let mut ready = incoming
        .iter()
        .filter_map(|(path, count)| (*count == 0).then_some(*path))
        .collect::<BTreeSet<_>>();
    let mut consumed = 0;
    while let Some(path) = ready.pop_first() {
        consumed += 1;
        if let Some(users) = dependents.get(path) {
            for user in users {
                if let Some(count) = incoming.get_mut(user) {
                    *count -= 1;
                    if *count == 0 {
                        ready.insert(user);
                    }
                }
            }
        }
    }
    consumed != incoming.len()
}

pub fn emit_typed_project_lib(
    report: &TypedProjectTranslation,
    allow_partial: bool,
) -> Result<String, String> {
    if !report.complete() && !allow_partial {
        return Err("native project contains unresolved blockers; allow_partial required".into());
    }
    if report.modules.is_empty() {
        return Err("no code was lowered into the native project".into());
    }
    if !report.module_cells.cells.is_empty()
        || !report.module_cells.aliases.is_empty()
        || !report.module_cells.blockers.is_empty()
    {
        return Err("module lexical state has no verified native live-cell lowering".into());
    }
    let verified_plan = plan_static_module_semantics_for_entrypoint(
        &report.module_graph,
        &report.resolved_exports,
        report.requested_entrypoint.as_deref(),
    )?;
    if report.module_semantics.as_ref() != Some(&verified_plan) {
        return Err("native module semantics proof is missing or stale".into());
    }
    if report.module_graph.modules.is_empty()
        || report
            .module_graph
            .modules
            .iter()
            .any(|module| !module.pure_declaration_evaluation)
    {
        return Err("module initialization effects are not proven safe for native emission".into());
    }
    let mut module_lookup = BTreeMap::new();
    for unit in &report.modules {
        if module_name(&unit.source) != unit.module
            || module_lookup.insert(unit.source.as_str(), unit).is_some()
        {
            return Err("duplicate/untrusted native module name or source path".into());
        }
    }
    let mut native_by_symbol = BTreeMap::<SymbolId, (String, String)>::new();
    for unit in &report.modules {
        for function in &unit.functions {
            if native_by_symbol
                .insert(
                    function.symbol.clone(),
                    (unit.module.clone(), function.name.clone()),
                )
                .is_some()
            {
                return Err("duplicate native source symbol across output modules".into());
            }
        }
    }
    let mut ir_modules = Vec::new();
    for unit in &report.modules {
        let language = SourceLanguage::from_path(Path::new(&unit.source));
        ir_modules.push(UniversalModule {
            path: unit.source.clone(),
            language,
            semantics: SourceSemantics {
                language,
                numbers: NumberSemantics::JavaScriptF64,
                strings: StringSemantics::Utf16CodeUnits,
                errors: ErrorSemantics::Exceptions,
            },
            dependencies: report
                .module_graph
                .edges
                .iter()
                .filter(|edge| edge.source == unit.source)
                .map(|edge| Dependency {
                    specifier: edge.specifier.clone(),
                    resolved: edge.resolved.clone(),
                    external: edge.external,
                    dynamic: false,
                })
                .collect(),
            exports: unit
                .functions
                .iter()
                .map(|function| function.symbol.clone())
                .collect(),
            functions: unit.functions.clone(),
            globals: vec![],
            effects: EffectSummary::pure(),
        });
    }
    for path in &report.reexport_only_files {
        if module_lookup.contains_key(path.as_str())
            || !report
                .module_graph
                .modules
                .iter()
                .any(|module| module.path == *path)
        {
            return Err("re-export-only unit missing from bounded source graph".into());
        }
        let language = SourceLanguage::from_path(Path::new(path));
        ir_modules.push(UniversalModule {
            path: path.clone(),
            language,
            semantics: SourceSemantics {
                language,
                numbers: NumberSemantics::JavaScriptF64,
                strings: StringSemantics::Utf16CodeUnits,
                errors: ErrorSemantics::Exceptions,
            },
            dependencies: report
                .module_graph
                .edges
                .iter()
                .filter(|edge| edge.source == *path)
                .map(|edge| Dependency {
                    specifier: edge.specifier.clone(),
                    resolved: edge.resolved.clone(),
                    external: edge.external,
                    dynamic: false,
                })
                .collect(),
            exports: report
                .resolved_exports
                .get(path)
                .map(|exports| exports.values().cloned().collect())
                .unwrap_or_default(),
            functions: vec![],
            globals: vec![],
            effects: EffectSummary::pure(),
        });
    }
    let classified = report.modules.iter().map(|unit| unit.functions.len()).sum();
    let ir = UniversalProject {
        schema: UNIVERSAL_IR_SCHEMA.into(),
        root: report.source_root.clone(),
        coverage: UnitCoverage {
            discovered: classified,
            classified,
            unsupported: 0,
        },
        modules: ir_modules,
        assets: vec![],
        entrypoints: vec![],
        blockers: vec![],
        evidence: vec![],
    };
    let check = validate_project(&ir);
    if !check.ready_for_lowering {
        return Err(format!(
            "cross-module IR validation rejected project: {:?}",
            check.diagnostics
        ));
    }

    let mut output = String::from(
        "//! Native Rustify project. Original-vs-Rust replay and review required.\n\
         #![forbid(unsafe_code)]\n\n",
    );
    for unit in &report.modules {
        let mut externals = BTreeMap::<SymbolId, String>::new();
        for edge in report
            .module_graph
            .edges
            .iter()
            .filter(|edge| edge.source == unit.source)
        {
            if matches!(
                edge.kind,
                GraphEdgeKind::NamedReexport | GraphEdgeKind::StarReexport
            ) {
                continue;
            }
            if edge.kind != GraphEdgeKind::Import {
                return Err("star/namespace re-export is not supported".into());
            }
            let Some(target_path) = edge.resolved.as_deref() else {
                return Err("unresolved imported module in native emission".into());
            };
            for namespace in &edge.namespace_imports {
                let exports = report
                    .resolved_exports
                    .get(target_path)
                    .ok_or("namespace target has no verified exported symbols")?;
                if exports.is_empty() {
                    return Err(format!(
                        "namespace {namespace} has no verified function exports"
                    ));
                }
                for symbol in exports.values() {
                    let (native_module, native_name) = native_by_symbol
                        .get(symbol)
                        .ok_or("namespace symbol has no emitted native implementation")?;
                    externals.insert(
                        symbol.clone(),
                        format!("super::{native_module}::{native_name}"),
                    );
                }
            }
            for binding in &edge.named_imports {
                let symbol = report
                    .resolved_exports
                    .get(target_path)
                    .and_then(|exports| exports.get(&binding.imported))
                    .ok_or("import is not backed by an exact typed exported symbol")?;
                let (native_module, native_name) = native_by_symbol
                    .get(symbol)
                    .ok_or("imported symbol has no emitted native implementation")?;
                externals.insert(
                    symbol.clone(),
                    format!("super::{native_module}::{native_name}"),
                );
            }
        }
        let local = StructuredReport {
            schema: STRUCTURED_SCHEMA.into(),
            source: unit.source.clone(),
            functions: unit.functions.clone(),
            blockers: vec![],
            verified_against_original: false,
        };
        let functions = emit_native_items_with_externals(&local, &externals)?;
        output.push_str(&format!(
            "/// Original: {:?} (fingerprint {}).\npub mod {} {{\n",
            unit.source, unit.source_fingerprint, unit.module
        ));
        output.push_str(&functions);
        output.push_str("}\n\n");
    }
    Ok(output)
}

#[cfg(test)]
mod typed_tests {
    use super::*;

    #[test]
    fn multi_file_number_and_utf16_calls_use_standalone_native_modules() {
        let inventory = Analysis {
            schema: rustify_core::ANALYSIS_SCHEMA.into(),
            root: "fixture".into(),
            files: vec![
                rustify_core::SourceFile {
                    path: "a.ts".into(),
                    language: SourceLanguage::TypeScript,
                    bytes: 100,
                },
                rustify_core::SourceFile {
                    path: "b.ts".into(),
                    language: SourceLanguage::TypeScript,
                    bytes: 100,
                },
            ],
            risks: vec![],
            unscanned_sources: 0,
        };
        let report = translate_typed_project(&inventory, |path| -> Result<String, String> {
            if path == "a.ts" {
                Ok("export function double(n: number): number {return n*2;}".into())
            } else {
                Ok("export function greet(s: string): string {const h='Hi ';return h+s;}".into())
            }
        });
        assert!(report.complete(), "{:?}", report.blockers);
        assert_eq!(report.translated_files, 2);
        let output = emit_typed_project_lib(&report, false).expect("native Rust project");
        assert!(output.contains("pub fn double"));
        assert!(output.contains("pub fn greet(s: Vec<u16>) -> Vec<u16>"));
        assert_eq!(output.matches("pub mod unit_").count(), 2);
        assert!(report.module_graph.paths_resolved());
        assert_eq!(report.module_graph.modules.len(), 2);
    }

    #[test]
    fn graph_resolution_never_unlocks_unsupported_cross_module_calls() {
        let inventory = Analysis {
            schema: rustify_core::ANALYSIS_SCHEMA.into(),
            root: "fixture".into(),
            files: vec![
                rustify_core::SourceFile {
                    path: "src/calc.ts".into(),
                    language: SourceLanguage::TypeScript,
                    bytes: 120,
                },
                rustify_core::SourceFile {
                    path: "src/math.ts".into(),
                    language: SourceLanguage::TypeScript,
                    bytes: 120,
                },
            ],
            risks: vec![],
            unscanned_sources: 0,
        };
        let report = translate_typed_project(&inventory, |path| -> Result<String, String> {
            if path == "src/calc.ts" {
                Ok("import { double } from './math.js';\nexport function answer(n: boolean): number {return double(n);}".into())
            } else {
                Ok("export function double(n: number): number {return n*2;}".into())
            }
        });
        assert!(report.module_graph.paths_resolved());
        assert_eq!(
            report.module_graph.edges[0].resolved.as_deref(),
            Some("src/math.ts")
        );
        assert!(!report.complete());
        assert!(emit_typed_project_lib(&report, false).is_err());
    }

    fn typed_inventory(items: &[(&str, &str)]) -> Analysis {
        Analysis {
            schema: rustify_core::ANALYSIS_SCHEMA.into(),
            root: "fixture".into(),
            files: items
                .iter()
                .map(|(path, source)| rustify_core::SourceFile {
                    path: (*path).into(),
                    language: SourceLanguage::TypeScript,
                    bytes: source.len() as u64,
                })
                .collect(),
            risks: vec![],
            unscanned_sources: 0,
        }
    }

    #[test]
    fn mutable_module_cells_preserve_identity_but_cannot_be_native_emitted() {
        let items = [
            ("base.ts", "export let counter: number = 0;"),
            ("barrel.ts", "export {counter as count} from './base';"),
            (
                "entry.ts",
                "import {count as now} from './barrel'; export function read(): number {return now;}",
            ),
        ];
        let report = translate_typed_project_with_entrypoint(
            &typed_inventory(&items),
            |path| -> Result<String, String> {
                Ok(items
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            },
            &[],
            Some("entry.ts"),
        );
        assert!(!report.complete());
        assert_eq!(report.module_cells.cells.len(), 1);
        assert_eq!(report.module_cells.aliases.len(), 2);
        let cell_id = &report.module_cells.cells[0].symbol;
        assert_eq!(
            report.module_cells.exported_cell_symbols["barrel.ts"]["count"],
            *cell_id
        );
        assert!(
            report
                .module_cells
                .aliases
                .iter()
                .all(|link| link.origin_symbol == *cell_id)
        );
        assert!(emit_typed_project_lib(&report, true).is_err());
    }

    #[test]
    fn source_entrypoint_proof_excludes_unused_from_reachable_order_only() {
        let items = [
            (
                "entry.ts",
                "import {double} from './math'; export function run(n: number): number {return double(n);}",
            ),
            (
                "math.ts",
                "export function double(n: number): number {return n*2;}",
            ),
            (
                "unused.ts",
                "export function idle(n: number): number {return n+5;}",
            ),
        ];
        let mut report = translate_typed_project_with_entrypoint(
            &typed_inventory(&items),
            |path| -> Result<String, String> {
                Ok(items.iter().find(|(p, _)| *p == path).unwrap().1.into())
            },
            &[],
            Some("entry.ts"),
        );
        assert!(report.complete(), "{:?}", report.blockers);
        let proof = report.module_semantics.as_ref().unwrap();
        assert_eq!(proof.selected_entrypoint.as_deref(), Some("entry.ts"));
        assert_eq!(
            proof.entrypoint_reachable_order,
            vec!["math.ts", "entry.ts"]
        );
        assert_eq!(proof.candidate_evaluation_order.len(), 3);
        assert_eq!(report.modules.len(), 3);
        assert!(emit_typed_project_lib(&report, false).is_ok());
        report.requested_entrypoint = Some("unused.ts".into());
        assert!(emit_typed_project_lib(&report, true).is_err());
    }

    #[test]
    fn invalid_explicit_entrypoint_is_a_blocker_even_in_partial_mode() {
        let items = [(
            "only.ts",
            "export function run(n: number): number {return n;}",
        )];
        let report = translate_typed_project_with_entrypoint(
            &typed_inventory(&items),
            |path| -> Result<String, String> {
                Ok(items.iter().find(|(p, _)| *p == path).unwrap().1.into())
            },
            &[],
            Some("../missing.ts"),
        );
        assert!(!report.complete());
        assert!(
            report
                .blockers
                .iter()
                .any(|blocker| blocker.reason.contains("entrypoint"))
        );
        assert!(emit_typed_project_lib(&report, true).is_err());
    }

    #[test]
    fn module_semantics_report_preserves_source_dependency_order() {
        let items = [
            (
                "a.ts",
                "import {z} from './z'; import {b} from './b';\nexport function run(n: number): number {return z(n)+b(n);}",
            ),
            ("b.ts", "export function b(n: number): number {return n+1;}"),
            ("z.ts", "export function z(n: number): number {return n*2;}"),
        ];
        let report =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            });
        assert!(report.complete(), "{:?}", report.blockers);
        let evidence = report.module_semantics.as_ref().unwrap();
        assert_eq!(
            evidence.candidate_evaluation_order,
            vec!["z.ts", "b.ts", "a.ts"]
        );
        assert_eq!(evidence.function_bindings.len(), 2);
        assert!(!evidence.mutable_live_bindings_supported);
        assert!(!evidence.runtime_entrypoint_verified);
        assert!(emit_typed_project_lib(&report, false).is_ok());
    }

    #[test]
    fn native_emission_refuses_missing_or_stale_module_binding_proofs() {
        let items = [
            (
                "entry.ts",
                "import {twice} from './math';\nexport function run(n: number): number {return twice(n);}",
            ),
            (
                "math.ts",
                "export function twice(n: number): number {return n*2;}",
            ),
        ];
        let mut report =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            });
        assert!(report.complete(), "{:?}", report.blockers);
        assert!(emit_typed_project_lib(&report, false).is_ok());
        let valid = report.module_semantics.clone();
        report.module_semantics = None;
        assert!(emit_typed_project_lib(&report, true).is_err());
        report.module_semantics = valid;
        report
            .module_semantics
            .as_mut()
            .unwrap()
            .function_bindings
            .clear();
        assert!(emit_typed_project_lib(&report, true).is_err());
    }

    #[test]
    fn typed_import_alias_resolves_to_native_cross_module_call() {
        let items = [
            (
                "src/main.ts",
                "import { twice as twiceLocal } from './math.js';\nexport function run(x: number): number { return twiceLocal(x) + 1; }",
            ),
            (
                "src/math.ts",
                "export function twice(x: number): number { return x * 2; }",
            ),
        ];
        let report =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items.iter().find(|(p, _)| *p == path).unwrap().1.into())
            });
        assert!(report.complete(), "{:?}", report.blockers);
        assert_eq!(report.module_graph.edges.len(), 1);
        assert_eq!(
            report.module_graph.edges[0].named_imports[0].local,
            "twiceLocal"
        );
        assert_eq!(
            report.module_graph.edges[0].resolved.as_deref(),
            Some("src/math.ts")
        );
        let generated = emit_typed_project_lib(&report, false).unwrap();
        assert!(
            generated.contains(&format!("super::{}::twice(x)", module_name("src/math.ts"))),
            "{generated}"
        );
        assert!(!generated.contains("require("));
    }

    #[test]
    fn mismatched_call_contract_and_missing_export_fail_closed() {
        let items = [
            (
                "main.ts",
                "import { twice as dbl, missing } from './math';\nexport function run(x: boolean): number { return dbl(x); }",
            ),
            (
                "math.ts",
                "export function twice(x: number): number { return x * 2; }",
            ),
        ];
        let report =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items.iter().find(|(p, _)| *p == path).unwrap().1.into())
            });
        assert!(!report.complete());
        assert!(
            report
                .blockers
                .iter()
                .any(|b| b.reason.contains("no typed direct exported"))
        );
        assert!(
            report
                .blockers
                .iter()
                .any(|b| b.reason.contains("not uniquely resolved"))
        );
        assert!(emit_typed_project_lib(&report, false).is_err());
    }

    #[test]
    fn exact_alias_contract_resolves_typed_native_import() {
        let items = [
            (
                "src/entry.ts",
                "import { twice as two } from '@calc/math';\nexport function run(n: number): number {return two(n);}",
            ),
            (
                "src/math.ts",
                "export function twice(n: number): number {return n*2;}",
            ),
        ];
        let report = translate_typed_project_with_aliases(
            &typed_inventory(&items),
            |path| -> Result<String, String> {
                Ok(items.iter().find(|(p, _)| *p == path).unwrap().1.into())
            },
            &[AliasRule {
                specifier: "@calc/*".into(),
                target: "src/*".into(),
            }],
        );
        assert!(report.complete(), "{:?}", report.blockers);
        assert_eq!(
            report.module_graph.edges[0].resolved.as_deref(),
            Some("src/math.ts")
        );
        let native = emit_typed_project_lib(&report, false).unwrap();
        assert!(native.contains(&format!("super::{}::twice(n)", module_name("src/math.ts"))));
    }

    #[test]
    fn default_function_import_links_native_implementation() {
        let items = [
            (
                "src/entry.ts",
                "import calculate from './math.js';\nexport function answer(n: number): number {return calculate(n)+1;}",
            ),
            (
                "src/math.ts",
                "export default function twice(n: number): number {return n*2;}",
            ),
        ];
        let report =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            });
        assert!(report.complete(), "{:?}", report.blockers);
        assert_eq!(
            report.resolved_exports["src/math.ts"]["default"],
            SymbolId("src/math.ts::twice::function".into())
        );
        let generated = emit_typed_project_lib(&report, false).unwrap();
        assert!(
            generated.contains(&format!("super::{}::twice(n)", module_name("src/math.ts"))),
            "{generated}"
        );
    }

    #[test]
    fn named_reexport_of_default_function_is_native_not_a_stub() {
        let items = [
            (
                "src/entry.ts",
                "import { mapped } from './public';\nexport function answer(n: number): number {return mapped(n);}",
            ),
            (
                "src/public.ts",
                "export { default as mapped } from './math';",
            ),
            (
                "src/math.ts",
                "export default function twice(n: number): number {return n*2;}",
            ),
        ];
        let report =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            });
        assert!(report.complete(), "{:?}", report.blockers);
        assert_eq!(report.reexport_only_files, vec!["src/public.ts".to_owned()]);
        assert_eq!(
            report.resolved_exports["src/public.ts"]["mapped"],
            SymbolId("src/math.ts::twice::function".into())
        );
        let generated = emit_typed_project_lib(&report, false).unwrap();
        assert!(
            generated.contains(&format!("super::{}::twice(n)", module_name("src/math.ts"))),
            "{generated}"
        );
    }

    #[test]
    fn default_not_forwarded_by_star_and_module_initializers_fail_closed() {
        let star = [
            (
                "entry.ts",
                "import { default as mapped } from './public';\nexport function run(n: number): number {return mapped(n);}",
            ),
            ("public.ts", "export * from './math';"),
            (
                "math.ts",
                "export default function twice(n: number): number {return n*2;}",
            ),
        ];
        let report =
            translate_typed_project(&typed_inventory(&star), |path| -> Result<String, String> {
                Ok(star
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            });
        assert!(!report.complete());
        assert!(!report.resolved_exports["public.ts"].contains_key("default"));
        assert!(emit_typed_project_lib(&report, false).is_err());

        let effects = [
            (
                "entry.ts",
                "import get from './math';\nexport function run(n: number): number {return get(n);}",
            ),
            (
                "math.ts",
                "const setup = sideEffect();\nexport default function calc(n: number): number {return n*2;}",
            ),
        ];
        let report = translate_typed_project(
            &typed_inventory(&effects),
            |path| -> Result<String, String> {
                Ok(effects
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            },
        );
        assert!(!report.complete());
        assert!(
            report
                .blockers
                .iter()
                .any(|issue| issue.reason.contains("top-level evaluation"))
        );
        assert!(emit_typed_project_lib(&report, false).is_err());
    }

    #[test]
    fn native_emitter_rejects_unproven_module_initializers_even_with_partial_flag() {
        let items = [(
            "math.ts",
            "export function double(n: number): number {return n*2;}",
        )];
        let mut report =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            });
        assert!(report.complete(), "{:?}", report.blockers);
        assert!(emit_typed_project_lib(&report, false).is_ok());
        report.module_graph.modules[0].pure_declaration_evaluation = false;
        assert!(emit_typed_project_lib(&report, false).is_err());
        assert!(emit_typed_project_lib(&report, true).is_err());
    }

    #[test]
    fn namespace_static_member_calls_bind_to_actual_exports() {
        let items = [
            (
                "entry.ts",
                "import * as math from './math';\nexport function run(n: number): number {return math.double(n)+math.triple(n);}",
            ),
            (
                "math.ts",
                "export function double(n: number): number {return n*2;}\nexport function triple(n: number): number {return n*3;}",
            ),
        ];
        let report =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            });
        assert!(report.complete(), "{:?}", report.blockers);
        let generated = emit_typed_project_lib(&report, false).unwrap();
        assert!(
            generated.contains(&format!("super::{}::double(n)", module_name("math.ts"))),
            "{generated}"
        );
        assert!(
            generated.contains(&format!("super::{}::triple(n)", module_name("math.ts"))),
            "{generated}"
        );
    }

    #[test]
    fn namespace_barrel_and_default_member_resolve_original_symbol() {
        let items = [
            (
                "entry.ts",
                "import * as ops from './barrel';\nexport function run(n: number): number {return ops.twice(n);}",
            ),
            ("barrel.ts", "export { default as twice } from './math';"),
            (
                "math.ts",
                "export default function calc(n: number): number {return n*2;}",
            ),
        ];
        let report =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            });
        assert!(report.complete(), "{:?}", report.blockers);
        let generated = emit_typed_project_lib(&report, false).unwrap();
        assert!(
            generated.contains(&format!("super::{}::calc(n)", module_name("math.ts"))),
            "{generated}"
        );
    }

    #[test]
    fn dynamic_namespace_member_and_lexical_shadowing_fail_closed() {
        let cases = [
            "import * as ops from './math';\nexport function run(n: number): number {return ops['double'](n);}",
            "import * as ops from './math';\nexport function run(ops: number): number {return ops.double(1);}",
            "import * as ops from './math';\nexport function run(n: number): number {return ops.unknown(n);}",
        ];
        for source in cases {
            let items = [
                ("entry.ts", source),
                (
                    "math.ts",
                    "export function double(n: number): number {return n*2;}",
                ),
            ];
            let report = translate_typed_project(
                &typed_inventory(&items),
                |path| -> Result<String, String> {
                    Ok(items
                        .iter()
                        .find(|(file, _)| *file == path)
                        .unwrap()
                        .1
                        .into())
                },
            );
            assert!(!report.complete(), "should block: {source}");
            assert!(emit_typed_project_lib(&report, false).is_err());
        }
    }

    #[test]
    fn multi_hop_barrels_link_to_original_native_symbol_without_stub() {
        let items = [
            (
                "src/entry.ts",
                "import { mapped as alias } from './public';\nexport function run(n: number): number {return alias(n)+1;}",
            ),
            (
                "src/public.ts",
                "export { double as mapped } from './intermediate';",
            ),
            (
                "src/intermediate.ts",
                "export { twice as double } from './math';",
            ),
            (
                "src/math.ts",
                "export function twice(n: number): number {return n*2;}",
            ),
        ];
        let result =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items.iter().find(|(p, _)| *p == path).unwrap().1.into())
            });
        assert!(result.complete(), "{:?}", result.blockers);
        assert_eq!(result.translated_files, 4);
        assert_eq!(result.reexport_only_files.len(), 2);
        let actual = result.resolved_exports["src/public.ts"]["mapped"].clone();
        assert_eq!(actual, SymbolId("src/math.ts::twice::function".into()));
        let output = emit_typed_project_lib(&result, false).expect("native Rust output");
        assert!(
            output.contains(&format!("super::{}::twice(n)", module_name("src/math.ts"))),
            "{output}"
        );
        assert_eq!(output.matches("pub mod unit_").count(), 2);
    }

    #[test]
    fn missing_reexported_name_remains_an_explicit_blocker() {
        let items = [
            (
                "entry.ts",
                "import { ghost } from './barrel';\nexport function run(n: number): number {return ghost(n);}",
            ),
            ("barrel.ts", "export { missing as ghost } from './math';"),
            (
                "math.ts",
                "export function twice(n: number): number {return n*2;}",
            ),
        ];
        let result =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items.iter().find(|(p, _)| *p == path).unwrap().1.into())
            });
        assert!(!result.complete());
        assert!(
            result
                .blockers
                .iter()
                .any(|b| b.reason.contains("does not resolve"))
        );
        assert!(emit_typed_project_lib(&result, false).is_err());
    }

    #[test]
    fn star_reexport_hops_to_original_function_without_barrel_stub() {
        let items = [
            (
                "src/entry.ts",
                "import { twice as doTwice } from './public';\nexport function run(n: number): number {return doTwice(n)+1;}",
            ),
            ("src/public.ts", "export * from './intermediate';"),
            (
                "src/intermediate.ts",
                "export { double as twice } from './math';",
            ),
            (
                "src/math.ts",
                "export function double(n: number): number {return n*2;}",
            ),
        ];
        let report =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            });
        assert!(report.complete(), "{:?}", report.blockers);
        assert_eq!(report.translated_files, 4);
        assert_eq!(report.reexport_only_files.len(), 2);
        assert_eq!(
            report.resolved_exports["src/public.ts"]["twice"],
            SymbolId("src/math.ts::double::function".into())
        );
        let output = emit_typed_project_lib(&report, false).unwrap();
        assert!(
            output.contains(&format!("super::{}::double(n)", module_name("src/math.ts"))),
            "{output}"
        );
        assert_eq!(output.matches("pub mod unit_").count(), 2);
    }

    #[test]
    fn distinct_star_exports_link_both_named_types() {
        let items = [
            (
                "entry.ts",
                "import { double, greet } from './public';\nexport function run(n: number): number {return double(n);}\nexport function text(n: string): string {return greet(n);}",
            ),
            (
                "public.ts",
                "export * from './math';\nexport * from './text';",
            ),
            (
                "math.ts",
                "export function double(n: number): number {return n*2;}",
            ),
            (
                "text.ts",
                "export function greet(n: string): string {return 'Hi '+n;}",
            ),
        ];
        let report =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            });
        assert!(report.complete(), "{:?}", report.blockers);
        assert_eq!(report.resolved_exports["public.ts"].len(), 2);
        let native = emit_typed_project_lib(&report, false).unwrap();
        assert!(native.contains(&format!("super::{}::double(n)", module_name("math.ts"))));
        assert!(
            native.contains(&format!("super::{}::greet(", module_name("text.ts"))),
            "{native}"
        );
    }

    #[test]
    fn star_export_collision_is_blocked_regardless_of_edge_order() {
        let items = [
            (
                "entry.ts",
                "import { same } from './public';\nexport function run(n: number): number {return same(n);}",
            ),
            ("public.ts", "export * from './b';\nexport * from './a';"),
            (
                "a.ts",
                "export function same(n: number): number {return n+1;}",
            ),
            (
                "b.ts",
                "export function same(n: number): number {return n*2;}",
            ),
        ];
        let report =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            });
        assert!(!report.complete());
        assert!(
            report
                .blockers
                .iter()
                .any(|issue| issue.reason.contains("ambiguous star re-export"))
        );
        assert!(emit_typed_project_lib(&report, false).is_err());
    }

    #[test]
    fn direct_and_star_exports_with_same_name_are_conservatively_blocked() {
        let items = [
            (
                "public.ts",
                "export * from './math';\nexport function same(n: number): number {return n+1;}",
            ),
            (
                "math.ts",
                "export function same(n: number): number {return n*2;}",
            ),
        ];
        let report =
            translate_typed_project(&typed_inventory(&items), |path| -> Result<String, String> {
                Ok(items
                    .iter()
                    .find(|(file, _)| *file == path)
                    .unwrap()
                    .1
                    .into())
            });
        assert!(!report.complete());
        assert!(
            report
                .blockers
                .iter()
                .any(|issue| issue.reason.contains("ambiguous star re-export"))
        );
    }

    #[test]
    fn import_cycle_and_shadowed_imports_are_not_silently_lowered() {
        let cycle = [
            (
                "a.ts",
                "import { right } from './b'; export function left(x: number): number {return right(x);}",
            ),
            (
                "b.ts",
                "import { left } from './a'; export function right(x: number): number {return left(x);}",
            ),
        ];
        let result =
            translate_typed_project(&typed_inventory(&cycle), |path| -> Result<String, String> {
                Ok(cycle.iter().find(|(p, _)| *p == path).unwrap().1.into())
            });
        assert!(result.blockers.iter().any(|b| b.reason.contains("cyclic")));

        let shadow = [
            (
                "a.ts",
                "import { right } from './b'; export function left(right: number): number {return right(3);}",
            ),
            (
                "b.ts",
                "export function right(x: number): number {return x;}",
            ),
        ];
        let result = translate_typed_project(
            &typed_inventory(&shadow),
            |path| -> Result<String, String> {
                Ok(shadow.iter().find(|(p, _)| *p == path).unwrap().1.into())
            },
        );
        assert!(!result.complete());
        assert!(
            result
                .blockers
                .iter()
                .any(|b| b.reason.contains("shadowed"))
        );
    }
}
