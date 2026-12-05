use crate::{
    ClassOwnershipRequest, ClassReferenceClassOps, ClassReferenceMethodOps, ClassReferenceOp,
    CsharpSourceUnit, catalogue_reference_operations, named, span,
    validate_reference_operations_against_sources,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::BTreeMap;
use tree_sitter::{Node, Parser};

pub const CLASS_REFERENCE_FLOW_SCHEMA: &str = "rustify/csharp-reference-flow-shape@1";
const MAX_STEPS: usize = 512;
const MAX_DEPTH: usize = 8;

#[derive(Debug, Clone, Serialize)]
pub struct ClassFlowNode {
    pub id: usize,
    pub kind: String,
    pub span: SourceSpan,
    pub operation_indices: Vec<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassFlowEdge {
    pub from: usize,
    pub to: usize,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceMethodFlow {
    pub name: String,
    pub span: SourceSpan,
    pub source_trace: String,
    pub nodes: Vec<ClassFlowNode>,
    pub edges: Vec<ClassFlowEdge>,
    pub all_operations_anchored: bool,
    pub bounded_shape_catalogued: bool,
    pub disposition: String,
    pub blockers: Vec<Unsupported>,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceFlowClass {
    pub operations: ClassReferenceClassOps,
    pub methods: Vec<ClassReferenceMethodFlow>,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceFlowReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassReferenceFlowClass>,
    pub blockers: Vec<Unsupported>,
    pub source_integrity_valid: bool,
    pub source_shapes_catalogued: bool,
    pub executable_flow_proven: bool,
    pub ownership_resolved: bool,
    pub native_ready: bool,
    pub native_compiler_checked: bool,
    pub verified_against_original: bool,
}

fn failure(at: &SourceSpan, code: &str, reason: &str) -> Unsupported {
    Unsupported {
        span: at.clone(),
        construct: code.into(),
        reason: reason.into(),
    }
}

fn contains(outer: &SourceSpan, inner: &SourceSpan) -> bool {
    outer.file == inner.file && outer.start <= inner.start && outer.end >= inner.end
}

fn byte_matches(node: Node<'_>, at: &SourceSpan) -> bool {
    usize::try_from(at.start).is_ok_and(|start| start == node.start_byte())
        && usize::try_from(at.end).is_ok_and(|end| end == node.end_byte())
}

fn locate_method<'tree>(root: Node<'tree>, at: &SourceSpan) -> Option<Node<'tree>> {
    if root.kind() == "method_declaration" && byte_matches(root, at) {
        return Some(root);
    }
    for child in named(root) {
        if let Some(found) = locate_method(child, at) {
            return Some(found);
        }
    }
    None
}

type Incoming = Vec<(usize, &'static str)>;

struct ShapeBuilder<'a> {
    file: &'a str,
    nodes: Vec<ClassFlowNode>,
    edges: Vec<ClassFlowEdge>,
    blockers: Vec<Unsupported>,
    exit: usize,
    steps: usize,
}

impl ShapeBuilder<'_> {
    fn node(&mut self, kind: &str, at: SourceSpan) -> usize {
        let id = self.nodes.len();
        self.nodes.push(ClassFlowNode {
            id,
            kind: kind.into(),
            span: at,
            operation_indices: Vec::new(),
        });
        id
    }

    fn edge(&mut self, from: usize, to: usize, kind: &str) {
        self.edges.push(ClassFlowEdge {
            from,
            to,
            kind: kind.into(),
        });
    }

    fn connect(&mut self, incoming: Incoming, to: usize) {
        for (from, kind) in incoming {
            self.edge(from, to, kind);
        }
    }

    fn problem(&mut self, at: Node<'_>, why: &str) {
        self.blockers.push(failure(
            &span(self.file, at),
            "class_flow_unsupported_structure",
            why,
        ));
    }

    fn walk_block(&mut self, block: Node<'_>, mut incoming: Incoming, depth: usize) -> Incoming {
        if depth > MAX_DEPTH || block.kind() != "block" {
            self.problem(
                block,
                "bounded flow requires an explicit block and limited nesting",
            );
            let id = self.node("unresolved", span(self.file, block));
            self.connect(incoming, id);
            return vec![(id, "opaque")];
        }
        for statement in named(block) {
            if statement.kind() == "comment" {
                continue;
            }
            self.steps += 1;
            if self.steps > MAX_STEPS {
                self.problem(statement, "reference CFG shape exceeds statement budget");
                let id = self.node("unresolved", span(self.file, statement));
                self.connect(incoming, id);
                return vec![(id, "opaque")];
            }
            if incoming.is_empty() {
                self.problem(
                    statement,
                    "source after a terminal return needs reachability binding",
                );
                let id = self.node("unresolved", span(self.file, statement));
                incoming = vec![(id, "opaque")];
                continue;
            }
            incoming = self.walk_statement(statement, incoming, depth);
        }
        incoming
    }

    fn walk_statement(
        &mut self,
        statement: Node<'_>,
        incoming: Incoming,
        depth: usize,
    ) -> Incoming {
        match statement.kind() {
            "return_statement" => {
                let id = self.node("return", span(self.file, statement));
                self.connect(incoming, id);
                self.edge(id, self.exit, "return");
                Vec::new()
            }
            "if_statement" => {
                let Some(condition) = statement.child_by_field_name("condition") else {
                    self.problem(statement, "if condition missing");
                    let id = self.node("unresolved", span(self.file, statement));
                    self.connect(incoming, id);
                    return vec![(id, "opaque")];
                };
                let Some(consequence) = statement.child_by_field_name("consequence") else {
                    self.problem(statement, "if consequence missing");
                    let id = self.node("unresolved", span(self.file, statement));
                    self.connect(incoming, id);
                    return vec![(id, "opaque")];
                };
                let alternative = statement.child_by_field_name("alternative");
                if depth >= MAX_DEPTH
                    || consequence.kind() != "block"
                    || alternative.is_some_and(|arm| arm.kind() != "block")
                {
                    self.problem(statement, "only bounded braced if/else shape is catalogued");
                    let id = self.node("unresolved", span(self.file, statement));
                    self.connect(incoming, id);
                    return vec![(id, "opaque")];
                }
                let guard = self.node("guard", span(self.file, condition));
                self.connect(incoming, guard);
                let then_ports = self.walk_block(consequence, vec![(guard, "true")], depth + 1);
                let else_ports = if let Some(alternative) = alternative {
                    self.walk_block(alternative, vec![(guard, "false")], depth + 1)
                } else {
                    vec![(guard, "false")]
                };
                if then_ports.is_empty() && else_ports.is_empty() {
                    return Vec::new();
                }
                let join = self.node("merge", span(self.file, statement));
                for (from, kind) in then_ports.into_iter().chain(else_ports) {
                    self.edge(from, join, if from == guard { kind } else { "merge" });
                }
                vec![(join, "next")]
            }
            "local_declaration_statement" | "expression_statement" | "empty_statement" => {
                let id = self.node("statement", span(self.file, statement));
                self.connect(incoming, id);
                vec![(id, "next")]
            }
            "block" => self.walk_block(statement, incoming, depth + 1),
            _ => {
                self.problem(
                    statement,
                    "loop, switch, try, throwing or unclassified control flow requires CLR binding",
                );
                let id = self.node("unresolved", span(self.file, statement));
                self.connect(incoming, id);
                vec![(id, "opaque")]
            }
        }
    }

    fn attach_operations(
        &mut self,
        method: &ClassReferenceMethodOps,
        body: Option<&SourceSpan>,
    ) -> bool {
        let mut all_anchored = true;
        for (index, operation) in method.operations.iter().enumerate() {
            let op_span = operation.span();
            if !contains(&method.span, op_span) {
                self.blockers.push(failure(
                    op_span,
                    "operation_outside_method",
                    "source operation must lie within its exact method declaration",
                ));
                all_anchored = false;
                continue;
            }
            let kind = match operation {
                ClassReferenceOp::NullFlowState { phase, .. } => phase.as_str(),
                _ => "",
            };
            let special = if kind == "join" {
                self.nodes.iter().position(|n| {
                    n.kind == "merge" && n.span.start == op_span.start && n.span.end == op_span.end
                })
            } else if kind == "guard_true" || kind == "guard_false" {
                self.nodes.iter().position(|n| {
                    n.kind == "guard" && n.span.start == op_span.start && n.span.end == op_span.end
                })
            } else {
                self.nodes
                    .iter()
                    .position(|n| {
                        n.kind == "merge"
                            && n.span.start == op_span.start
                            && n.span.end == op_span.end
                    })
                    .or_else(|| {
                        matches!(operation, ClassReferenceOp::UnresolvedEffect { .. })
                            .then(|| {
                                self.nodes
                                    .iter()
                                    .position(|n| n.kind == "guard" && contains(op_span, &n.span))
                            })
                            .flatten()
                    })
            };
            let chosen = if let Some(id) = special {
                Some(id)
            } else if body.is_none_or(|body| !contains(body, op_span)) {
                Some(0)
            } else {
                self.nodes
                    .iter()
                    .filter(|n| {
                        matches!(
                            n.kind.as_str(),
                            "statement" | "return" | "guard" | "unresolved" | "opaque_body"
                        ) && contains(&n.span, op_span)
                    })
                    .min_by_key(|n| n.span.end.saturating_sub(n.span.start))
                    .map(|n| n.id)
            };
            if let Some(id) = chosen {
                self.nodes[id].operation_indices.push(index);
            } else {
                self.blockers.push(failure(
                    op_span,
                    "unanchored_reference_operation",
                    "operation has no matching source statement/guard/merge/opaque body",
                ));
                all_anchored = false;
            }
        }
        all_anchored
    }
}

fn build_method(
    file: &str,
    method: &ClassReferenceMethodOps,
    tree: Node<'_>,
) -> ClassReferenceMethodFlow {
    let mut builder = ShapeBuilder {
        file,
        nodes: Vec::new(),
        edges: Vec::new(),
        blockers: Vec::new(),
        exit: 1,
        steps: 0,
    };
    builder.node("entry", method.span.clone());
    builder.node("exit", method.span.clone());
    let Some(ast) = locate_method(tree, &method.span) else {
        builder.blockers.push(failure(
            &method.span,
            "method_ast_missing",
            "C5.13 exact method span was not found in the independently parsed AST",
        ));
        return ClassReferenceMethodFlow {
            name: method.name.clone(),
            span: method.span.clone(),
            source_trace: method.source_trace.clone(),
            nodes: builder.nodes,
            edges: builder.edges,
            all_operations_anchored: false,
            bounded_shape_catalogued: false,
            disposition: "opaque_unresolved".into(),
            blockers: builder.blockers,
            native_ready: false,
        };
    };
    let body = ast.child_by_field_name("body");
    let mut disposition = "opaque_unresolved";
    if method.source_trace == "unresolved" || body.is_none_or(|b| b.kind() != "block") {
        if method.source_trace != "unresolved" {
            builder.blockers.push(failure(
                &method.span,
                "traced_body_missing",
                "C5.13 claims a trace but there is no explicit block body",
            ));
        }
        let id = builder.node(
            "opaque_body",
            body.map_or_else(|| method.span.clone(), |b| span(file, b)),
        );
        builder.edge(0, id, "opaque");
        builder.edge(id, builder.exit, "opaque");
    } else if let Some(block) = body {
        disposition = if method.source_trace == "branch_flow" {
            "null_branch_shape"
        } else {
            "straight_line_shape"
        };
        let outgoing = builder.walk_block(block, vec![(0, "start")], 0);
        for (from, _) in outgoing {
            builder.edge(from, builder.exit, "fallthrough");
        }
        let has_guard = builder.nodes.iter().any(|n| n.kind == "guard");
        if (method.source_trace == "branch_flow" && !has_guard)
            || (method.source_trace == "straight_line" && has_guard)
        {
            builder.blockers.push(failure(
                &method.span,
                "trace_shape_disagreement",
                "C5.13 trace category contradicts the bounded branch structure",
            ));
        }
    }
    let body_span = body.map(|b| span(file, b));
    let all_operations_anchored = builder.attach_operations(method, body_span.as_ref());
    let bounded_shape_catalogued = builder.blockers.is_empty()
        && all_operations_anchored
        && disposition != "opaque_unresolved";
    ClassReferenceMethodFlow {
        name: method.name.clone(),
        span: method.span.clone(),
        source_trace: method.source_trace.clone(),
        nodes: builder.nodes,
        edges: builder.edges,
        all_operations_anchored,
        bounded_shape_catalogued,
        disposition: disposition.into(),
        blockers: builder.blockers,
        native_ready: false,
    }
}

#[must_use]
pub fn catalogue_reference_flow_shapes(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
) -> ClassReferenceFlowReport {
    let source_ops = catalogue_reference_operations(root, sources, requests);
    let gate = validate_reference_operations_against_sources(root, sources, requests, &source_ops);
    let mut report = ClassReferenceFlowReport {
        schema: CLASS_REFERENCE_FLOW_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        blockers: gate.blockers,
        source_integrity_valid: gate.source_integrity_valid,
        source_shapes_catalogued: false,
        executable_flow_proven: false,
        ownership_resolved: false,
        native_ready: false,
        native_compiler_checked: false,
        verified_against_original: false,
    };
    if !report.source_integrity_valid {
        return report;
    }
    let mut trees = BTreeMap::new();
    for source in sources {
        let mut parser = Parser::new();
        if parser
            .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
            .is_err()
        {
            report.blockers.push(failure(
                &SourceSpan {
                    file: source.path.clone(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                "flow_parser_unavailable",
                "tree-sitter C# parser not available",
            ));
            return report;
        }
        let Some(tree) = parser.parse(&source.content, None) else {
            report.blockers.push(failure(
                &SourceSpan {
                    file: source.path.clone(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                "flow_parse_failed",
                "C# source could not be parsed for flow shapes",
            ));
            return report;
        };
        if tree.root_node().has_error() {
            report.blockers.push(failure(
                &span(&source.path, tree.root_node()),
                "flow_tree_malformed",
                "C# source has syntax errors",
            ));
            return report;
        }
        if trees.insert(source.path.clone(), tree).is_some() {
            report.blockers.push(failure(
                &SourceSpan {
                    file: source.path.clone(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                "duplicate_flow_source",
                "a source file may be listed only once",
            ));
            return report;
        }
    }
    for class_ops in source_ops.classes {
        let Some(tree) = trees.get(&class_ops.declaration.file) else {
            report.blockers.push(failure(
                &class_ops.declaration.span,
                "missing_flow_source",
                "class has no corresponding parsed source unit",
            ));
            continue;
        };
        let methods = class_ops
            .methods
            .iter()
            .map(|method| build_method(&class_ops.declaration.file, method, tree.root_node()))
            .collect::<Vec<_>>();
        for method in &methods {
            report.blockers.extend(method.blockers.iter().cloned());
        }
        report.classes.push(ClassReferenceFlowClass {
            operations: class_ops,
            methods,
            native_ready: false,
        });
    }
    report.classes.sort_by(|a, b| {
        (
            &a.operations.declaration.file,
            &a.operations.declaration.qualified_name,
        )
            .cmp(&(
                &b.operations.declaration.file,
                &b.operations.declaration.qualified_name,
            ))
    });
    report.blockers.sort_by(|a, b| {
        (
            &a.span.file,
            a.span.start,
            a.span.end,
            &a.construct,
            &a.reason,
        )
            .cmp(&(
                &b.span.file,
                b.span.start,
                b.span.end,
                &b.construct,
                &b.reason,
            ))
    });
    report.source_shapes_catalogued = report.source_integrity_valid
        && report.blockers.is_empty()
        && report.classes.iter().all(|class| {
            !class.native_ready
                && class.methods.len() == class.operations.methods.len()
                && class
                    .methods
                    .iter()
                    .all(|method| method.all_operations_anchored && !method.native_ready)
        });
    report
}
