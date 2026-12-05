use crate::{
    ClassFlowEdge, ClassOwnershipRequest, ClassReferenceFlowClass, ClassReferenceMethodFlow,
    ClassReferenceMethodOps, ClassReferenceOp, CsharpSourceUnit, catalogue_reference_flow_shapes,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const CLASS_REFERENCE_STATE_SCHEMA: &str = "rustify/csharp-reference-state-flow@1";
const MAX_VISITS: usize = 8192;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ClassReferenceSlotState {
    pub slot: String,
    pub declared_class: Option<String>,
    pub nullability: String,
    pub provenance: Option<String>,
}

type State = BTreeMap<String, ClassReferenceSlotState>;

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceStateNode {
    pub node_id: usize,
    pub kind: String,
    pub entry: Option<Vec<ClassReferenceSlotState>>,
    pub exit: Option<Vec<ClassReferenceSlotState>>,
    pub source_path_reached: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceStateEdge {
    pub from: usize,
    pub to: usize,
    pub kind: String,
    pub source_path_reached: bool,
    pub outgoing: Option<Vec<ClassReferenceSlotState>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceJoinCheck {
    pub node_id: usize,
    pub slot: String,
    pub observed_nullability: String,
    pub inferred_nullability: String,
    pub disposition: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceStateMethod {
    pub name: String,
    pub span: SourceSpan,
    pub nodes: Vec<ClassReferenceStateNode>,
    pub edges: Vec<ClassReferenceStateEdge>,
    pub joins: Vec<ClassReferenceJoinCheck>,
    pub source_trace: String,
    pub symbolic_state_catalogued: bool,
    pub blockers: Vec<Unsupported>,
    pub native_ready: bool,
}

#[derive(Debug, Serialize)]
pub struct ClassReferenceStateClass {
    pub flow: ClassReferenceFlowClass,
    pub methods: Vec<ClassReferenceStateMethod>,
    pub native_ready: bool,
}

#[derive(Debug, Serialize)]
pub struct ClassReferenceStateReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassReferenceStateClass>,
    pub blockers: Vec<Unsupported>,
    pub source_integrity_valid: bool,
    pub source_shapes_catalogued: bool,
    pub source_states_catalogued: bool,
    pub all_methods_symbolically_traced: bool,
    pub executable_flow_proven: bool,
    pub ownership_resolved: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

fn failed(span: &SourceSpan, code: &str, reason: &str) -> Unsupported {
    Unsupported {
        span: span.clone(),
        construct: code.into(),
        reason: reason.into(),
    }
}

fn view(state: &State) -> Vec<ClassReferenceSlotState> {
    state.values().cloned().collect()
}

fn fact(
    slot: &str,
    class: Option<String>,
    nullability: &str,
    origin: Option<String>,
) -> ClassReferenceSlotState {
    ClassReferenceSlotState {
        slot: slot.into(),
        declared_class: class,
        nullability: nullability.into(),
        provenance: origin,
    }
}

fn known_nullability(value: &str) -> bool {
    matches!(
        value,
        "null" | "nonnull_at_new" | "nonnull_by_guard" | "maybe_null" | "unknown"
    )
}

fn is_nonnull(value: &str) -> bool {
    matches!(value, "nonnull_at_new" | "nonnull_by_guard")
}

fn join_nullability(left: &str, right: &str) -> &'static str {
    if left == "unknown" || right == "unknown" {
        "unknown"
    } else if left == "null" && right == "null" {
        "null"
    } else if is_nonnull(left) && is_nonnull(right) {
        if left == "nonnull_at_new" && right == "nonnull_at_new" {
            "nonnull_at_new"
        } else {
            "nonnull_by_guard"
        }
    } else {
        "maybe_null"
    }
}

fn merge_states(left: &State, right: &State) -> State {
    let mut merged = BTreeMap::new();
    for key in left.keys().chain(right.keys()) {
        if merged.contains_key(key) {
            continue;
        }
        let result = match (left.get(key), right.get(key)) {
            (Some(a), Some(b)) => fact(
                key,
                if a.declared_class == b.declared_class {
                    a.declared_class.clone()
                } else {
                    None
                },
                join_nullability(&a.nullability, &b.nullability),
                if a.provenance == b.provenance {
                    a.provenance.clone()
                } else {
                    None
                },
            ),
            (Some(a), None) | (None, Some(a)) => {
                fact(key, a.declared_class.clone(), "unknown", None)
            }
            (None, None) => continue,
        };
        merged.insert(key.clone(), result);
    }
    merged
}

fn valid_state(value: &str, span: &SourceSpan, blockers: &mut Vec<Unsupported>) -> String {
    if known_nullability(value) {
        value.into()
    } else {
        blockers.push(failed(
            span,
            "unknown_reference_nullability",
            "C5.5/C5.7 source event contains an unclassified reference state",
        ));
        "unknown".into()
    }
}

fn seed_parameters(method: &ClassReferenceMethodOps, declaration: &crate::ClassIrMethod) -> State {
    let mut state = State::new();
    for parameter in &declaration.parameters {
        if parameter.declared_type.binding == "declared_class" && parameter.modifiers.is_empty() {
            if let Some(class) = &parameter.declared_type.target_class {
                state.insert(
                    parameter.name.clone(),
                    fact(&parameter.name, Some(class.clone()), "maybe_null", None),
                );
            }
        }
    }
    for op in &method.operations {
        if let ClassReferenceOp::ParameterHandle {
            slot,
            declared_class,
            nullability,
            provenance,
            ..
        } = op
        {
            state.insert(
                slot.clone(),
                fact(
                    slot,
                    Some(declared_class.clone()),
                    nullability,
                    provenance.clone(),
                ),
            );
        }
    }
    state
}

fn transfer(state: &mut State, operation: &ClassReferenceOp, blockers: &mut Vec<Unsupported>) {
    match operation {
        ClassReferenceOp::ParameterHandle { .. } => {}
        ClassReferenceOp::CopyHandle {
            slot,
            from_slot,
            declared_class,
            nullability,
            provenance,
            span,
        } => {
            let prior = state.get(from_slot);
            if prior.is_none_or(|value| value.declared_class.as_deref() != Some(declared_class)) {
                blockers.push(failed(
                    span,
                    "copy_source_not_bound",
                    "copy requires a matching exact-class source handle at this path",
                ));
                state.insert(
                    slot.clone(),
                    fact(slot, Some(declared_class.clone()), "unknown", None),
                );
            } else {
                let prior = prior.expect("already checked");
                if prior.nullability != *nullability && prior.nullability != "maybe_null" {
                    blockers.push(failed(
                        span,
                        "copy_state_disagreement",
                        "C5.5 copied handle state conflicts with the incoming source path",
                    ));
                }
                let copied = fact(
                    slot,
                    Some(declared_class.clone()),
                    join_nullability(&prior.nullability, nullability),
                    if prior.provenance == *provenance {
                        provenance.clone()
                    } else {
                        None
                    },
                );
                state.insert(slot.clone(), copied);
            }
        }
        ClassReferenceOp::NewHandleCandidate {
            slot,
            declared_class,
            symbolic_site,
            ..
        } => {
            state.insert(
                slot.clone(),
                fact(
                    slot,
                    Some(declared_class.clone()),
                    "nonnull_at_new",
                    symbolic_site.clone(),
                ),
            );
        }
        ClassReferenceOp::NullHandle {
            slot,
            declared_class,
            ..
        } => {
            state.insert(
                slot.clone(),
                fact(slot, Some(declared_class.clone()), "null", None),
            );
        }
        ClassReferenceOp::NullFlowState {
            phase,
            slot,
            nullability,
            provenance,
            span,
            ..
        } if matches!(phase.as_str(), "local" | "assignment") => {
            let value = valid_state(nullability, span, blockers);
            let class = state.get(slot).and_then(|s| s.declared_class.clone());
            state.insert(slot.clone(), fact(slot, class, &value, provenance.clone()));
        }
        ClassReferenceOp::NullFlowState { .. }
        | ClassReferenceOp::IdentityPredicate { .. }
        | ClassReferenceOp::ReturnHandle { .. }
        | ClassReferenceOp::PotentialEscape { .. }
        | ClassReferenceOp::UnresolvedEffect { .. } => {}
    }
}

fn edge_transfer(
    edge: &ClassFlowEdge,
    node: &crate::ClassFlowNode,
    method: &ClassReferenceMethodOps,
    state: &State,
    blockers: &mut Vec<Unsupported>,
) -> Option<State> {
    if node.kind != "guard" || !matches!(edge.kind.as_str(), "true" | "false") {
        return Some(state.clone());
    }
    let expected_phase = if edge.kind == "true" {
        "guard_true"
    } else {
        "guard_false"
    };
    let mut out = state.clone();
    let mut seen = 0;
    let mut alternate = 0;
    for &index in &node.operation_indices {
        let Some(op) = method.operations.get(index) else {
            blockers.push(failed(
                &node.span,
                "invalid_guard_operation_index",
                "C5.15 graph guard points outside its C5.13 operation vector",
            ));
            return None;
        };
        if let ClassReferenceOp::NullFlowState {
            phase,
            slot,
            nullability,
            provenance,
            span,
            ..
        } = op
        {
            if phase == expected_phase {
                seen += 1;
                let value = valid_state(nullability, span, blockers);
                let class = out.get(slot).and_then(|s| s.declared_class.clone());
                out.insert(slot.clone(), fact(slot, class, &value, provenance.clone()));
            } else if phase == "guard_true" || phase == "guard_false" {
                alternate += 1;
            }
        }
    }
    if seen == 0 {
        if alternate > 0 {
            return None;
        }
        blockers.push(failed(
            &node.span,
            "guard_branch_evidence_missing",
            "C5.7 provided no matching true/false refinement for this guard",
        ));
        return None;
    }
    Some(out)
}

fn contradictory(observed: &str, inferred: &str) -> bool {
    (observed == "null" && is_nonnull(inferred)) || (inferred == "null" && is_nonnull(observed))
}

fn infer_method(
    shape: &ClassReferenceMethodFlow,
    method: &ClassReferenceMethodOps,
    declaration: &crate::ClassIrMethod,
) -> ClassReferenceStateMethod {
    let mut result = ClassReferenceStateMethod {
        name: shape.name.clone(),
        span: shape.span.clone(),
        nodes: Vec::new(),
        edges: Vec::new(),
        joins: Vec::new(),
        source_trace: shape.source_trace.clone(),
        symbolic_state_catalogued: false,
        blockers: shape.blockers.clone(),
        native_ready: false,
    };
    let count = shape.nodes.len();
    if count < 2
        || !shape.all_operations_anchored
        || method.span.start != shape.span.start
        || method.span.end != shape.span.end
        || declaration.span.start != shape.span.start
        || declaration.span.end != shape.span.end
        || declaration.name != method.name
        || shape.name != method.name
        || shape.source_trace != method.source_trace
        || shape.nodes.iter().enumerate().any(|(i, n)| n.id != i)
        || shape.edges.iter().any(|e| e.from >= count || e.to >= count)
    {
        result.blockers.push(failed(
            &shape.span,
            "invalid_source_flow_graph",
            "C5.15 node identities, method identity or operation anchors are invalid",
        ));
        return result;
    }
    let known = shape.bounded_shape_catalogued
        && method.source_trace != "unresolved"
        && shape.disposition != "opaque_unresolved";
    if !known {
        result.nodes = shape
            .nodes
            .iter()
            .map(|n| ClassReferenceStateNode {
                node_id: n.id,
                kind: n.kind.clone(),
                entry: None,
                exit: None,
                source_path_reached: false,
            })
            .collect();
        result.edges = shape
            .edges
            .iter()
            .map(|e| ClassReferenceStateEdge {
                from: e.from,
                to: e.to,
                kind: e.kind.clone(),
                source_path_reached: false,
                outgoing: None,
            })
            .collect();
        return result;
    }
    let mut ins = vec![None::<State>; count];
    let mut outs = vec![None::<State>; count];
    let mut traversed = vec![None::<State>; shape.edges.len()];
    ins[0] = Some(seed_parameters(method, declaration));
    let mut queue = VecDeque::from([0_usize]);
    let mut queued = BTreeSet::from([0_usize]);
    let mut visits = 0;
    while let Some(node_id) = queue.pop_front() {
        queued.remove(&node_id);
        visits += 1;
        if visits > MAX_VISITS {
            result.blockers.push(failed(
                &shape.span,
                "symbolic_flow_budget_exceeded",
                "worklist exceeds bounded reference state propagation budget",
            ));
            break;
        }
        let Some(input) = ins[node_id].clone() else {
            continue;
        };
        let node = &shape.nodes[node_id];
        let mut output = input;
        for &index in &node.operation_indices {
            let Some(op) = method.operations.get(index) else {
                result.blockers.push(failed(
                    &node.span,
                    "invalid_operation_index",
                    "node referenced an absent C5.13 operation",
                ));
                continue;
            };
            if matches!(op, ClassReferenceOp::NullFlowState {
                phase, .. } if matches!(phase.as_str(),
                    "guard_true" | "guard_false" | "join"))
            {
                continue;
            }
            transfer(&mut output, op, &mut result.blockers);
        }
        if outs[node_id].as_ref() == Some(&output) {
            continue;
        }
        outs[node_id] = Some(output.clone());
        for (edge_index, edge) in shape.edges.iter().enumerate() {
            if edge.from != node_id {
                continue;
            }
            let Some(passed) = edge_transfer(edge, node, method, &output, &mut result.blockers)
            else {
                continue;
            };
            traversed[edge_index] = Some(passed.clone());
            let merged = match &ins[edge.to] {
                Some(previous) => merge_states(previous, &passed),
                None => passed,
            };
            if ins[edge.to].as_ref() != Some(&merged) {
                ins[edge.to] = Some(merged);
                if queued.insert(edge.to) {
                    queue.push_back(edge.to);
                }
            }
        }
    }
    for node in &shape.nodes {
        if node.kind != "merge" {
            continue;
        }
        for &index in &node.operation_indices {
            let Some(ClassReferenceOp::NullFlowState {
                phase,
                slot,
                nullability,
                ..
            }) = method.operations.get(index)
            else {
                continue;
            };
            if phase != "join" {
                continue;
            }
            let inferred = ins[node.id]
                .as_ref()
                .and_then(|map| map.get(slot))
                .map(|s| s.nullability.as_str())
                .unwrap_or("unknown");
            let disposition = if inferred == nullability {
                "matched"
            } else if contradictory(inferred, nullability) {
                result.blockers.push(failed(
                    &node.span,
                    "contradictory_join_state",
                    "source CFG route contradicts C5.7 definite null/nonnull join evidence",
                ));
                "contradiction"
            } else {
                "inconclusive"
            };
            result.joins.push(ClassReferenceJoinCheck {
                node_id: node.id,
                slot: slot.clone(),
                observed_nullability: nullability.clone(),
                inferred_nullability: inferred.into(),
                disposition: disposition.into(),
            });
        }
    }
    result.nodes = shape
        .nodes
        .iter()
        .map(|node| ClassReferenceStateNode {
            node_id: node.id,
            kind: node.kind.clone(),
            entry: ins[node.id].as_ref().map(view),
            exit: outs[node.id].as_ref().map(view),
            source_path_reached: ins[node.id].is_some(),
        })
        .collect();
    result.edges = shape
        .edges
        .iter()
        .enumerate()
        .map(|(index, edge)| ClassReferenceStateEdge {
            from: edge.from,
            to: edge.to,
            kind: edge.kind.clone(),
            source_path_reached: traversed[index].is_some(),
            outgoing: traversed[index].as_ref().map(view),
        })
        .collect();
    result.blockers.sort_by(|a, b| {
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
    result.blockers.dedup_by(|a, b| {
        a.span.file == b.span.file
            && a.span.start == b.span.start
            && a.span.end == b.span.end
            && a.construct == b.construct
            && a.reason == b.reason
    });
    result.symbolic_state_catalogued = result.blockers.is_empty();
    result
}

#[must_use]
pub fn propagate_reference_states(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
) -> ClassReferenceStateReport {
    let flow = catalogue_reference_flow_shapes(root, sources, requests);
    let mut report = ClassReferenceStateReport {
        schema: CLASS_REFERENCE_STATE_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        blockers: flow.blockers,
        source_integrity_valid: flow.source_integrity_valid,
        source_shapes_catalogued: flow.source_shapes_catalogued,
        source_states_catalogued: false,
        all_methods_symbolically_traced: false,
        executable_flow_proven: false,
        ownership_resolved: false,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    if !report.source_integrity_valid
        || !report.source_shapes_catalogued
        || !report.blockers.is_empty()
    {
        return report;
    }
    for class in flow.classes {
        let method_states = class
            .methods
            .iter()
            .zip(class.operations.methods.iter())
            .zip(class.operations.declaration.methods.iter())
            .map(|((shape, method), declaration)| infer_method(shape, method, declaration))
            .collect::<Vec<_>>();
        for method in &method_states {
            report.blockers.extend(method.blockers.iter().cloned());
        }
        report.classes.push(ClassReferenceStateClass {
            flow: class,
            methods: method_states,
            native_ready: false,
        });
    }
    report.classes.sort_by(|a, b| {
        (
            &a.flow.operations.declaration.file,
            &a.flow.operations.declaration.qualified_name,
        )
            .cmp(&(
                &b.flow.operations.declaration.file,
                &b.flow.operations.declaration.qualified_name,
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
    report.source_states_catalogued = report.source_integrity_valid
        && report.source_shapes_catalogued
        && report.blockers.is_empty()
        && report.classes.iter().all(|class| {
            class.methods.len() == class.flow.methods.len()
                && class.methods.len() == class.flow.operations.methods.len()
                && class.methods.iter().all(|method| !method.native_ready)
        });
    report.all_methods_symbolically_traced = report.source_states_catalogued
        && report
            .classes
            .iter()
            .all(|class| class.methods.iter().all(|m| m.symbolic_state_catalogued));
    report
}
