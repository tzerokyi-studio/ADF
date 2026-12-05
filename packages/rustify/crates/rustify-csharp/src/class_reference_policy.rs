use crate::{
    ClassLifetimeClass, ClassLifetimeConstraint, ClassOwnershipCandidate, ClassOwnershipRequest,
    CsharpSourceUnit, catalogue_reference_lifetime_constraints,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::BTreeSet;

pub const CLASS_REFERENCE_POLICY_SCHEMA: &str = "rustify/csharp-reference-policy-matrix@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassPolicyConcern {
    pub code: String,
    pub reason: String,
    pub span: SourceSpan,
    pub evidence_class: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassPolicyCandidateReview {
    pub candidate: ClassOwnershipCandidate,
    pub explicitly_requested: bool,
    pub concerns: Vec<ClassPolicyConcern>,
    pub observed_source_risk_count: usize,
    pub required_contract_domains: Vec<String>,
    pub disposition: String,
    pub ownership_resolved: bool,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassPolicyMatrixClass {
    pub file: String,
    pub qualified_name: String,
    pub class_kind: String,
    pub span: SourceSpan,
    pub requested_ownership: Option<ClassOwnershipCandidate>,
    pub candidates: Vec<ClassPolicyCandidateReview>,
    pub source_risk_count: usize,
    pub unproven_contract_domains: Vec<String>,
    pub disposition: String,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferencePolicyReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassPolicyMatrixClass>,
    pub blockers: Vec<Unsupported>,
    pub lifetime_constraints_catalogued: bool,
    pub candidate_matrix_catalogued: bool,
    pub policy_selected: bool,
    pub ownership_resolved: bool,
    pub native_ready: bool,
    pub native_compiler_checked: bool,
    pub verified_against_original: bool,
}

const CANDIDATES: [ClassOwnershipCandidate; 4] = [
    ClassOwnershipCandidate::Box,
    ClassOwnershipCandidate::RcRefCell,
    ClassOwnershipCandidate::ArcMutex,
    ClassOwnershipCandidate::ExternalGc,
];

fn concern(
    code: &str,
    reason: &str,
    span: &SourceSpan,
    evidence_class: &str,
) -> ClassPolicyConcern {
    ClassPolicyConcern {
        code: code.into(),
        reason: reason.into(),
        span: span.clone(),
        evidence_class: evidence_class.into(),
    }
}

fn model_contract(candidate: ClassOwnershipCandidate) -> (&'static str, &'static str) {
    match candidate {
        ClassOwnershipCandidate::Box => (
            "box_alias_identity_unproven",
            "Unique Box ownership does not implement CLR shared mutable handle identity or GC",
        ),
        ClassOwnershipCandidate::RcRefCell => (
            "rc_cycle_thread_semantics_unproven",
            "Rc<RefCell> changes cycle collection, dynamic borrow failure and thread sharing",
        ),
        ClassOwnershipCandidate::ArcMutex => (
            "arc_locking_gc_semantics_unproven",
            "Arc<Mutex> adds locking, poison, contention and different GC/finalizer behavior",
        ),
        ClassOwnershipCandidate::ExternalGc => (
            "external_gc_runtime_missing",
            "No pinned CLR-compatible collector, handle ABI or finalization bridge is available",
        ),
    }
}

fn concerns_for(
    class: &ClassLifetimeClass,
    candidate: ClassOwnershipCandidate,
) -> Vec<ClassPolicyConcern> {
    let mut list = Vec::new();
    let (code, reason) = model_contract(candidate);
    list.push(concern(code, reason, &class.span, "candidate_contract"));
    list.push(concern(
        "clr_behavior_parity_unverified",
        "No independent CLR oracle or compiler evidence verifies this candidate",
        &class.span,
        "implementation_gate",
    ));
    list.push(concern(
        "native_class_emitter_unavailable",
        "Class-instance Rust lowering and runtime representation have not been implemented",
        &class.span,
        "implementation_gate",
    ));
    for domain in &class.unproven_contract_domains {
        list.push(concern(
            &format!("unproven_semantic_domain:{domain}"),
            "Source-only facts cannot discharge this C5.10 CLR obligation",
            &class.span,
            "semantic_domain",
        ));
    }
    let source = class
        .methods
        .iter()
        .flat_map(|m| m.constraints.iter())
        .chain(class.constructors.iter().flat_map(|c| c.constraints.iter()))
        .chain(class.class_scope_constraints.iter());
    for risk in source {
        list.push(risk_concern(risk));
    }
    for requirement in &class.ownership_requirements {
        list.push(concern(
            &format!("c5_9:{}", requirement.code),
            &requirement.reason,
            &requirement.span,
            "source_risk",
        ));
    }
    list.sort_by(|a, b| {
        (
            &a.span.file,
            a.span.start,
            a.span.end,
            &a.evidence_class,
            &a.code,
            &a.reason,
        )
            .cmp(&(
                &b.span.file,
                b.span.start,
                b.span.end,
                &b.evidence_class,
                &b.code,
                &b.reason,
            ))
    });
    list.dedup_by(|a, b| {
        a.span.file == b.span.file
            && a.span.start == b.span.start
            && a.span.end == b.span.end
            && a.code == b.code
            && a.evidence_class == b.evidence_class
    });
    list
}

fn risk_concern(constraint: &ClassLifetimeConstraint) -> ClassPolicyConcern {
    concern(
        &format!("c5_18:{}", constraint.code),
        &constraint.reason,
        &constraint.span,
        "source_risk",
    )
}

#[must_use]
pub fn review_reference_policy_matrix(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
) -> ClassReferencePolicyReport {
    let lifetime = catalogue_reference_lifetime_constraints(root, sources, requests);
    let mut report = ClassReferencePolicyReport {
        schema: CLASS_REFERENCE_POLICY_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        blockers: lifetime.blockers,
        lifetime_constraints_catalogued: lifetime.constraints_catalogued,
        candidate_matrix_catalogued: false,
        policy_selected: false,
        ownership_resolved: false,
        native_ready: false,
        native_compiler_checked: false,
        verified_against_original: false,
    };
    if !report.lifetime_constraints_catalogued || !report.blockers.is_empty() {
        return report;
    }
    for class in lifetime.classes {
        let source_risk_count = class
            .methods
            .iter()
            .map(|m| m.constraints.len())
            .sum::<usize>()
            + class
                .constructors
                .iter()
                .map(|c| c.constraints.len())
                .sum::<usize>()
            + class.class_scope_constraints.len();
        let candidates = if class.class_kind == "clr_static_class" {
            Vec::new()
        } else {
            CANDIDATES
                .iter()
                .copied()
                .map(|candidate| {
                    let concerns = concerns_for(&class, candidate);
                    ClassPolicyCandidateReview {
                        candidate,
                        explicitly_requested: class.proposed_ownership == Some(candidate),
                        concerns,
                        observed_source_risk_count: source_risk_count,
                        required_contract_domains: class.unproven_contract_domains.clone(),
                        disposition: "blocked_unproven".into(),
                        ownership_resolved: false,
                        native_ready: false,
                    }
                })
                .collect()
        };
        report.classes.push(ClassPolicyMatrixClass {
            file: class.file,
            qualified_name: class.qualified_name,
            span: class.span,
            class_kind: class.class_kind.clone(),
            requested_ownership: class.proposed_ownership,
            candidates,
            source_risk_count,
            unproven_contract_domains: class.unproven_contract_domains,
            disposition: if class.class_kind == "clr_static_class" {
                "static_type_not_applicable"
            } else {
                "blocked_unproven"
            }
            .into(),
            native_ready: false,
        });
    }
    report
        .classes
        .sort_by(|a, b| (&a.file, &a.qualified_name).cmp(&(&b.file, &b.qualified_name)));
    let mut seen = BTreeSet::new();
    for class in &report.classes {
        if !seen.insert((class.file.as_str(), class.qualified_name.as_str())) {
            report.blockers.push(Unsupported {
                span: class.span.clone(),
                construct: "duplicate_policy_class".into(),
                reason: "a class must have one candidate matrix".into(),
            });
        }
        if class.class_kind != "clr_static_class"
            && (class.candidates.len() != CANDIDATES.len()
                || class
                    .candidates
                    .iter()
                    .any(|c| c.concerns.is_empty() || c.native_ready || c.ownership_resolved))
        {
            report.blockers.push(Unsupported {
                span: class.span.clone(),
                construct: "incomplete_policy_matrix".into(),
                reason: "all four candidate hypotheses must retain unproven concerns".into(),
            });
        }
    }
    report.candidate_matrix_catalogued = report.blockers.is_empty()
        && report
            .classes
            .iter()
            .all(|class| !class.native_ready && !class.unproven_contract_domains.is_empty());
    report
}
