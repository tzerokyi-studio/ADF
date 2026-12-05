use crate::{named, span, text, unsupported};
use rustify_core::ir::{SourceSpan, SymbolId, Unsupported};
use serde::Serialize;
use std::collections::BTreeSet;
use tree_sitter::{Node, Parser};

pub const CLASS_SCHEMA: &str = "rustify/csharp-reference-inventory@2";
const MAX_SOURCE_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct ReferenceField {
    pub name: String,
    pub declared_type: String,
    pub is_static: bool,
    pub is_readonly: bool,
    pub is_const: bool,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReferenceMember {
    pub kind: String,
    pub name: String,
    pub signature: String,
    pub is_static: bool,
    pub is_virtual: bool,
    pub is_async: bool,
    pub may_mutate_state: bool,
    pub has_unresolved_calls: bool,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReferenceEvidence {
    pub kind: String,
    pub span: SourceSpan,
    pub evidence_level: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReferenceClass {
    pub namespace: String,
    pub name: String,
    pub symbol: SymbolId,
    pub span: SourceSpan,
    pub modifiers: Vec<String>,
    pub inheritance: Option<String>,
    pub has_generics: bool,
    pub is_sealed: bool,
    pub is_partial: bool,
    pub is_static: bool,
    pub fields: Vec<ReferenceField>,
    pub members: Vec<ReferenceMember>,
    pub has_reference_identity: bool,
    pub nullable_reference_handles_required: bool,
    pub potential_mutable_aliases: bool,
    pub thread_or_reflection_hints: Vec<String>,
    pub reference_evidence: Vec<ReferenceEvidence>,
    pub ownership_policy: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReferenceClassReport {
    pub schema: &'static str,
    pub source: String,
    pub classes: Vec<ReferenceClass>,
    pub blockers: Vec<Unsupported>,
    pub syntax_analyzed: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

fn modifiers(node: Node<'_>, source: &str) -> BTreeSet<String> {
    named(node)
        .into_iter()
        .filter(|child| child.kind() == "modifier")
        .map(|n| text(n, source).to_owned())
        .collect()
}

fn static_shape(node: Node<'_>, source: &str) -> Vec<String> {
    let raw = text(node, source);
    let terms = [
        ("Thread", "thread"),
        ("Task", "task"),
        ("lock", "monitor_lock"),
        ("Monitor", "monitor"),
        ("Interlocked", "interlocked"),
        ("Volatile", "volatile"),
        ("GetType", "reflection"),
        ("Activator", "reflection_factory"),
        ("BindingFlags", "reflection_flags"),
        ("Marshal", "interop"),
        ("UnityEngine", "unity_api"),
    ];
    terms
        .into_iter()
        .filter(|(token, _)| raw.contains(token))
        .map(|(_, tag)| tag.to_owned())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn subtree_hints(node: Node<'_>) -> (bool, bool) {
    let mut stack = vec![node];
    let mut writes = false;
    let mut calls = false;
    while let Some(current) = stack.pop() {
        match current.kind() {
            "assignment_expression"
            | "prefix_unary_expression"
            | "postfix_unary_expression"
            | "event_assignment_expression" => writes = true,
            "invocation_expression"
            | "await_expression"
            | "object_creation_expression"
            | "throw_statement" => calls = true,
            _ => {}
        }
        stack.extend(named(current));
    }
    (writes, calls)
}

fn has_operator(node: Node<'_>, operator: &str) -> bool {
    (0..node.child_count()).any(|i| node.child(i).is_some_and(|child| child.kind() == operator))
}

fn reference_evidence(file: &str, source: &str, class: Node<'_>) -> Vec<ReferenceEvidence> {
    let mut sites = Vec::new();
    let mut stack = vec![class];
    while let Some(node) = stack.pop() {
        let kind = match node.kind() {
            "assignment_expression" => Some("assignment_alias_type_unresolved"),
            "variable_declarator" if has_operator(node, "=") => {
                Some("initializer_alias_type_unresolved")
            }
            "return_statement" => Some("return_escape_type_unresolved"),
            "null_literal" => Some("null_handle_type_unresolved"),
            "object_creation_expression" | "implicit_object_creation_expression" => {
                Some("object_creation_identity_unresolved")
            }
            "binary_expression" if has_operator(node, "==") || has_operator(node, "!=") => {
                Some("equality_operator_dispatch_unresolved")
            }
            "invocation_expression" if text(node, source).contains("ReferenceEquals(") => {
                Some("reference_equals_target_unresolved")
            }
            "lock_statement" => Some("monitor_lock_lifetime_unresolved"),
            "await_expression" => Some("async_escape_unresolved"),
            "lambda_expression" | "anonymous_method_expression" => {
                Some("capture_escape_unresolved")
            }
            "ref_expression" => Some("byref_escape_unresolved"),
            "conditional_access_expression" => Some("null_conditional_flow_unresolved"),
            "field_declaration" if modifiers(node, source).contains("static") => {
                Some("static_field_lifetime_unresolved")
            }
            "class_declaration" if node.id() != class.id() => Some("nested_class_scope_unresolved"),
            _ => None,
        };
        if let Some(kind) = kind {
            sites.push(ReferenceEvidence {
                kind: kind.into(),
                span: span(file, node),
                evidence_level: "syntax_only_unresolved".into(),
            });
        }
        if node.kind() != "class_declaration" || node.id() == class.id() {
            stack.extend(named(node));
        }
    }
    sites.sort_by(|a, b| {
        (a.span.start, a.span.end, &a.kind).cmp(&(b.span.start, b.span.end, &b.kind))
    });
    sites.dedup_by(|a, b| {
        a.kind == b.kind && a.span.start == b.span.start && a.span.end == b.span.end
    });
    sites
}

fn member_kind(kind: &str) -> &'static str {
    match kind {
        "method_declaration" => "method",
        "constructor_declaration" => "constructor",
        "property_declaration" => "property",
        "event_declaration" | "event_field_declaration" => "event",
        "destructor_declaration" => "finalizer",
        "indexer_declaration" => "indexer",
        "operator_declaration" | "conversion_operator_declaration" => "operator",
        "class_declaration" => "nested_class",
        "struct_declaration" => "nested_struct",
        "interface_declaration" => "nested_interface",
        _ => "other_declaration",
    }
}

fn class_shape(
    file: &str,
    source: &str,
    namespace: &str,
    class: Node<'_>,
) -> Result<ReferenceClass, Unsupported> {
    let name_node = class
        .child_by_field_name("name")
        .ok_or_else(|| unsupported(file, class, "C# class name missing"))?;
    let name = text(name_node, source);
    if name.is_empty() {
        return Err(unsupported(file, name_node, "C# class name is empty"));
    }
    let mods = modifiers(class, source);
    let body = class
        .child_by_field_name("body")
        .ok_or_else(|| unsupported(file, class, "C# class declaration missing body"))?;
    let owner = if namespace.is_empty() {
        name.to_owned()
    } else {
        format!("{namespace}.{name}")
    };
    let mut fields = Vec::new();
    let mut members = Vec::new();
    for member in named(body) {
        if member.kind() == "comment" {
            continue;
        }
        if member.kind() == "field_declaration" {
            let mods = modifiers(member, source);
            let Some(decl) = named(member)
                .into_iter()
                .find(|n| n.kind() == "variable_declaration")
            else {
                return Err(unsupported(
                    file,
                    member,
                    "C# class field declaration missing type",
                ));
            };
            let dtype = decl
                .child_by_field_name("type")
                .map(|n| text(n, source).to_owned())
                .unwrap_or_else(|| "<unknown>".into());
            for var in named(decl) {
                if var.kind() != "variable_declarator" {
                    continue;
                }
                let var_name = var
                    .child_by_field_name("name")
                    .map(|n| text(n, source))
                    .unwrap_or("");
                if var_name.is_empty() {
                    return Err(unsupported(file, var, "C# class field name missing"));
                }
                fields.push(ReferenceField {
                    name: var_name.into(),
                    declared_type: dtype.clone(),
                    is_static: mods.contains("static"),
                    is_readonly: mods.contains("readonly"),
                    is_const: mods.contains("const"),
                    span: span(file, var),
                });
            }
            continue;
        }
        let name = member
            .child_by_field_name("name")
            .map(|n| text(n, source).to_owned())
            .or_else(|| {
                named(member)
                    .into_iter()
                    .find(|n| n.kind() == "identifier")
                    .map(|n| text(n, source).to_owned())
            })
            .unwrap_or_else(|| format!("<{}>", member.kind()));
        let member_mods = modifiers(member, source);
        let (mutates, calls) = subtree_hints(member);
        members.push(ReferenceMember {
            kind: member_kind(member.kind()).into(),
            name,
            signature: match member.kind() {
                "method_declaration" => member
                    .child_by_field_name("parameters")
                    .map(|n| text(n, source).to_owned())
                    .unwrap_or_default(),
                "constructor_declaration" => member
                    .child_by_field_name("parameters")
                    .map(|n| text(n, source).to_owned())
                    .unwrap_or_default(),
                _ => String::new(),
            },
            is_static: member_mods.contains("static"),
            is_virtual: member_mods.contains("virtual")
                || member_mods.contains("override")
                || member_mods.contains("abstract"),
            is_async: member_mods.contains("async"),
            may_mutate_state: mutates,
            has_unresolved_calls: calls,
            span: span(file, member),
        });
    }
    let is_static = mods.contains("static");
    let has_identity = !is_static;
    let potential_mutable_aliases = has_identity
        && (fields.iter().any(|f| !f.is_readonly && !f.is_const)
            || members.iter().any(|m| m.may_mutate_state || m.is_virtual));
    Ok(ReferenceClass {
        namespace: namespace.into(),
        name: name.into(),
        symbol: SymbolId(format!("{file}::{owner}::class")),
        span: span(file, class),
        modifiers: mods.iter().cloned().collect(),
        inheritance: named(class)
            .into_iter()
            .find(|n| n.kind() == "base_list")
            .map(|n| text(n, source).to_owned()),
        has_generics: named(class)
            .iter()
            .any(|n| n.kind() == "type_parameter_list"),
        is_sealed: mods.contains("sealed"),
        is_partial: mods.contains("partial"),
        is_static,
        fields,
        members,
        has_reference_identity: has_identity,
        nullable_reference_handles_required: has_identity,
        potential_mutable_aliases,
        thread_or_reflection_hints: static_shape(class, source),
        reference_evidence: reference_evidence(file, source, class),
        ownership_policy: if is_static {
            "static_state_unresolved"
        } else {
            "reference_identity_unresolved"
        }
        .into(),
    })
}

fn scan(
    file: &str,
    source: &str,
    root: Node<'_>,
    namespace: &str,
    report: &mut ReferenceClassReport,
) {
    let mut ns = namespace.to_owned();
    for node in named(root) {
        match node.kind() {
            "comment" | "using_directive" => {}
            "file_scoped_namespace_declaration" => match node.child_by_field_name("name") {
                Some(name) => ns = text(name, source).into(),
                None => {
                    report
                        .blockers
                        .push(unsupported(file, node, "invalid file-scoped namespace"))
                }
            },
            "namespace_declaration" => {
                if let (Some(name), Some(body)) = (
                    node.child_by_field_name("name"),
                    node.child_by_field_name("body"),
                ) {
                    let child_ns = if ns.is_empty() {
                        text(name, source).to_owned()
                    } else {
                        format!("{}.{}", ns, text(name, source))
                    };
                    scan(file, source, body, &child_ns, report);
                } else {
                    report
                        .blockers
                        .push(unsupported(file, node, "invalid namespace structure"));
                }
            }
            "class_declaration" => match class_shape(file, source, &ns, node) {
                Ok(shape) => report.classes.push(shape),
                Err(error) => report.blockers.push(error),
            },
            other => report.blockers.push(unsupported(
                file,
                node,
                format!("reference-class-only scan cannot silently omit {other}"),
            )),
        }
    }
}

#[must_use]
pub fn analyze_reference_classes(path: &str, source: &str) -> ReferenceClassReport {
    let mut report = ReferenceClassReport {
        schema: CLASS_SCHEMA,
        source: path.into(),
        classes: Vec::new(),
        blockers: Vec::new(),
        syntax_analyzed: false,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    if !path.ends_with(".cs") || source.len() > MAX_SOURCE_BYTES {
        report.blockers.push(Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "source".into(),
            reason: "expected .cs source <=1 MiB".into(),
        });
        return report;
    }
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .is_err()
    {
        report.blockers.push(Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "parser".into(),
            reason: "C# parser unavailable".into(),
        });
        return report;
    }
    let Some(tree) = parser.parse(source, None) else {
        report.blockers.push(Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "parser".into(),
            reason: "C# parse returned no tree".into(),
        });
        return report;
    };
    let root = tree.root_node();
    if root.has_error() {
        report.blockers.push(unsupported(
            path,
            root,
            "C# class AST contains syntax error",
        ));
        return report;
    }
    report.syntax_analyzed = true;
    scan(path, source, root, "", &mut report);
    let mut declared = BTreeSet::new();
    for class in &report.classes {
        let identity = if class.namespace.is_empty() {
            class.name.clone()
        } else {
            format!("{}.{}", class.namespace, class.name)
        };
        if !declared.insert(identity.clone()) || class.is_partial {
            report.blockers.push(Unsupported {
                span: class.span.clone(),
                construct: "class_declaration".into(),
                reason: format!(
                    "duplicate or partial class {identity} requires assembly-aware resolution"
                ),
            });
        }
    }
    if report.classes.is_empty() && report.blockers.is_empty() {
        report
            .blockers
            .push(unsupported(path, root, "no C# class declarations"));
    }
    report
}
