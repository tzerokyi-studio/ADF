use crate::{
    ClassOwnershipRequest, CsharpSourceUnit, audit_reference_operations,
    catalogue_class_exception_effects, review_reference_policy_matrix,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const CLASS_REFERENCE_READINESS_SCHEMA: &str = "rustify/csharp-reference-readiness-gate@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassReadinessCheck {
    pub code: String,
    pub status: String,
    pub reason: String,
    pub span: SourceSpan,
    pub native_readiness_evidence: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReadinessDecision {
    pub file: String,
    pub qualified_name: String,
    pub span: SourceSpan,
    pub class_kind: String,
    pub checks: Vec<ClassReadinessCheck>,
    pub source_catalogues_linked: bool,
    pub exception_effect_sites: usize,
    pub unproven_semantic_domains: Vec<String>,
    pub candidate_hypotheses_count: usize,
    pub unproven_candidate_concern_count: usize,
    pub disposition: String,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceReadinessReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassReadinessDecision>,
    pub blockers: Vec<Unsupported>,
    pub source_inventory_consistent: bool,
    pub exception_effect_inventory_complete: bool,
    pub research_gate_catalogued: bool,
    pub executable_semantics_resolved: bool,
    pub class_runtime_implemented: bool,
    pub compiler_evidence_present: bool,
    pub clr_parity_evidence_present: bool,
    pub ownership_resolved: bool,
    pub readiness_gate_passed: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
}

fn issue(at: &SourceSpan, code: &str, reason: &str) -> Unsupported {
    Unsupported {
        span: at.clone(),
        construct: code.into(),
        reason: reason.into(),
    }
}

fn check(code: &str, status: &str, reason: &str, span: &SourceSpan) -> ClassReadinessCheck {
    ClassReadinessCheck {
        code: code.into(),
        status: status.into(),
        reason: reason.into(),
        span: span.clone(),
        native_readiness_evidence: false,
    }
}

fn structural_checks(
    matched: bool,
    domains: &[String],
    span: &SourceSpan,
) -> Vec<ClassReadinessCheck> {
    let mut out = Vec::new();
    out.push(check(
        "source_ir_replay",
        if matched {
            "source_catalogued"
        } else {
            "source_mismatch"
        },
        if matched {
            "C5.14 source-only C5.13 operation replay matched its original text"
        } else {
            "exact source operation replay or declaration linkage was not established"
        },
        span,
    ));
    out.push(check(
        "source_reference_contract",
        if domains.is_empty() {
            "source_mismatch"
        } else {
            "unproven"
        },
        "C5.10 semantic obligation domains are still unproven",
        span,
    ));
    out
}

fn implementation_checks(span: &SourceSpan) -> Vec<ClassReadinessCheck> {
    [
        (
            "native_class_runtime",
            "no verified CLR-compatible object/GC/runtime model",
        ),
        (
            "native_class_emitter",
            "no independently verified C# class emitter or lowering",
        ),
        (
            "ownership_and_lifetime_proof",
            "no CLR-equivalent reference ownership/GC proof",
        ),
        (
            "native_compiler_evidence",
            "no generated native class has passed Rust compilation",
        ),
        (
            "clr_differential_oracle",
            "no original-vs-Rust CLR behavior parity evidence",
        ),
        (
            "exception_and_async_parity",
            "exception, finalization, scheduling and threading remain unproven",
        ),
    ]
    .iter()
    .map(|(code, reason)| check(code, "implementation_missing", reason, span))
    .collect()
}

#[must_use]
pub fn audit_reference_class_readiness(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
) -> ClassReferenceReadinessReport {
    let replay = audit_reference_operations(root, sources, requests);
    let policy = review_reference_policy_matrix(root, sources, requests);
    let exceptional = catalogue_class_exception_effects(root, sources);
    let mut report = ClassReferenceReadinessReport {
        schema: CLASS_REFERENCE_READINESS_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        blockers: replay.blockers,
        source_inventory_consistent: false,
        exception_effect_inventory_complete: exceptional.syntax_inventory_complete,
        research_gate_catalogued: false,
        executable_semantics_resolved: false,
        class_runtime_implemented: false,
        compiler_evidence_present: false,
        clr_parity_evidence_present: false,
        ownership_resolved: false,
        readiness_gate_passed: false,
        native_ready: false,
        verified_against_original: false,
    };
    report.blockers.extend(policy.blockers);
    report.blockers.extend(exceptional.blockers);
    if !replay.source_integrity_valid
        || !policy.candidate_matrix_catalogued
        || !report.blockers.is_empty()
    {
        return report;
    }
    let policies = policy
        .classes
        .iter()
        .map(|class| ((class.file.as_str(), class.qualified_name.as_str()), class))
        .collect::<BTreeMap<_, _>>();
    let mut seen = BTreeSet::new();
    for decision in replay.classes {
        let key = (decision.file.as_str(), decision.qualified_name.as_str());
        let Some(model) = policies.get(&key) else {
            report.blockers.push(issue(
                &decision.span,
                "missing_candidate_policy_class",
                "C5.19 candidate matrix has no exact C5.14 class",
            ));
            continue;
        };
        if model.span.start != decision.span.start
            || model.span.end != decision.span.end
            || model.unproven_contract_domains != decision.unproven_contract_domains
            || !seen.insert((decision.file.clone(), decision.qualified_name.clone()))
        {
            report.blockers.push(issue(
                &decision.span,
                "source_contract_matrix_mismatch",
                "class span, semantic domains or identity differ between C5.14 and C5.19",
            ));
            continue;
        }
        let linked = decision.source_replay_matches
            && decision.structural_invariants_valid
            && decision.findings.is_empty()
            && !model.unproven_contract_domains.is_empty()
            && model
                .candidates
                .iter()
                .all(|c| !c.native_ready && !c.ownership_resolved && !c.concerns.is_empty());
        let exception_effect_sites = exceptional
            .sites
            .iter()
            .filter(|site| {
                site.span.file == decision.file
                    && site.span.start >= decision.span.start
                    && site.span.end <= decision.span.end
            })
            .count();
        let mut checks =
            structural_checks(linked, &model.unproven_contract_domains, &decision.span);
        checks.push(check(
            "exception_source_effects",
            "unproven",
            &format!(
                "C5.46 recorded {exception_effect_sites} possible exceptional sites; neither absence nor source syntax proves CLR exception equivalence"
            ),
            &decision.span,
        ));
        checks.push(check(
            "ownership_hypotheses",
            "unproven",
            "all applicable C5.19 models retain incompatible or unverified CLR obligations",
            &decision.span,
        ));
        checks.push(check(
            "branch_effect_and_lifetime_inventory",
            "source_catalogued",
            "C5.17/C5.18 potential effects and lifetime constraints were listed, not discharged",
            &decision.span,
        ));
        checks.extend(implementation_checks(&decision.span));
        checks.sort_by(|a, b| a.code.cmp(&b.code));
        report.classes.push(ClassReadinessDecision {
            file: decision.file.clone(),
            qualified_name: decision.qualified_name.clone(),
            span: decision.span,
            class_kind: model.class_kind.clone(),
            checks,
            source_catalogues_linked: linked,
            exception_effect_sites,
            unproven_semantic_domains: model.unproven_contract_domains.clone(),
            candidate_hypotheses_count: model.candidates.len(),
            unproven_candidate_concern_count: model
                .candidates
                .iter()
                .map(|c| c.concerns.len())
                .sum::<usize>(),
            disposition: "blocked_unverified_clr_semantics".into(),
            native_ready: false,
        });
    }
    if report.classes.len() != policies.len() {
        report.blockers.push(issue(
            &SourceSpan {
                file: root.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            "incomplete_readiness_class_inventory",
            "replay and policy inventories have different class counts",
        ));
    }
    report
        .classes
        .sort_by(|a, b| (&a.file, &a.qualified_name).cmp(&(&b.file, &b.qualified_name)));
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
    report.source_inventory_consistent = report.blockers.is_empty()
        && !report.classes.is_empty()
        && report.classes.len() == policies.len()
        && report
            .classes
            .iter()
            .all(|c| c.source_catalogues_linked && !c.native_ready);
    report.research_gate_catalogued =
        report.source_inventory_consistent
            && report.classes.iter().all(|class| {
                class.checks.iter().any(|c| {
                    c.code == "native_class_emitter" && c.status == "implementation_missing"
                }) && class.checks.iter().any(|c| {
                    c.code == "clr_differential_oracle" && c.status == "implementation_missing"
                })
            });
    report
}
