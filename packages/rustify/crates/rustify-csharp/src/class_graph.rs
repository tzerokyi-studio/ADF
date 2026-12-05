use crate::{CsharpSourceUnit, analyze_reference_classes, named, span, text, unsupported};
use rustify_core::ir::{SourceSpan, SymbolId, Unsupported};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::{Node, Parser};

pub const CLASS_GRAPH_SCHEMA: &str = "rustify/csharp-class-graph@1";
const MAX_FILES: usize = 256;
const MAX_FILE_BYTES: usize = 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 32 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct ClassGraphNode {
    pub file: String,
    pub qualified_name: String,
    pub symbol: SymbolId,
    pub span: SourceSpan,
    pub reference_identity_required: bool,
    pub ownership_policy: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassTypeEdge {
    pub source_class: String,
    pub source_file: String,
    pub site_kind: String,
    pub site_name: String,
    pub declared_type: String,
    pub target_class: Option<String>,
    pub resolution: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassGraphReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassGraphNode>,
    pub edges: Vec<ClassTypeEdge>,
    pub blockers: Vec<Unsupported>,
    pub syntax_analyzed: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

#[derive(Debug)]
struct Candidate {
    source_class: String,
    source_file: String,
    site_kind: String,
    site_name: String,
    declared_type: String,
    span: SourceSpan,
    using_directives: bool,
}

fn at(file: &str, message: &str) -> Unsupported {
    Unsupported {
        span: SourceSpan {
            file: file.into(),
            start: 0,
            end: 0,
            line: 1,
            column: 1,
        },
        construct: "reference_class_graph".into(),
        reason: message.into(),
    }
}

fn valid_source_path(path: &str) -> bool {
    !path.is_empty()
        && path.ends_with(".cs")
        && !path.starts_with('/')
        && !path.starts_with("./")
        && !path.contains(':')
        && !path.contains('\\')
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

fn has_using_directive(node: Node<'_>) -> bool {
    let mut stack = vec![node];
    while let Some(node) = stack.pop() {
        if node.kind() == "using_directive" {
            return true;
        }
        stack.extend(named(node));
    }
    false
}

fn add(
    context: (&str, &str, &str, &str),
    source: &str,
    ty: Node<'_>,
    has_usings: bool,
    out: &mut Vec<Candidate>,
) {
    let (file, owner, kind, name) = context;
    out.push(Candidate {
        source_class: owner.into(),
        source_file: file.into(),
        site_kind: kind.into(),
        site_name: name.into(),
        declared_type: text(ty, source).into(),
        span: span(file, ty),
        using_directives: has_usings,
    });
}

fn parameters(
    context: (&str, &str, &str),
    member: Node<'_>,
    member_name: &str,
    has_usings: bool,
    candidates: &mut Vec<Candidate>,
    blockers: &mut Vec<Unsupported>,
) {
    let (file, source, owner) = context;
    let Some(list) = member.child_by_field_name("parameters") else {
        blockers.push(unsupported(file, member, "member parameter list missing"));
        return;
    };
    for param in named(list) {
        if param.kind() != "parameter" {
            blockers.push(unsupported(
                file,
                param,
                "class graph cannot classify non-parameter declaration",
            ));
            continue;
        }
        let Some(ty) = param.child_by_field_name("type") else {
            blockers.push(unsupported(file, param, "parameter type missing"));
            continue;
        };
        let pname = param
            .child_by_field_name("name")
            .map(|n| text(n, source))
            .unwrap_or("<unknown>");
        if named(param)
            .iter()
            .any(|n| matches!(n.kind(), "modifier" | "attribute_list"))
            || text(param, source).contains('=')
        {
            blockers.push(unsupported(
                file,
                param,
                "parameter modifier/default/attribute needs CLR semantic binding",
            ));
        }
        add(
            (file, owner, "parameter", &format!("{member_name}.{pname}")),
            source,
            ty,
            has_usings,
            candidates,
        );
    }
}

fn class_members(
    file: &str,
    source: &str,
    namespace: &str,
    class: Node<'_>,
    has_usings: bool,
    candidates: &mut Vec<Candidate>,
    blockers: &mut Vec<Unsupported>,
) {
    let Some(name) = class.child_by_field_name("name") else {
        blockers.push(unsupported(file, class, "class graph missing class name"));
        return;
    };
    let name = text(name, source);
    let owner = if namespace.is_empty() {
        name.to_owned()
    } else {
        format!("{namespace}.{name}")
    };
    if let Some(base) = named(class).into_iter().find(|n| n.kind() == "base_list") {
        let raw = text(base, source).trim().trim_start_matches(':').trim();
        if raw.contains('<') || raw.contains('>') {
            candidates.push(Candidate {
                source_class: owner.clone(),
                source_file: file.into(),
                site_kind: "base".into(),
                site_name: "<base-list>".into(),
                declared_type: raw.into(),
                span: span(file, base),
                using_directives: has_usings,
            });
        } else {
            for entry in raw.split(',') {
                candidates.push(Candidate {
                    source_class: owner.clone(),
                    source_file: file.into(),
                    site_kind: "base".into(),
                    site_name: "<base>".into(),
                    declared_type: entry.trim().into(),
                    span: span(file, base),
                    using_directives: has_usings,
                });
            }
        }
    }
    let Some(body) = class.child_by_field_name("body") else {
        blockers.push(unsupported(file, class, "class graph missing class body"));
        return;
    };
    for member in named(body) {
        match member.kind() {
            "comment" => {}
            "field_declaration" => {
                let Some(decl) = named(member)
                    .into_iter()
                    .find(|n| n.kind() == "variable_declaration")
                else {
                    blockers.push(unsupported(
                        file,
                        member,
                        "class graph field declaration missing variable declaration",
                    ));
                    continue;
                };
                let Some(ty) = decl.child_by_field_name("type") else {
                    blockers.push(unsupported(file, decl, "class graph field type missing"));
                    continue;
                };
                for variable in named(decl)
                    .into_iter()
                    .filter(|n| n.kind() == "variable_declarator")
                {
                    let field_name = variable
                        .child_by_field_name("name")
                        .map(|n| text(n, source))
                        .unwrap_or("<unknown>");
                    add(
                        (file, &owner, "field", field_name),
                        source,
                        ty,
                        has_usings,
                        candidates,
                    );
                }
            }
            "method_declaration" | "constructor_declaration" => {
                let name = member
                    .child_by_field_name("name")
                    .map(|n| text(n, source))
                    .unwrap_or("<unknown>");
                if member.kind() == "method_declaration" {
                    match member.child_by_field_name("returns") {
                        Some(ty) => add(
                            (file, &owner, "return", name),
                            source,
                            ty,
                            has_usings,
                            candidates,
                        ),
                        None => blockers.push(unsupported(
                            file,
                            member,
                            "class graph missing method return type",
                        )),
                    }
                }
                parameters(
                    (file, source, &owner),
                    member,
                    name,
                    has_usings,
                    candidates,
                    blockers,
                );
            }
            "property_declaration" => {
                let name = member
                    .child_by_field_name("name")
                    .map(|n| text(n, source))
                    .unwrap_or("<unknown>");
                match member.child_by_field_name("type") {
                    Some(ty) => add(
                        (file, &owner, "property", name),
                        source,
                        ty,
                        has_usings,
                        candidates,
                    ),
                    None => blockers.push(unsupported(
                        file,
                        member,
                        "class graph missing property type",
                    )),
                }
            }
            kind => blockers.push(unsupported(
                file,
                member,
                format!("class graph does not classify {kind}; cannot infer all type relations"),
            )),
        }
    }
}

fn walk(
    file: &str,
    source: &str,
    root: Node<'_>,
    namespace: &str,
    has_usings: bool,
    candidates: &mut Vec<Candidate>,
    blockers: &mut Vec<Unsupported>,
) {
    let mut current = namespace.to_owned();
    for node in named(root) {
        match node.kind() {
            "file_scoped_namespace_declaration" => match node.child_by_field_name("name") {
                Some(n) => current = text(n, source).into(),
                None => blockers.push(unsupported(
                    file,
                    node,
                    "class graph invalid file-scoped namespace",
                )),
            },
            "namespace_declaration" => {
                if let (Some(n), Some(body)) = (
                    node.child_by_field_name("name"),
                    node.child_by_field_name("body"),
                ) {
                    let next = if current.is_empty() {
                        text(n, source).to_owned()
                    } else {
                        format!("{}.{}", current, text(n, source))
                    };
                    walk(file, source, body, &next, has_usings, candidates, blockers);
                } else {
                    blockers.push(unsupported(file, node, "class graph invalid namespace"));
                }
            }
            "class_declaration" => class_members(
                file, source, &current, node, has_usings, candidates, blockers,
            ),
            _ => {}
        }
    }
}

fn primitive(ty: &str) -> bool {
    matches!(
        ty,
        "void"
            | "bool"
            | "byte"
            | "sbyte"
            | "char"
            | "short"
            | "ushort"
            | "int"
            | "uint"
            | "long"
            | "ulong"
            | "nint"
            | "nuint"
            | "float"
            | "double"
            | "decimal"
    )
}

fn simple_type(ty: &str) -> bool {
    let mut chars = ty.chars();
    chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

fn qualified_type(ty: &str) -> bool {
    ty.split('.').all(simple_type) && ty.contains('.')
}

fn resolve(
    candidate: Candidate,
    declared: &BTreeSet<String>,
    duplicates: &BTreeSet<String>,
) -> ClassTypeEdge {
    let ty = candidate.declared_type.trim();
    let (target_class, resolution) = if primitive(ty) {
        (None, "builtin_value")
    } else if ty.is_empty() || (!simple_type(ty) && !qualified_type(ty)) {
        (None, "complex_or_aliased_type_unresolved")
    } else if candidate.using_directives {
        (None, "using_scope_or_alias_unresolved")
    } else if qualified_type(ty) {
        if duplicates.contains(ty) {
            (None, "duplicate_class_identity_unresolved")
        } else if declared.contains(ty) {
            (Some(ty.to_owned()), "declared_class")
        } else {
            (None, "qualified_external_type_unresolved")
        }
    } else {
        let ns = candidate
            .source_class
            .rsplit_once('.')
            .map(|(ns, _)| ns)
            .unwrap_or("");
        let full = if ns.is_empty() {
            ty.to_owned()
        } else {
            format!("{ns}.{ty}")
        };
        if duplicates.contains(&full) {
            (None, "duplicate_class_identity_unresolved")
        } else if declared.contains(&full) {
            (Some(full), "declared_class")
        } else {
            (None, "external_or_unbound_type_unresolved")
        }
    };
    ClassTypeEdge {
        source_class: candidate.source_class,
        source_file: candidate.source_file,
        site_kind: candidate.site_kind,
        site_name: candidate.site_name,
        declared_type: candidate.declared_type,
        target_class,
        resolution: resolution.into(),
        span: candidate.span,
    }
}

#[must_use]
pub fn analyze_reference_workspace_sources(
    root: &str,
    sources: &[CsharpSourceUnit],
) -> ClassGraphReport {
    let mut report = ClassGraphReport {
        schema: CLASS_GRAPH_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        edges: Vec::new(),
        blockers: Vec::new(),
        syntax_analyzed: false,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    if root.trim().is_empty() {
        report
            .blockers
            .push(at(root, "class graph root label is empty"));
        return report;
    }
    if sources.is_empty() || sources.len() > MAX_FILES {
        report
            .blockers
            .push(at(root, "class graph requires 1..=256 explicit files"));
        return report;
    }
    if sources.iter().map(|unit| unit.content.len()).sum::<usize>() > MAX_TOTAL_BYTES {
        report
            .blockers
            .push(at(root, "class graph exceeds 32 MiB budget"));
        return report;
    }

    let mut ordered = sources.iter().collect::<Vec<_>>();
    ordered.sort_by(|a, b| a.path.cmp(&b.path));
    let mut paths = BTreeSet::new();
    let mut identities: BTreeMap<String, String> = BTreeMap::new();
    let mut duplicates = BTreeSet::new();
    let mut candidates = Vec::new();
    let mut parsed = 0usize;

    for unit in ordered {
        let path = &unit.path;
        if !valid_source_path(path) || !paths.insert(path.clone()) {
            report
                .blockers
                .push(at(path, "invalid or duplicate .cs source path"));
            continue;
        }
        if unit.content.len() > MAX_FILE_BYTES {
            report
                .blockers
                .push(at(path, "class graph file exceeds 1 MiB"));
            continue;
        }
        let inventory = analyze_reference_classes(path, &unit.content);
        report.blockers.extend(inventory.blockers);
        if !inventory.syntax_analyzed {
            continue;
        }
        parsed += 1;
        for class in inventory.classes {
            let full = if class.namespace.is_empty() {
                class.name.clone()
            } else {
                format!("{}.{}", class.namespace, class.name)
            };
            if let Some(previous) = identities.insert(full.clone(), path.clone()) {
                duplicates.insert(full.clone());
                report.blockers.push(Unsupported {
                    span: class.span.clone(),
                    construct: "duplicate_class_identity".into(),
                    reason: format!(
                        "{full} is declared in both {previous} and {path}; no partial merge"
                    ),
                });
            }
            if class.has_generics {
                report.blockers.push(Unsupported {
                    span: class.span.clone(),
                    construct: "generic_class_identity".into(),
                    reason: format!(
                        "generic class {full} requires explicit arity and type arguments"
                    ),
                });
            }
            if class.members.iter().any(|m| m.kind.starts_with("nested_")) {
                report.blockers.push(Unsupported {
                    span: class.span.clone(),
                    construct: "nested_class_identity".into(),
                    reason: format!("nested type in {full} needs a separate enclosing-type binder"),
                });
            }
            report.classes.push(ClassGraphNode {
                file: path.clone(),
                qualified_name: full,
                symbol: class.symbol,
                span: class.span,
                reference_identity_required: class.has_reference_identity,
                ownership_policy: class.ownership_policy,
            });
        }

        let mut parser = Parser::new();
        if parser
            .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
            .is_err()
        {
            report
                .blockers
                .push(at(path, "C# parser unavailable during graph pass"));
            continue;
        }
        let Some(tree) = parser.parse(&unit.content, None) else {
            report
                .blockers
                .push(at(path, "C# tree unavailable during graph pass"));
            continue;
        };
        let root = tree.root_node();
        if root.has_error() {
            report
                .blockers
                .push(unsupported(path, root, "C# syntax changed between passes"));
            continue;
        }
        walk(
            path,
            &unit.content,
            root,
            "",
            has_using_directive(root),
            &mut candidates,
            &mut report.blockers,
        );
    }

    report.syntax_analyzed = parsed == sources.len();
    let known = identities
        .into_keys()
        .filter(|name| !duplicates.contains(name))
        .collect::<BTreeSet<_>>();
    report.edges = candidates
        .into_iter()
        .map(|candidate| resolve(candidate, &known, &duplicates))
        .collect();
    report
        .classes
        .sort_by(|a, b| (&a.file, &a.qualified_name).cmp(&(&b.file, &b.qualified_name)));
    report.edges.sort_by(|a, b| {
        (
            &a.source_file,
            a.span.start,
            &a.source_class,
            &a.site_kind,
            &a.site_name,
        )
            .cmp(&(
                &b.source_file,
                b.span.start,
                &b.source_class,
                &b.site_kind,
                &b.site_name,
            ))
    });
    report
}
