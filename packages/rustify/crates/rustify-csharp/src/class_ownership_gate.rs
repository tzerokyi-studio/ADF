use crate::{
    ClassEscapeClass, ClassEscapeSite, ClassTypeEdge, CsharpSourceUnit,
    analyze_reference_escape_constraints, analyze_reference_workspace_sources,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const CLASS_OWNERSHIP_GATE_SCHEMA: &str = "rustify/csharp-ownership-gate@1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassOwnershipCandidate {
    Box,
    RcRefCell,
    ArcMutex,
    ExternalGc,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassOwnershipRequest {
    pub qualified_name: String,
    pub candidate: ClassOwnershipCandidate,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassOwnershipRequirement {
    pub code: String,
    pub reason: String,
    pub evidence_level: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassOwnershipDecision {
    pub file: String,
    pub qualified_name: String,
    pub candidate: Option<ClassOwnershipCandidate>,
    pub disposition: String,
    pub has_reference_identity: bool,
    pub escape_site_count: usize,
    pub requirements: Vec<ClassOwnershipRequirement>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassOwnershipGateReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassOwnershipDecision>,
    pub blockers: Vec<Unsupported>,
    pub syntax_analyzed: bool,
    pub risk_sites_catalogued: bool,
    pub review_complete: bool,
    pub ownership_resolved: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

fn requirement(
    code: &str,
    reason: &str,
    level: &str,
    span: &SourceSpan,
) -> ClassOwnershipRequirement {
    ClassOwnershipRequirement {
        code: code.into(),
        reason: reason.into(),
        evidence_level: level.into(),
        span: span.clone(),
    }
}

fn push(
    out: &mut Vec<ClassOwnershipRequirement>,
    code: &str,
    reason: &str,
    level: &str,
    span: &SourceSpan,
) {
    out.push(requirement(code, reason, level, span));
}

fn proposal_blocker(name: &str, reason: &str, span: SourceSpan) -> Unsupported {
    Unsupported {
        span,
        construct: format!("ownership_candidate:{name}"),
        reason: reason.into(),
    }
}

fn root_span(root: &str) -> SourceSpan {
    SourceSpan {
        file: root.into(),
        start: 0,
        end: 0,
        line: 1,
        column: 1,
    }
}

fn field_reaches(
    start: &str,
    destination: &str,
    graph: &BTreeMap<String, BTreeSet<String>>,
    seen: &mut BTreeSet<String>,
) -> bool {
    if start == destination {
        return true;
    }
    if !seen.insert(start.into()) {
        return false;
    }
    graph.get(start).is_some_and(|neighbors| {
        neighbors
            .iter()
            .any(|next| field_reaches(next, destination, graph, seen))
    })
}

fn participates_in_field_cycle(name: &str, graph: &BTreeMap<String, BTreeSet<String>>) -> bool {
    graph.get(name).is_some_and(|neighbors| {
        neighbors
            .iter()
            .any(|next| field_reaches(next, name, graph, &mut BTreeSet::new()))
    })
}

fn site_reason(site: &ClassEscapeSite) -> &'static str {
    match site.kind.as_str() {
        "return_reference_escape_candidate" | "return_null_handle" => {
            "returned references need caller lifetime and alias analysis"
        }
        "static_field_root_unresolved" => {
            "static roots can outlive local scopes; initialization and GC semantics unresolved"
        }
        "class_field_lifetime_constraint"
        | "field_or_property_store_unresolved"
        | "unqualified_field_or_local_store_unresolved"
        | "indexer_or_array_store_unresolved" => {
            "fields/containers may share mutable references beyond the local scope"
        }
        "call_effect_or_argument_escape_unresolved"
        | "constructor_argument_escape_unresolved"
        | "constructor_effect_unresolved" => {
            "callee or constructor may retain or publish passed references"
        }
        "closure_capture_unresolved" | "event_subscription_or_delegate_escape_unresolved" => {
            "delegate/closure capture lifetime and invocation semantics unresolved"
        }
        "byref_alias_escape_unresolved" | "byref_argument_escape_unresolved" => {
            "byref/writeback may expose aliased mutable state"
        }
        "monitor_lifetime_unresolved" | "async_lifetime_unresolved" => {
            "concurrency, synchronization and async lifetime require CLR semantics"
        }
        "disposal_lifetime_unresolved" => "disposal order and lifetime have not been proven",
        "exception_reference_or_control_flow_escape_unresolved" => {
            "exceptional escape and unwinding are unmodeled"
        }
        _ => "source-only escape/effect evidence cannot prove a safe ownership policy",
    }
}

fn review_class(
    class: &ClassEscapeClass,
    requested: Option<ClassOwnershipCandidate>,
    unresolved_edges: &[&ClassTypeEdge],
    field_cycle: bool,
    reference_identity: bool,
) -> ClassOwnershipDecision {
    let mut requirements = Vec::new();
    if reference_identity {
        push(
            &mut requirements,
            "clr_reference_identity_unproven",
            "CLR identity, aliases, null handles, GC and finalizers are not proven equivalent",
            "source_only_unresolved",
            &class.span,
        );
        push(
            &mut requirements,
            "ownership_proof_unavailable",
            "an AST escape inventory cannot establish unique/shared/mutable ownership",
            "implementation_gate",
            &class.span,
        );
        push(
            &mut requirements,
            "class_emitter_unavailable",
            "no native C# instance-class emitter exists in this branch",
            "implementation_gate",
            &class.span,
        );
        push(
            &mut requirements,
            "native_compiler_validation_missing",
            "generated instance classes have not been compiled",
            "implementation_gate",
            &class.span,
        );
        push(
            &mut requirements,
            "original_behavior_parity_missing",
            "CLR-vs-native differential behavior was never checked",
            "implementation_gate",
            &class.span,
        );
        match requested {
            None => push(
                &mut requirements,
                "ownership_candidate_missing",
                "no explicit ownership candidate was supplied",
                "implementation_gate",
                &class.span,
            ),
            Some(ClassOwnershipCandidate::Box) => push(
                &mut requirements,
                "box_exclusive_ownership_unproven",
                "Box alone cannot be chosen while CLR reference aliasing is unresolved",
                "source_only_unresolved",
                &class.span,
            ),
            Some(ClassOwnershipCandidate::RcRefCell) => push(
                &mut requirements,
                "rc_refcell_semantics_unproven",
                "reference counts, cycles, interior mutability and thread behavior differ from CLR",
                "source_only_unresolved",
                &class.span,
            ),
            Some(ClassOwnershipCandidate::ArcMutex) => push(
                &mut requirements,
                "arc_mutex_semantics_unproven",
                "locking, atomicity, thread sharing, poison and GC semantics are unproven",
                "source_only_unresolved",
                &class.span,
            ),
            Some(ClassOwnershipCandidate::ExternalGc) => push(
                &mut requirements,
                "external_gc_bridge_unavailable",
                "no pinned CLR-compatible GC bridge or runtime integration is available",
                "implementation_gate",
                &class.span,
            ),
        }
        for edge in unresolved_edges {
            push(
                &mut requirements,
                "declared_type_binding_unresolved",
                &format!(
                    "{} {}: {} ({}) is not exactly bound",
                    edge.site_kind, edge.site_name, edge.declared_type, edge.resolution
                ),
                "source_only_unresolved",
                &edge.span,
            );
        }
        if field_cycle {
            push(
                &mut requirements,
                "class_field_cycle_unresolved",
                "field type graph contains a potential recursive reference cycle; heap and GC policy unresolved",
                "source_only_unresolved",
                &class.span,
            );
        }
        for site in &class.sites {
            push(
                &mut requirements,
                &format!("escape_site:{}", site.kind),
                site_reason(site),
                "source_only_unresolved",
                &site.span,
            );
        }
    } else if requested.is_some() {
        push(
            &mut requirements,
            "static_class_has_no_instance_ownership",
            "a static class has no CLR instance handles; candidate applies to instances only",
            "implementation_gate",
            &class.span,
        );
    }
    requirements.sort_by(|a, b| {
        (&a.span.file, a.span.start, a.span.end, &a.code).cmp(&(
            &b.span.file,
            b.span.start,
            b.span.end,
            &b.code,
        ))
    });
    requirements.dedup_by(|a, b| {
        a.span.file == b.span.file
            && a.span.start == b.span.start
            && a.span.end == b.span.end
            && a.code == b.code
    });
    ClassOwnershipDecision {
        file: class.file.clone(),
        qualified_name: class.qualified_name.clone(),
        candidate: requested,
        disposition: if reference_identity {
            "blocked"
        } else {
            "not_applicable"
        }
        .into(),
        has_reference_identity: reference_identity,
        escape_site_count: class.sites.len(),
        requirements,
    }
}

#[must_use]
pub fn assess_class_ownership_policies(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
) -> ClassOwnershipGateReport {
    let graph = analyze_reference_workspace_sources(root, sources);
    let escape = analyze_reference_escape_constraints(root, sources);
    let mut report = ClassOwnershipGateReport {
        schema: CLASS_OWNERSHIP_GATE_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        blockers: graph.blockers.clone(),
        syntax_analyzed: graph.syntax_analyzed && escape.syntax_analyzed,
        risk_sites_catalogued: escape.risk_sites_catalogued,
        review_complete: false,
        ownership_resolved: false,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    if report.blockers.is_empty() {
        report.blockers.extend(escape.blockers);
    }
    if !graph.syntax_analyzed || !escape.risk_sites_catalogued {
        return report;
    }
    let by_name = graph
        .classes
        .iter()
        .map(|class| (class.qualified_name.as_str(), class))
        .collect::<BTreeMap<_, _>>();
    let mut proposals = BTreeMap::<String, ClassOwnershipCandidate>::new();
    for request in requests {
        let Some(found) = by_name.get(request.qualified_name.as_str()) else {
            report.blockers.push(proposal_blocker(
                &request.qualified_name,
                "unknown or out-of-scope class ownership candidate; no guessed target",
                root_span(root),
            ));
            continue;
        };
        if proposals.contains_key(&request.qualified_name) {
            report.blockers.push(proposal_blocker(
                &request.qualified_name,
                "duplicate class ownership candidate; no last-wins selection",
                found.span.clone(),
            ));
            continue;
        }
        proposals.insert(request.qualified_name.clone(), request.candidate);
        if !found.reference_identity_required {
            report.blockers.push(proposal_blocker(
                &request.qualified_name,
                "static class cannot accept an instance ownership candidate",
                found.span.clone(),
            ));
        }
    }

    let mut field_adj = BTreeMap::<String, BTreeSet<String>>::new();
    for edge in &graph.edges {
        if edge.site_kind == "field" {
            if let Some(to) = &edge.target_class {
                field_adj
                    .entry(edge.source_class.clone())
                    .or_default()
                    .insert(to.clone());
            }
        }
    }
    for class in escape.classes {
        let graph_class = graph
            .classes
            .iter()
            .find(|c| c.qualified_name == class.qualified_name && c.file == class.file);
        let Some(graph_class) = graph_class else {
            report.blockers.push(proposal_blocker(
                &class.qualified_name,
                "class graph/escape snapshot mismatch",
                class.span.clone(),
            ));
            continue;
        };
        let unresolved_edges = graph
            .edges
            .iter()
            .filter(|edge| {
                edge.source_file == class.file
                    && edge.source_class == class.qualified_name
                    && !matches!(edge.resolution.as_str(), "declared_class" | "builtin_value")
            })
            .collect::<Vec<_>>();
        report.classes.push(review_class(
            &class,
            proposals.get(&class.qualified_name).copied(),
            &unresolved_edges,
            participates_in_field_cycle(&class.qualified_name, &field_adj),
            graph_class.reference_identity_required,
        ));
    }
    report
        .classes
        .sort_by(|a, b| (&a.file, &a.qualified_name).cmp(&(&b.file, &b.qualified_name)));
    report.blockers.sort_by(|a, b| {
        (&a.span.file, a.span.start, &a.construct, &a.reason).cmp(&(
            &b.span.file,
            b.span.start,
            &b.construct,
            &b.reason,
        ))
    });
    report.review_complete = report.syntax_analyzed
        && report.risk_sites_catalogued
        && report.blockers.is_empty()
        && report.classes.len() == graph.classes.len();

    report
}
