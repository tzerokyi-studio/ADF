use crate::{
    ClassOwnershipRequest, ClassReferenceOp, ClassReferenceStateClass, ClassReferenceStateMethod,
    CsharpSourceUnit, propagate_reference_states,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::{BTreeSet, VecDeque};

pub const CLASS_REFERENCE_EFFECTS_SCHEMA: &str = "rustify/csharp-reference-effect-routes@1";
const MAX_ROUTE_UPDATES: usize = 8192;

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceEffectSite {
    pub operation_index: usize,
    pub node_id: Option<usize>,
    pub kind: String,
    pub evidence: String,
    pub span: SourceSpan,
    pub possible_escape: bool,
    pub possible_side_effect: bool,
    pub source_route: String,
    pub disposition: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceEffectNode {
    pub node_id: usize,
    pub source_path_reached: bool,
    pub entry_may_sites: Vec<usize>,
    pub entry_all_traced_paths_sites: Vec<usize>,
    pub exit_may_sites: Vec<usize>,
    pub exit_all_traced_paths_sites: Vec<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceEffectPathSummary {
    pub exit_may_sites: Vec<usize>,
    pub exit_all_traced_paths_sites: Vec<usize>,
    pub opaque_or_untraced: bool,
    pub effect_free_proven: bool,
    pub escape_free_proven: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceMethodEffects {
    pub name: String,
    pub span: SourceSpan,
    pub sites: Vec<ClassReferenceEffectSite>,
    pub node_routes: Vec<ClassReferenceEffectNode>,
    pub summary: ClassReferenceEffectPathSummary,
    pub sites_catalogued: bool,
    pub traced_paths_catalogued: bool,
    pub blockers: Vec<Unsupported>,
    pub native_ready: bool,
}

#[derive(Debug, Serialize)]
pub struct ClassReferenceConstructorEffects {
    pub name: String,
    pub span: SourceSpan,
    pub sites: Vec<ClassReferenceEffectSite>,
    pub execution_traced: bool,
    pub native_ready: bool,
}

#[derive(Debug, Serialize)]
pub struct ClassReferenceClassEffects {
    pub state: ClassReferenceStateClass,
    pub methods: Vec<ClassReferenceMethodEffects>,
    pub constructors: Vec<ClassReferenceConstructorEffects>,
    pub class_scope_sites: Vec<ClassReferenceEffectSite>,
    pub native_ready: bool,
}

#[derive(Debug, Serialize)]
pub struct ClassReferenceEffectsReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassReferenceClassEffects>,
    pub blockers: Vec<Unsupported>,
    pub source_integrity_valid: bool,
    pub source_states_catalogued: bool,
    pub source_effects_catalogued: bool,
    pub all_methods_with_traced_paths: bool,
    pub effects_resolved: bool,
    pub escapes_proven_safe: bool,
    pub ownership_resolved: bool,
    pub native_ready: bool,
    pub native_compiler_checked: bool,
    pub verified_against_original: bool,
}

type Set = BTreeSet<usize>;

fn failure(at: &SourceSpan, kind: &str, reason: &str) -> Unsupported {
    Unsupported {
        span: at.clone(),
        construct: kind.into(),
        reason: reason.into(),
    }
}

fn event_descriptor(op: &ClassReferenceOp) -> Option<(&'static str, bool, bool, String)> {
    match op {
        ClassReferenceOp::ReturnHandle { .. } => Some((
            "reference_return_candidate",
            true,
            false,
            "c5_5_symbolic_handle".into(),
        )),
        ClassReferenceOp::NewHandleCandidate { .. } => Some((
            "construction_effect_candidate",
            false,
            true,
            "c5_5_source_new_candidate".into(),
        )),
        ClassReferenceOp::NullFlowState {
            phase,
            nullability,
            provenance,
            ..
        } if matches!(phase.as_str(), "local" | "assignment")
            && nullability == "nonnull_at_new"
            && provenance.as_deref().is_some_and(|p| p.starts_with("new:")) =>
        {
            Some((
                "construction_effect_candidate",
                false,
                true,
                "c5_7_source_new_candidate".into(),
            ))
        }
        ClassReferenceOp::PotentialEscape {
            site_kind,
            evidence_level,
            ..
        } => {
            let (category, possible_escape, possible_side_effect) = match site_kind.as_str() {
                "return_null_handle" => ("null_return_observation", false, false),
                "return_reference_escape_candidate" => ("reference_return_candidate", true, false),
                "constructor_effect_unresolved" | "field_initializer_effect_unresolved" => {
                    ("constructor_or_initializer_effect", false, true)
                }
                "constructor_argument_escape_unresolved" => {
                    ("constructor_argument_escape", true, true)
                }
                "field_or_property_store_unresolved"
                | "unqualified_field_or_local_store_unresolved"
                | "indexer_or_array_store_unresolved" => ("storage_escape_candidate", true, true),
                "call_effect_or_argument_escape_unresolved"
                | "call_target_effect_and_argument_escape_unresolved" => {
                    ("call_or_argument_escape_candidate", true, true)
                }
                "byref_argument_escape_unresolved" | "byref_alias_escape_unresolved" => {
                    ("byref_escape_candidate", true, true)
                }
                "static_field_root_unresolved" => ("static_root_candidate", true, true),
                _ => ("unclassified_potential_effect", true, true),
            };
            Some((
                category,
                possible_escape,
                possible_side_effect,
                format!("c5_8:{site_kind}:{evidence_level}"),
            ))
        }
        ClassReferenceOp::UnresolvedEffect { construct, .. } => Some((
            "unresolved_analysis_or_runtime_effect",
            true,
            true,
            format!("c5_13:{construct}"),
        )),
        ClassReferenceOp::ParameterHandle { .. }
        | ClassReferenceOp::CopyHandle { .. }
        | ClassReferenceOp::NullHandle { .. }
        | ClassReferenceOp::NullFlowState { .. }
        | ClassReferenceOp::IdentityPredicate { .. } => None,
    }
}

fn classify(
    op_index: usize,
    op: &ClassReferenceOp,
    node_id: Option<usize>,
    source_route: &str,
) -> Option<ClassReferenceEffectSite> {
    let (kind, possible_escape, possible_side_effect, evidence) = event_descriptor(op)?;
    Some(ClassReferenceEffectSite {
        operation_index: op_index,
        node_id,
        kind: kind.into(),
        evidence,
        span: op.span().clone(),
        possible_escape,
        possible_side_effect,
        source_route: source_route.into(),
        disposition: "potential_source_evidence_unverified".into(),
    })
}

#[derive(Clone, PartialEq, Eq)]
struct Route {
    may: Set,
    all: Set,
}

impl Route {
    fn empty() -> Self {
        Self {
            may: Set::new(),
            all: Set::new(),
        }
    }

    fn derive_from_sites(&self, sites: &Set) -> Self {
        Self {
            may: self.may.union(sites).copied().collect(),
            all: self.all.union(sites).copied().collect(),
        }
    }

    fn joining(&self, alternative: &Self) -> Self {
        Self {
            may: self.may.union(&alternative.may).copied().collect(),
            all: self.all.intersection(&alternative.all).copied().collect(),
        }
    }
}

fn ids(set: &Set) -> Vec<usize> {
    set.iter().copied().collect()
}

fn summarize(
    site_count: usize,
    route: Option<&Route>,
    opaque: bool,
) -> ClassReferenceEffectPathSummary {
    let (may, all) = match route {
        Some(r) => (ids(&r.may), ids(&r.all)),
        None => (Vec::new(), Vec::new()),
    };
    let _ = site_count;
    ClassReferenceEffectPathSummary {
        exit_may_sites: may,
        exit_all_traced_paths_sites: all,
        opaque_or_untraced: opaque,
        effect_free_proven: false,
        escape_free_proven: false,
    }
}

fn analyze_method(
    method: &ClassReferenceStateMethod,
    flow: &crate::ClassReferenceMethodFlow,
    ops: &crate::ClassReferenceMethodOps,
) -> ClassReferenceMethodEffects {
    let mut result = ClassReferenceMethodEffects {
        name: method.name.clone(),
        span: method.span.clone(),
        sites: Vec::new(),
        node_routes: Vec::new(),
        summary: summarize(0, None, true),
        sites_catalogued: false,
        traced_paths_catalogued: false,
        blockers: method.blockers.clone(),
        native_ready: false,
    };
    let count = flow.nodes.len();
    if method.nodes.len() != count
        || method.edges.len() != flow.edges.len()
        || method.span.start != flow.span.start
        || method.span.end != flow.span.end
        || method.name != flow.name
        || ops.span.start != flow.span.start
        || ops.span.end != flow.span.end
    {
        result.blockers.push(failure(
            &flow.span,
            "effect_flow_shape_mismatch",
            "C5.13, C5.15 and C5.16 method identities or graph sizes disagree",
        ));
        return result;
    }
    let mut located = vec![None::<usize>; ops.operations.len()];
    let mut duplicates = Set::new();
    for node in &flow.nodes {
        for &index in &node.operation_indices {
            if index >= located.len() {
                result.blockers.push(failure(
                    &node.span,
                    "effect_operation_index_out_of_range",
                    "C5.15 node points beyond the original C5.13 operations",
                ));
                continue;
            }
            if located[index].replace(node.id).is_some() {
                duplicates.insert(index);
            }
        }
    }
    for index in duplicates {
        result.blockers.push(failure(
            ops.operations[index].span(),
            "effect_operation_duplicated",
            "potential effect was anchored to more than one source node",
        ));
    }
    for (index, op) in ops.operations.iter().enumerate() {
        let site_kind = event_descriptor(op);
        if site_kind.is_none() {
            continue;
        }
        let Some(node_id) = located[index] else {
            result.blockers.push(failure(
                op.span(),
                "effect_operation_unanchored",
                "potential effect or escape must have one source-local graph node",
            ));
            continue;
        };
        let path = if flow.disposition == "opaque_unresolved" || !method.symbolic_state_catalogued {
            "opaque_unresolved"
        } else if method.nodes[node_id].source_path_reached {
            "traced_source_path"
        } else {
            "not_traced_on_bounded_paths"
        };
        if let Some(site) = classify(index, op, Some(node_id), path) {
            result.sites.push(site);
        }
    }
    result.sites.sort_by_key(|s| s.operation_index);
    result.sites_catalogued = result.blockers.is_empty();

    if !method.symbolic_state_catalogued || !result.sites_catalogued {
        result.node_routes = flow
            .nodes
            .iter()
            .map(|node| ClassReferenceEffectNode {
                node_id: node.id,
                source_path_reached: false,
                entry_may_sites: Vec::new(),
                entry_all_traced_paths_sites: Vec::new(),
                exit_may_sites: Vec::new(),
                exit_all_traced_paths_sites: Vec::new(),
            })
            .collect();
        return result;
    }
    if count < 2
        || flow.nodes.iter().enumerate().any(|(id, n)| n.id != id)
        || method
            .nodes
            .iter()
            .enumerate()
            .any(|(id, n)| n.node_id != id)
        || flow.edges.iter().enumerate().any(|(id, e)| {
            e.from >= count
                || e.to >= count
                || method.edges[id].from != e.from
                || method.edges[id].to != e.to
                || method.edges[id].kind != e.kind
        })
    {
        result.blockers.push(failure(
            &flow.span,
            "effect_route_graph_mismatch",
            "C5.16 edge/source identities are not an exact C5.15 graph",
        ));
        result.sites_catalogued = false;
        return result;
    }
    let mut per_node = vec![Set::new(); count];
    for site in &result.sites {
        if let Some(node_id) = site.node_id {
            per_node[node_id].insert(site.operation_index);
        }
    }
    let mut incoming = vec![None::<Route>; count];
    let mut outgoing = vec![None::<Route>; count];
    incoming[0] = Some(Route::empty());
    let mut queue = VecDeque::from([0_usize]);
    let mut queued = BTreeSet::from([0_usize]);
    let mut updates = 0;
    while let Some(node_id) = queue.pop_front() {
        queued.remove(&node_id);
        updates += 1;
        if updates > MAX_ROUTE_UPDATES {
            result.blockers.push(failure(
                &flow.span,
                "effect_route_budget_exceeded",
                "bounded source-effect route propagation exceeded its work budget",
            ));
            break;
        }
        let Some(input) = incoming[node_id].clone() else {
            continue;
        };
        if !method.nodes[node_id].source_path_reached {
            result.blockers.push(failure(
                &flow.nodes[node_id].span,
                "effect_state_path_disagreement",
                "effect routing reached a node absent from C5.16 source states",
            ));
            continue;
        }
        let next = input.derive_from_sites(&per_node[node_id]);
        if outgoing[node_id].as_ref() == Some(&next) {
            continue;
        }
        outgoing[node_id] = Some(next.clone());
        for (index, edge) in flow.edges.iter().enumerate() {
            if edge.from != node_id || !method.edges[index].source_path_reached {
                continue;
            }
            let merged = match &incoming[edge.to] {
                None => next.clone(),
                Some(previous) => previous.joining(&next),
            };
            if incoming[edge.to].as_ref() != Some(&merged) {
                incoming[edge.to] = Some(merged);
                if queued.insert(edge.to) {
                    queue.push_back(edge.to);
                }
            }
        }
    }
    result.node_routes = flow
        .nodes
        .iter()
        .map(|node| {
            let (in_may, in_all) = incoming[node.id]
                .as_ref()
                .map(|r| (ids(&r.may), ids(&r.all)))
                .unwrap_or_default();
            let (out_may, out_all) = outgoing[node.id]
                .as_ref()
                .map(|r| (ids(&r.may), ids(&r.all)))
                .unwrap_or_default();
            ClassReferenceEffectNode {
                node_id: node.id,
                source_path_reached: method.nodes[node.id].source_path_reached,
                entry_may_sites: in_may,
                entry_all_traced_paths_sites: in_all,
                exit_may_sites: out_may,
                exit_all_traced_paths_sites: out_all,
            }
        })
        .collect();
    result.summary = summarize(
        result.sites.len(),
        incoming.get(1).and_then(Option::as_ref),
        false,
    );
    result.traced_paths_catalogued =
        result.blockers.is_empty() && incoming.get(1).is_some_and(Option::is_some);
    result
}

fn class_scope_sites(operations: &[ClassReferenceOp]) -> Vec<ClassReferenceEffectSite> {
    operations
        .iter()
        .enumerate()
        .filter_map(|(i, op)| classify(i, op, None, "class_scope_untraced"))
        .collect()
}

#[must_use]
pub fn catalogue_reference_effect_routes(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
) -> ClassReferenceEffectsReport {
    let states = propagate_reference_states(root, sources, requests);
    let mut report = ClassReferenceEffectsReport {
        schema: CLASS_REFERENCE_EFFECTS_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        blockers: states.blockers,
        source_integrity_valid: states.source_integrity_valid,
        source_states_catalogued: states.source_states_catalogued,
        source_effects_catalogued: false,
        all_methods_with_traced_paths: false,
        effects_resolved: false,
        escapes_proven_safe: false,
        ownership_resolved: false,
        native_ready: false,
        native_compiler_checked: false,
        verified_against_original: false,
    };
    if !report.source_integrity_valid
        || !report.source_states_catalogued
        || !report.blockers.is_empty()
    {
        return report;
    }
    for class in states.classes {
        let methods = class
            .methods
            .iter()
            .zip(class.flow.methods.iter())
            .zip(class.flow.operations.methods.iter())
            .map(|((state, shape), ops)| analyze_method(state, shape, ops))
            .collect::<Vec<_>>();
        for method in &methods {
            report.blockers.extend(method.blockers.iter().cloned());
        }
        let constructors = class
            .flow
            .operations
            .constructors
            .iter()
            .map(|ctor| ClassReferenceConstructorEffects {
                name: ctor.name.clone(),
                span: ctor.span.clone(),
                sites: class_scope_sites(&ctor.operations),
                execution_traced: false,
                native_ready: false,
            })
            .collect();
        let class_scope = class_scope_sites(&class.flow.operations.class_scope_operations);
        report.classes.push(ClassReferenceClassEffects {
            state: class,
            methods,
            constructors,
            class_scope_sites: class_scope,
            native_ready: false,
        });
    }
    report.classes.sort_by(|a, b| {
        (
            &a.state.flow.operations.declaration.file,
            &a.state.flow.operations.declaration.qualified_name,
        )
            .cmp(&(
                &b.state.flow.operations.declaration.file,
                &b.state.flow.operations.declaration.qualified_name,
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
    report.source_effects_catalogued = report.blockers.is_empty()
        && report.classes.iter().all(|c| {
            c.methods.len() == c.state.methods.len()
                && c.methods
                    .iter()
                    .all(|m| m.sites_catalogued && !m.native_ready)
                && !c.native_ready
        });
    report.all_methods_with_traced_paths = report.source_effects_catalogued
        && report
            .classes
            .iter()
            .all(|c| c.methods.iter().all(|m| m.traced_paths_catalogued));
    report
}
