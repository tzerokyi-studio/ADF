use crate::{
    CsharpSourceUnit, analyze_reference_aliases, analyze_reference_workspace_sources, named, span,
    text, unsupported,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::{Node, Parser};

pub const CLASS_ESCAPE_SCHEMA: &str = "rustify/csharp-reference-escape@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassEscapeSite {
    pub kind: String,
    pub member: String,
    pub expression: String,
    pub declared_class: Option<String>,
    pub provenance: Option<String>,
    pub evidence_level: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassEscapeClass {
    pub file: String,
    pub qualified_name: String,
    pub span: SourceSpan,
    pub sites: Vec<ClassEscapeSite>,
    pub constraints: Vec<String>,
    pub ownership_policy: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassEscapeReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassEscapeClass>,
    pub blockers: Vec<Unsupported>,
    pub syntax_analyzed: bool,
    pub risk_sites_catalogued: bool,
    pub ownership_resolved: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

#[derive(Clone)]
struct TracedReturn {
    provenance: Option<String>,
    declared_class: String,
}

type ReturnIndex = BTreeMap<(String, String, u32), TracedReturn>;
type FieldIndex = BTreeMap<(String, String, String), String>;

fn spelling(node: Node<'_>, source: &str) -> String {
    text(node, source).trim().chars().take(160).collect()
}

fn has_token(node: Node<'_>, name: &str) -> bool {
    (0..node.child_count()).any(|i| node.child(i).is_some_and(|n| n.kind() == name))
}

fn emit_site(
    target: &mut Vec<ClassEscapeSite>,
    context: (&str, &str, &str),
    node: Node<'_>,
    kind: &str,
    class: Option<String>,
    provenance: Option<String>,
    evidence: &str,
) {
    let (file, source, member) = context;
    target.push(ClassEscapeSite {
        kind: kind.into(),
        member: member.into(),
        expression: spelling(node, source),
        declared_class: class,
        provenance,
        evidence_level: evidence.into(),
        span: span(file, node),
    });
}

fn collect_body(
    context: (&str, &str, &str, &str),
    return_is_reference: bool,
    root: Node<'_>,
    returns: &ReturnIndex,
    fields: &BTreeSet<String>,
    sites: &mut Vec<ClassEscapeSite>,
) {
    let (file, source, owner, member) = context;
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        match node.kind() {
            "lambda_expression" | "anonymous_method_expression" | "local_function_statement" => {
                emit_site(
                    sites,
                    (file, source, member),
                    node,
                    "closure_capture_unresolved",
                    None,
                    None,
                    "syntax_only_unresolved",
                );
                continue;
            }
            "return_statement" if return_is_reference => {
                let trace = returns.get(&(
                    file.into(),
                    owner.into(),
                    u32::try_from(node.start_byte()).unwrap_or(u32::MAX),
                ));
                let kind = if named(node).iter().any(|n| n.kind() == "null_literal") {
                    "return_null_handle"
                } else {
                    "return_reference_escape_candidate"
                };
                emit_site(
                    sites,
                    (file, source, member),
                    node,
                    kind,
                    trace.map(|t| t.declared_class.clone()),
                    trace.and_then(|t| t.provenance.clone()),
                    if trace.is_some() {
                        "straight_line_symbolic_trace"
                    } else {
                        "syntax_only_unresolved"
                    },
                );
            }
            "assignment_expression" => {
                if let Some(left) = node.child_by_field_name("left") {
                    match left.kind() {
                        "member_access_expression" => emit_site(
                            sites,
                            (file, source, member),
                            node,
                            "field_or_property_store_unresolved",
                            None,
                            None,
                            "syntax_only_unresolved",
                        ),
                        "element_access_expression" => emit_site(
                            sites,
                            (file, source, member),
                            node,
                            "indexer_or_array_store_unresolved",
                            None,
                            None,
                            "syntax_only_unresolved",
                        ),
                        "identifier" if fields.contains(text(left, source)) => emit_site(
                            sites,
                            (file, source, member),
                            node,
                            "unqualified_field_or_local_store_unresolved",
                            None,
                            None,
                            "syntax_only_unresolved",
                        ),
                        _ => {}
                    }
                }
            }
            "object_creation_expression" | "implicit_object_creation_expression" => {
                let has_arguments = node
                    .child_by_field_name("arguments")
                    .is_some_and(|arg| !named(arg).is_empty());
                emit_site(
                    sites,
                    (file, source, member),
                    node,
                    if has_arguments {
                        "constructor_argument_escape_unresolved"
                    } else {
                        "constructor_effect_unresolved"
                    },
                    None,
                    None,
                    "syntax_only_unresolved",
                );
            }
            "event_assignment_expression" => emit_site(
                sites,
                (file, source, member),
                node,
                "event_subscription_or_delegate_escape_unresolved",
                None,
                None,
                "syntax_only_unresolved",
            ),
            "throw_statement" => emit_site(
                sites,
                (file, source, member),
                node,
                "exception_reference_or_control_flow_escape_unresolved",
                None,
                None,
                "syntax_only_unresolved",
            ),
            "invocation_expression" => {
                let recognized_identity = node
                    .child_by_field_name("function")
                    .is_some_and(|fun| text(fun, source) == "object.ReferenceEquals");
                if !recognized_identity {
                    emit_site(
                        sites,
                        (file, source, member),
                        node,
                        "call_effect_or_argument_escape_unresolved",
                        None,
                        None,
                        "syntax_only_unresolved",
                    );
                }
            }
            "await_expression" => emit_site(
                sites,
                (file, source, member),
                node,
                "async_lifetime_unresolved",
                None,
                None,
                "syntax_only_unresolved",
            ),
            "yield_statement" => emit_site(
                sites,
                (file, source, member),
                node,
                "iterator_escape_unresolved",
                None,
                None,
                "syntax_only_unresolved",
            ),
            "ref_expression" => emit_site(
                sites,
                (file, source, member),
                node,
                "byref_alias_escape_unresolved",
                None,
                None,
                "syntax_only_unresolved",
            ),
            "argument"
                if text(node, source).trim_start().starts_with("ref ")
                    || text(node, source).trim_start().starts_with("out ")
                    || text(node, source).trim_start().starts_with("in ") =>
            {
                emit_site(
                    sites,
                    (file, source, member),
                    node,
                    "byref_argument_escape_unresolved",
                    None,
                    None,
                    "syntax_only_unresolved",
                )
            }
            "lock_statement" => emit_site(
                sites,
                (file, source, member),
                node,
                "monitor_lifetime_unresolved",
                None,
                None,
                "syntax_only_unresolved",
            ),
            "using_statement" => emit_site(
                sites,
                (file, source, member),
                node,
                "disposal_lifetime_unresolved",
                None,
                None,
                "syntax_only_unresolved",
            ),
            "local_declaration_statement"
                if has_token(node, "using") || has_token(node, "await") =>
            {
                emit_site(
                    sites,
                    (file, source, member),
                    node,
                    "disposal_lifetime_unresolved",
                    None,
                    None,
                    "syntax_only_unresolved",
                )
            }
            "if_statement" | "while_statement" | "for_statement" | "foreach_statement"
            | "try_statement" | "switch_statement" | "do_statement" => emit_site(
                sites,
                (file, source, member),
                node,
                "control_flow_effect_unresolved",
                None,
                None,
                "syntax_only_unresolved",
            ),
            _ => {}
        }
        stack.extend(named(node));
    }
}

fn member_sites(
    file: &str,
    source: &str,
    owner: &str,
    class: Node<'_>,
    returns: &ReturnIndex,
    known_fields: &FieldIndex,
) -> Vec<ClassEscapeSite> {
    let mut sites = Vec::new();
    let Some(body) = class.child_by_field_name("body") else {
        return sites;
    };
    let mut field_names = BTreeSet::new();
    for member in named(body) {
        if member.kind() == "field_declaration" {
            let Some(decl) = named(member)
                .into_iter()
                .find(|n| n.kind() == "variable_declaration")
            else {
                continue;
            };
            let static_field = named(member)
                .iter()
                .any(|n| n.kind() == "modifier" && text(*n, source) == "static");
            for var in named(decl)
                .into_iter()
                .filter(|n| n.kind() == "variable_declarator")
            {
                let name = var
                    .child_by_field_name("name")
                    .map(|n| text(n, source))
                    .unwrap_or("<unknown>");
                field_names.insert(name.to_owned());
                let key = (file.to_owned(), owner.to_owned(), name.to_owned());
                let declared_class = known_fields.get(&key).cloned();
                if static_field || declared_class.is_some() {
                    emit_site(
                        &mut sites,
                        (file, source, "<field>"),
                        var,
                        if static_field {
                            "static_field_root_unresolved"
                        } else {
                            "class_field_lifetime_constraint"
                        },
                        declared_class,
                        None,
                        if known_fields.contains_key(&key) {
                            "declared_type_exact_only"
                        } else {
                            "syntax_only_unresolved"
                        },
                    );
                }
                if has_token(var, "=") {
                    emit_site(
                        &mut sites,
                        (file, source, "<field>"),
                        var,
                        "field_initializer_effect_unresolved",
                        None,
                        None,
                        "syntax_only_unresolved",
                    );
                }
            }
        }
    }
    for member in named(body) {
        match member.kind() {
            "field_declaration" | "comment" => {}
            "method_declaration" | "constructor_declaration" | "destructor_declaration" => {
                let name = member
                    .child_by_field_name("name")
                    .map(|n| text(n, source))
                    .unwrap_or("<constructor_or_finalizer>");
                let declared_returns = member
                    .child_by_field_name("returns")
                    .map(|n| text(n, source))
                    .unwrap_or("void");
                let return_is_reference = !matches!(
                    declared_returns,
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
                        | "float"
                        | "double"
                        | "decimal"
                        | "nint"
                        | "nuint"
                );
                if let Some(body) = member.child_by_field_name("body") {
                    collect_body(
                        (file, source, owner, name),
                        return_is_reference,
                        body,
                        returns,
                        &field_names,
                        &mut sites,
                    );
                } else {
                    emit_site(
                        &mut sites,
                        (file, source, name),
                        member,
                        "member_body_or_dispatch_unresolved",
                        None,
                        None,
                        "syntax_only_unresolved",
                    );
                }
            }
            "property_declaration"
            | "event_declaration"
            | "event_field_declaration"
            | "indexer_declaration"
            | "operator_declaration"
            | "conversion_operator_declaration" => emit_site(
                &mut sites,
                (file, source, "<member>"),
                member,
                "member_dispatch_or_storage_unresolved",
                None,
                None,
                "syntax_only_unresolved",
            ),
            "class_declaration" | "struct_declaration" => emit_site(
                &mut sites,
                (file, source, "<nested>"),
                member,
                "nested_type_scope_unresolved",
                None,
                None,
                "syntax_only_unresolved",
            ),
            _ => emit_site(
                &mut sites,
                (file, source, "<member>"),
                member,
                "unclassified_class_member_unresolved",
                None,
                None,
                "syntax_only_unresolved",
            ),
        }
    }
    sites.sort_by(|a, b| {
        (a.span.start, a.span.end, &a.kind, &a.member).cmp(&(
            b.span.start,
            b.span.end,
            &b.kind,
            &b.member,
        ))
    });
    sites.dedup_by(|a, b| {
        a.span.start == b.span.start
            && a.span.end == b.span.end
            && a.kind == b.kind
            && a.member == b.member
    });
    sites
}

fn constraints(reference_identity: bool, sites: &[ClassEscapeSite]) -> Vec<String> {
    let mut result = BTreeSet::new();
    if reference_identity {
        result.insert("clr_reference_identity_aliasing_and_gc_unresolved");
    }
    for site in sites {
        let label = match site.kind.as_str() {
            "return_reference_escape_candidate" | "return_null_handle" => {
                "caller_return_lifetime_and_escape_unresolved"
            }
            "class_field_lifetime_constraint"
            | "field_or_property_store_unresolved"
            | "unqualified_field_or_local_store_unresolved"
            | "indexer_or_array_store_unresolved"
            | "member_dispatch_or_storage_unresolved" => {
                "field_or_container_lifetime_and_mutability_unresolved"
            }
            "static_field_root_unresolved" | "field_initializer_effect_unresolved" => {
                "static_or_initializer_root_lifetime_unresolved"
            }
            "call_effect_or_argument_escape_unresolved"
            | "constructor_argument_escape_unresolved"
            | "constructor_effect_unresolved" => {
                "call_target_effect_and_argument_escape_unresolved"
            }
            "event_subscription_or_delegate_escape_unresolved" => {
                "delegate_or_event_capture_lifetime_unresolved"
            }
            "closure_capture_unresolved" | "iterator_escape_unresolved" => {
                "capture_or_iterator_lifetime_unresolved"
            }
            "byref_alias_escape_unresolved" | "byref_argument_escape_unresolved" => {
                "byref_aliasing_and_writeback_unresolved"
            }
            "async_lifetime_unresolved" | "monitor_lifetime_unresolved" => {
                "synchronization_and_async_lifetime_unresolved"
            }
            "disposal_lifetime_unresolved" => "disposal_and_drop_order_unresolved",
            "exception_reference_or_control_flow_escape_unresolved" => {
                "exception_escape_and_unwinding_unresolved"
            }
            _ => "control_flow_or_member_semantics_unresolved",
        };
        result.insert(label);
    }
    result.into_iter().map(str::to_owned).collect()
}

fn scan_classes(
    context: (&str, &str, &str),
    root: Node<'_>,
    returns: &ReturnIndex,
    fields: &FieldIndex,
    identity: &BTreeMap<(String, String), bool>,
    out: &mut Vec<ClassEscapeClass>,
) {
    let (file, source, namespace) = context;
    let mut current = namespace.to_owned();
    for node in named(root) {
        match node.kind() {
            "file_scoped_namespace_declaration" => {
                if let Some(name) = node.child_by_field_name("name") {
                    current = text(name, source).into();
                }
            }
            "namespace_declaration" => {
                if let (Some(name), Some(body)) = (
                    node.child_by_field_name("name"),
                    node.child_by_field_name("body"),
                ) {
                    let next = if current.is_empty() {
                        text(name, source).to_owned()
                    } else {
                        format!("{}.{}", current, text(name, source))
                    };
                    scan_classes((file, source, &next), body, returns, fields, identity, out);
                }
            }
            "class_declaration" => {
                if let Some(name) = node.child_by_field_name("name") {
                    let owner = if current.is_empty() {
                        text(name, source).to_owned()
                    } else {
                        format!("{}.{}", current, text(name, source))
                    };
                    let sites = member_sites(file, source, &owner, node, returns, fields);
                    let key = (file.to_owned(), owner.clone());
                    let reference_identity = identity.get(&key).is_some_and(|needs| *needs);
                    out.push(ClassEscapeClass {
                        file: file.into(),
                        qualified_name: owner,
                        span: span(file, node),
                        constraints: constraints(reference_identity, &sites),
                        sites,
                        ownership_policy: if reference_identity {
                            "reference_identity_unresolved".into()
                        } else {
                            "not_an_instance_reference_class".into()
                        },
                    });
                }
            }
            _ => {}
        }
    }
}

#[must_use]
pub fn analyze_reference_escape_constraints(
    root: &str,
    sources: &[CsharpSourceUnit],
) -> ClassEscapeReport {
    let graph = analyze_reference_workspace_sources(root, sources);
    let mut report = ClassEscapeReport {
        schema: CLASS_ESCAPE_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        blockers: graph.blockers.clone(),
        syntax_analyzed: graph.syntax_analyzed,
        risk_sites_catalogued: false,
        ownership_resolved: false,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    if !graph.syntax_analyzed || !graph.blockers.is_empty() {
        return report;
    }
    let mut returns: ReturnIndex = BTreeMap::new();
    let alias = analyze_reference_aliases(root, sources);
    for method in alias.methods {
        for event in method.events {
            if event.kind == "return_escape" {
                returns.insert(
                    (method.file.clone(), method.owner.clone(), event.span.start),
                    TracedReturn {
                        provenance: event.provenance,
                        declared_class: event.declared_class,
                    },
                );
            }
        }
    }
    let mut fields: FieldIndex = BTreeMap::new();
    for edge in &graph.edges {
        if edge.site_kind == "field" && edge.resolution == "declared_class" {
            if let Some(class) = &edge.target_class {
                fields.insert(
                    (
                        edge.source_file.clone(),
                        edge.source_class.clone(),
                        edge.site_name.clone(),
                    ),
                    class.clone(),
                );
            }
        }
    }
    let identity = graph
        .classes
        .iter()
        .map(|class| {
            (
                (class.file.clone(), class.qualified_name.clone()),
                class.reference_identity_required,
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut ordered = sources.iter().collect::<Vec<_>>();
    ordered.sort_by(|a, b| a.path.cmp(&b.path));
    for unit in ordered {
        let mut parser = Parser::new();
        if parser
            .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
            .is_err()
        {
            report.blockers.push(Unsupported {
                span: SourceSpan {
                    file: unit.path.clone(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                construct: "parser".into(),
                reason: "C# escape scanner parser unavailable".into(),
            });
            continue;
        }
        let Some(tree) = parser.parse(&unit.content, None) else {
            report.blockers.push(Unsupported {
                span: SourceSpan {
                    file: unit.path.clone(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                construct: "parser".into(),
                reason: "C# escape scanner parse failed".into(),
            });
            continue;
        };
        let root = tree.root_node();
        if root.has_error() {
            report.blockers.push(unsupported(
                &unit.path,
                root,
                "C# escape scanner source contains parse errors",
            ));
            continue;
        }
        scan_classes(
            (&unit.path, &unit.content, ""),
            root,
            &returns,
            &fields,
            &identity,
            &mut report.classes,
        );
    }
    report
        .classes
        .sort_by(|a, b| (&a.file, &a.qualified_name).cmp(&(&b.file, &b.qualified_name)));
    report.risk_sites_catalogued = report.syntax_analyzed
        && report.blockers.is_empty()
        && !report.classes.is_empty()
        && report.classes.len() == graph.classes.len();
    report
}
