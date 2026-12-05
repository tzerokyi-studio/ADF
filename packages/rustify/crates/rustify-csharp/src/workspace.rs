use crate::{
    CsharpReport, StaticSignature, analyze_source_with_symbols, analyze_value_source,
    index_static_symbols, named, span, text, unsupported,
};
use rustify_core::ir::{Project, SourceSpan, SymbolId, Unsupported, validate_project};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::{Node, Parser};

pub const WORKSPACE_SCHEMA: &str = "rustify/csharp-workspace@2";
const MAX_FILES: usize = 256;
const MAX_FILE_BYTES: usize = 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 32 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct CsharpSourceUnit {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CsharpWorkspaceType {
    pub file: String,
    pub namespace: String,
    pub name: String,
    pub qualified_name: String,
    pub kind: String,
    pub partial: bool,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct CsharpWorkspaceEdge {
    pub source_file: String,
    pub target_file: String,
    pub call: String,
    pub linked: bool,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct CsharpWorkspaceFile {
    pub path: String,
    pub native_module: String,
    pub kind: String,
    pub discovered: usize,
    pub lowered: usize,
    pub blocker_count: usize,
    pub compiler_checked: bool,
}

#[derive(Debug, Clone)]
struct NativeUnit {
    module: String,
    rust: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CsharpWorkspaceReport {
    pub schema: &'static str,
    pub root: String,
    pub files: Vec<CsharpWorkspaceFile>,
    pub types: Vec<CsharpWorkspaceType>,
    pub dependencies: Vec<CsharpWorkspaceEdge>,
    pub blockers: Vec<Unsupported>,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
    #[serde(skip)]
    native_units: Vec<NativeUnit>,
}

impl CsharpWorkspaceReport {
    #[must_use]
    pub fn complete(&self) -> bool {
        !self.files.is_empty()
            && self.files.len() == self.native_units.len()
            && self.blockers.is_empty()
            && self.dependencies.iter().all(|edge| edge.linked)
    }

    pub fn emit_rust(&self) -> Result<String, String> {
        if !self.complete() {
            return Err("C# workspace has unsupported, ambiguous or unlinked files; native emission refused".into());
        }
        let mut output = String::from(
            "// rustify-csharp: independent source modules, original behavior UNVERIFIED.\n\
             // No CLR/Unity runtime bridge or generated placeholders.\n\
             #![forbid(unsafe_code)]\n\n",
        );
        for unit in &self.native_units {
            let (_, code) = unit
                .rust
                .split_once("#![forbid(unsafe_code)]\n\n")
                .ok_or("native C# source lacks expected generator boundary")?;
            output.push_str(&format!("pub mod {} {{\n", unit.module));
            for line in code.trim().lines() {
                output.push_str("    ");
                output.push_str(line);
                output.push('\n');
            }
            output.push_str("}\n\n");
        }
        Ok(output)
    }
}

#[derive(Clone)]
struct ReferencedCall {
    file: String,
    namespace: String,
    owner: String,
    call: String,
    span: SourceSpan,
}

fn normalized_path(path: &str) -> Option<String> {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path.contains(':')
        || path.starts_with("./")
        || !path.ends_with(".cs")
    {
        return None;
    }
    if path
        .split('/')
        .any(|part| part == ".." || part == "." || part.is_empty())
    {
        return None;
    }
    Some(path.to_owned())
}

fn module_identifier(path: &str) -> String {
    let mut name = "cs_".to_owned();
    for byte in path.strip_suffix(".cs").unwrap_or(path).bytes() {
        if byte.is_ascii_alphanumeric() {
            name.push(char::from(byte.to_ascii_lowercase()));
        } else {
            name.push('_');
        }
    }
    name
}

fn declaration(
    file: &str,
    source: &str,
    namespace: &str,
    node: Node<'_>,
) -> Option<CsharpWorkspaceType> {
    let kind = match node.kind() {
        "class_declaration" => "class",
        "struct_declaration" => "struct",
        "interface_declaration" => "interface",
        "record_declaration" | "record_struct_declaration" => "record",
        "enum_declaration" => "enum",
        "delegate_declaration" => "delegate",
        _ => return None,
    };
    let name_node = node
        .child_by_field_name("name")
        .or_else(|| named(node).into_iter().find(|n| n.kind() == "identifier"))?;
    let name = text(name_node, source);
    let partial = named(node)
        .iter()
        .any(|n| n.kind() == "modifier" && text(*n, source) == "partial");
    let full = if namespace.is_empty() {
        name.into()
    } else {
        format!("{namespace}.{name}")
    };
    Some(CsharpWorkspaceType {
        file: file.into(),
        namespace: namespace.into(),
        name: name.into(),
        qualified_name: full,
        kind: kind.into(),
        partial,
        span: span(file, node),
    })
}

fn call_references(
    file: &str,
    source: &str,
    namespace: &str,
    node: Node<'_>,
    out: &mut Vec<ReferencedCall>,
) {
    let mut stack = vec![node];
    while let Some(current) = stack.pop() {
        if current.kind() == "invocation_expression" {
            if let Some(fun) = current.child_by_field_name("function") {
                if fun.kind() == "member_access_expression" {
                    if let Some(owner) = fun.child_by_field_name("expression") {
                        let owner_text = text(owner, source);
                        if !owner_text.is_empty() {
                            out.push(ReferencedCall {
                                file: file.into(),
                                namespace: namespace.into(),
                                owner: owner_text.into(),
                                call: text(fun, source).into(),
                                span: span(file, current),
                            });
                        }
                    }
                }
            }
        }
        stack.extend(named(current));
    }
}

fn scan(
    path: &str,
    source: &str,
    node: Node<'_>,
    namespace: &str,
    types: &mut Vec<CsharpWorkspaceType>,
    calls: &mut Vec<ReferencedCall>,
) {
    let mut current_namespace = namespace.to_owned();
    for child in named(node) {
        match child.kind() {
            "file_scoped_namespace_declaration" => {
                if let Some(name) = child.child_by_field_name("name") {
                    current_namespace = text(name, source).into();
                }
            }
            "namespace_declaration" => {
                if let (Some(name), Some(body)) = (
                    child.child_by_field_name("name"),
                    child.child_by_field_name("body"),
                ) {
                    let ns = if current_namespace.is_empty() {
                        text(name, source).into()
                    } else {
                        format!("{}.{}", current_namespace, text(name, source))
                    };
                    scan(path, source, body, &ns, types, calls);
                }
            }
            _ => {
                if let Some(ty) = declaration(path, source, &current_namespace, child) {
                    call_references(path, source, &current_namespace, child, calls);
                    types.push(ty);
                }
            }
        }
    }
}

fn source_types(
    path: &str,
    source: &str,
) -> Result<(Vec<CsharpWorkspaceType>, Vec<ReferencedCall>), Unsupported> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|_| Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "parser".into(),
            reason: "C# grammar unavailable".into(),
        })?;
    let tree = parser.parse(source, None).ok_or_else(|| Unsupported {
        span: SourceSpan {
            file: path.into(),
            start: 0,
            end: 0,
            line: 1,
            column: 1,
        },
        construct: "parser".into(),
        reason: "C# parsing failed".into(),
    })?;
    let root = tree.root_node();
    if root.has_error() {
        return Err(unsupported(path, root, "C# syntax contains parse errors"));
    }
    let mut types = Vec::new();
    let mut calls = Vec::new();
    scan(path, source, root, "", &mut types, &mut calls);
    Ok((types, calls))
}

#[must_use]
pub fn analyze_workspace_sources(
    root: &str,
    sources: &[CsharpSourceUnit],
) -> CsharpWorkspaceReport {
    let mut report = CsharpWorkspaceReport {
        schema: WORKSPACE_SCHEMA,
        root: root.into(),
        files: Vec::new(),
        types: Vec::new(),
        dependencies: Vec::new(),
        blockers: Vec::new(),
        verified_against_original: false,
        native_compiler_checked: false,
        native_units: Vec::new(),
    };
    let at = |file: &str, reason: &str| Unsupported {
        span: SourceSpan {
            file: file.into(),
            start: 0,
            end: 0,
            line: 1,
            column: 1,
        },
        construct: "workspace".into(),
        reason: reason.into(),
    };
    if root.trim().is_empty() {
        report.blockers.push(at(root, "workspace label is empty"));
        return report;
    }
    if sources.is_empty() || sources.len() > MAX_FILES {
        report
            .blockers
            .push(at(root, "workspace must contain 1..=256 explicit files"));
        return report;
    }
    if sources.iter().map(|s| s.content.len()).sum::<usize>() > MAX_TOTAL_BYTES {
        report
            .blockers
            .push(at(root, "workspace exceeds 32 MiB source budget"));
        return report;
    }

    let mut ordered = sources.iter().collect::<Vec<_>>();
    ordered.sort_by(|a, b| a.path.cmp(&b.path));
    let mut seen_paths = BTreeSet::new();
    let mut seen_modules = BTreeSet::new();
    let mut path_module = BTreeMap::<String, String>::new();
    let mut references = Vec::new();
    let mut all_signatures = BTreeMap::<String, StaticSignature>::new();
    for source in &ordered {
        let Some(path) = normalized_path(&source.path) else {
            report.blockers.push(at(
                &source.path,
                "source path must be normalized relative .cs without traversal",
            ));
            continue;
        };
        if !seen_paths.insert(path.clone()) {
            report.blockers.push(at(&path, "duplicate C# source path"));
            continue;
        }
        if source.content.len() > MAX_FILE_BYTES {
            report
                .blockers
                .push(at(&path, "C# source exceeds 1 MiB limit"));
            continue;
        }
        let module = module_identifier(&path);
        if !seen_modules.insert(module.clone()) {
            report.blockers.push(at(
                &path,
                "source paths collapse into duplicate Rust module names",
            ));
            continue;
        }
        path_module.insert(path.clone(), module);
        match source_types(&path, &source.content) {
            Ok((types, calls)) => {
                report.types.extend(types);
                references.extend(calls);
            }
            Err(e) => report.blockers.push(e),
        }
        match index_static_symbols(&path, &source.content) {
            Ok(entries) => {
                for (key, sig) in entries {
                    if all_signatures.insert(key.clone(), sig).is_some() {
                        report.blockers.push(at(
                            &path,
                            &format!("overloaded or ambiguous C# static method {key}"),
                        ));
                    }
                }
            }
            Err(e) => report.blockers.push(e),
        }
    }

    let mut types_by_name = BTreeMap::<String, Vec<CsharpWorkspaceType>>::new();
    for ty in &report.types {
        types_by_name
            .entry(ty.qualified_name.clone())
            .or_default()
            .push(ty.clone());
    }
    for (name, types) in &types_by_name {
        if types.len() > 1 || types.iter().any(|ty| ty.partial) {
            report.blockers.push(at(
                &types[0].file,
                &format!("duplicate or partial C# type {name} requires assembly merge"),
            ));
        }
    }

    let mut all_static = Vec::<(String, String, CsharpReport)>::new();
    for source in &ordered {
        let Some(module) = path_module.get(&source.path) else {
            continue;
        };
        let path = &source.path;
        let static_report = analyze_source_with_symbols(path, &source.content, &all_signatures);
        let values = analyze_value_source(path, &source.content);
        let is_static = static_report.discovered > 0
            && static_report.discovered == static_report.lowered
            && static_report.blockers.is_empty();
        let (kind, discovered, lowered, blockers, emitted) = if is_static {
            let discovered = static_report.discovered;
            let lowered = static_report.lowered;
            all_static.push((path.clone(), module.clone(), static_report));
            ("static_methods", discovered, lowered, Vec::new(), None)
        } else if values.complete() {
            let generated = values.emit_rust();
            (
                "readonly_values",
                values.structs.len(),
                values.structs.len(),
                Vec::new(),
                Some(generated),
            )
        } else {
            let value_first = report
                .types
                .iter()
                .any(|ty| ty.file == *path && ty.kind == "struct")
                && !report
                    .types
                    .iter()
                    .any(|ty| ty.file == *path && ty.kind == "class");
            if value_first {
                (
                    "unsupported",
                    values.structs.len(),
                    0,
                    values.blockers,
                    Some(Err("readonly C# type has unsupported declarations".into())),
                )
            } else {
                (
                    "unsupported",
                    static_report.discovered,
                    static_report.lowered,
                    static_report.blockers,
                    Some(Err("C# static method source could not be lowered".into())),
                )
            }
        };
        let count = blockers.len();
        report.blockers.extend(blockers);
        report.files.push(CsharpWorkspaceFile {
            path: path.clone(),
            native_module: module.clone(),
            kind: kind.into(),
            discovered,
            lowered,
            blocker_count: count,
            compiler_checked: false,
        });
        if let Some(result) = emitted {
            match result {
                Ok(native) => report.native_units.push(NativeUnit {
                    module: module.clone(),
                    rust: native,
                }),
                Err(why) => report.blockers.push(at(path, &why)),
            }
        }
    }

    let static_paths = all_static
        .iter()
        .map(|(path, _, _)| path.as_str())
        .collect::<BTreeSet<_>>();
    let mut edge_keys = BTreeSet::new();
    for reference in references {
        let fq_owner = if reference.owner.contains('.') || reference.namespace.is_empty() {
            reference.owner.clone()
        } else {
            format!("{}.{}", reference.namespace, reference.owner)
        };
        let Some(types) = types_by_name.get(&fq_owner) else {
            continue;
        };
        if types.len() != 1 {
            report.blockers.push(at(
                &reference.file,
                "ambiguous C# static type owner in workspace graph",
            ));
            continue;
        }
        let destination = &types[0].file;
        if destination == &reference.file {
            continue;
        }
        let method = reference.call.rsplit('.').next().unwrap_or("");
        let full_method = format!("{fq_owner}.{method}");
        let linked = all_signatures
            .get(&full_method)
            .is_some_and(|sig| sig.symbol.0.starts_with(&format!("{destination}::")))
            && static_paths.contains(destination.as_str());
        if edge_keys.insert((
            reference.file.clone(),
            destination.clone(),
            reference.call.clone(),
        )) {
            report.dependencies.push(CsharpWorkspaceEdge {
                source_file: reference.file.clone(),
                target_file: destination.clone(),
                call: reference.call.clone(),
                linked,
                span: reference.span.clone(),
            });
        }
        if !linked {
            report.blockers.push(at(
                &reference.file,
                &format!(
                    "unresolved cross-file static target {} ({full_method})",
                    reference.call
                ),
            ));
        }
    }

    let mut graph = BTreeMap::<String, BTreeSet<String>>::new();
    for edge in &report.dependencies {
        if edge.linked {
            graph
                .entry(edge.source_file.clone())
                .or_default()
                .insert(edge.target_file.clone());
        }
    }
    fn has_path_back(
        origin: &str,
        current: &str,
        edges: &BTreeMap<String, BTreeSet<String>>,
        visited: &mut BTreeSet<String>,
    ) -> bool {
        if !visited.insert(current.to_owned()) {
            return false;
        }
        let Some(next) = edges.get(current) else {
            return false;
        };
        next.iter()
            .any(|to| to.as_str() == origin || has_path_back(origin, to, edges, visited))
    }
    for node in graph.keys() {
        if has_path_back(node, node, &graph, &mut BTreeSet::new()) {
            report.blockers.push(at(
                node,
                "cyclic C# static file calls need explicit recursion policy",
            ));
        }
    }

    if !all_static.is_empty()
        && report.blockers.is_empty()
        && all_static.iter().all(|(_, _, unit)| unit.complete())
    {
        for (path, module, unit) in &all_static {
            match unit.emit_rust() {
                Ok(rust) => report.native_units.push(NativeUnit {
                    module: module.clone(),
                    rust,
                }),
                Err(reason) => report.blockers.push(at(path, &reason)),
            }
        }
    }
    if !all_static.is_empty()
        && report.blockers.is_empty()
        && all_static.iter().any(|(_, _, unit)| !unit.complete())
    {
        let mut project: Project = all_static[0].2.ir.clone();
        project.root = root.into();
        project.modules.clear();
        project.evidence.clear();
        project.coverage.discovered = 0;
        project.coverage.classified = 0;
        project.coverage.unsupported = 0;
        project.blockers.clear();
        for (_, _, lowered) in &all_static {
            project.modules.extend(lowered.ir.modules.clone());
            project.evidence.extend(lowered.ir.evidence.clone());
            project.coverage.discovered += lowered.ir.coverage.discovered;
            project.coverage.classified += lowered.ir.coverage.classified;
            project.coverage.unsupported += lowered.ir.coverage.unsupported;
            project.blockers.extend(lowered.ir.blockers.clone());
        }
        let validation = validate_project(&project);
        if !validation.ready_for_lowering {
            report.blockers.push(at(
                root,
                &format!(
                    "combined C# universal IR symbols unresolved: {:?}",
                    validation.diagnostics
                ),
            ));
        } else {
            for (path, module, unit) in &all_static {
                let mut external_names = BTreeMap::<SymbolId, String>::new();
                let mut mapping_error = None;
                for sig in all_signatures.values() {
                    let target_path = sig.symbol.0.split("::").next().unwrap_or("");
                    if target_path == path {
                        continue;
                    }
                    let Some(target_module) = path_module.get(target_path) else {
                        mapping_error = Some("external native module missing");
                        break;
                    };
                    let Ok(native_name) = crate::emit::rust_name(&sig.name) else {
                        mapping_error = Some("external function name cannot be emitted");
                        break;
                    };
                    external_names.insert(
                        sig.symbol.clone(),
                        format!("super::{target_module}::{native_name}"),
                    );
                }
                if let Some(reason) = mapping_error {
                    report.blockers.push(at(path, reason));
                    continue;
                }
                match crate::emit::emit_linked(&unit.ir, &external_names) {
                    Ok(rust) => report.native_units.push(NativeUnit {
                        module: module.clone(),
                        rust,
                    }),
                    Err(why) => report.blockers.push(at(path, &why)),
                }
            }
        }
    }
    report.native_units.sort_by(|a, b| a.module.cmp(&b.module));
    report.dependencies.sort_by(|a, b| {
        (&a.source_file, &a.target_file, &a.call).cmp(&(&b.source_file, &b.target_file, &b.call))
    });
    report
}
