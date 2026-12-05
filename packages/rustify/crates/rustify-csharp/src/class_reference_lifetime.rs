use crate::{
    ClassOwnershipCandidate, ClassOwnershipRequest, ClassOwnershipRequirement,
    ClassReferenceEffectSite, CsharpSourceUnit, assess_class_ownership_policies,
    catalogue_reference_effect_routes,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const CLASS_REFERENCE_LIFETIME_SCHEMA: &str = "rustify/csharp-reference-lifetime-constraints@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassLifetimeConstraint {
    pub code: String,
    pub reason: String,
    pub evidence_level: String,
    pub source_route: String,
    pub member: String,
    pub operation_index: Option<usize>,
    pub span: SourceSpan,
    pub required_contract_domains: Vec<String>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassLifetimeMember {
    pub name: String,
    pub span: SourceSpan,
    pub member_kind: String,
    pub constraints: Vec<ClassLifetimeConstraint>,
    pub bounded_path_trace: bool,
    pub lifetime_resolved: bool,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassLifetimeClass {
    pub file: String,
    pub qualified_name: String,
    pub span: SourceSpan,
    pub class_kind: String,
    pub proposed_ownership: Option<ClassOwnershipCandidate>,
    pub ownership_requirements: Vec<ClassOwnershipRequirement>,
    pub methods: Vec<ClassLifetimeMember>,
    pub constructors: Vec<ClassLifetimeMember>,
    pub class_scope_constraints: Vec<ClassLifetimeConstraint>,
    pub unproven_contract_domains: Vec<String>,
    pub lifetime_resolved: bool,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceLifetimeReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassLifetimeClass>,
    pub blockers: Vec<Unsupported>,
    pub source_effects_catalogued: bool,
    pub ownership_review_complete: bool,
    pub constraints_catalogued: bool,
    pub lifetimes_proven: bool,
    pub ownership_resolved: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

fn mismatch(at: &SourceSpan, reason: &str) -> Unsupported {
    Unsupported {
        span: at.clone(),
        construct: "lifetime_catalogue_mismatch".into(),
        reason: reason.into(),
    }
}

fn domains(code: &str) -> &'static [&'static str] {
    match code {
        "reference_return_candidate" | "null_return_observation" => &[
            "lifetime_and_escape",
            "nullable_reference_handles",
            "reference_aliasing",
        ],
        "storage_escape_candidate" | "static_root_candidate" => &[
            "field_storage",
            "lifetime_and_escape",
            "reference_aliasing",
            "gc_and_finalization",
        ],
        "call_or_argument_escape_candidate" | "byref_escape_candidate" => &[
            "expression_effects",
            "lifetime_and_escape",
            "reference_aliasing",
            "dispatch_and_subtyping",
        ],
        "construction_effect_candidate"
        | "constructor_or_initializer_effect"
        | "constructor_argument_escape" => &[
            "heap_allocation",
            "expression_effects",
            "lifetime_and_escape",
        ],
        "unresolved_analysis_or_runtime_effect" | "unclassified_potential_effect" => &[
            "expression_effects",
            "lifetime_and_escape",
            "ownership_implementation",
        ],
        _ => &["lifetime_and_escape", "ownership_implementation"],
    }
}

fn reason_for(code: &str) -> &'static str {
    match code {
        "reference_return_candidate" => {
            "reference return may extend alias lifetime into caller; no CLR lifetime proof"
        }
        "null_return_observation" => {
            "null return is a syntactic observation, not proof of caller behavior"
        }
        "storage_escape_candidate" => {
            "stored class handle may be retained, mutated or observed through aliases"
        }
        "static_root_candidate" => "static storage can retain identity beyond method-local scopes",
        "call_or_argument_escape_candidate" => {
            "unknown callee may publish, mutate or retain passed references"
        }
        "byref_escape_candidate" => "byref/writeback and alias lifetime require CLR binding",
        "construction_effect_candidate" | "constructor_or_initializer_effect" => {
            "constructor, publication, allocation and finalization order unproven"
        }
        "constructor_argument_escape" => {
            "constructor may retain arguments and publish partially initialized state"
        }
        "unresolved_analysis_or_runtime_effect" => {
            "unclassified source effect cannot establish reference lifetime safety"
        }
        _ => "source-only effect cannot establish GC, alias or lifetime equivalence",
    }
}

fn from_site(
    site: &ClassReferenceEffectSite,
    member: &str,
    scope: &str,
) -> ClassLifetimeConstraint {
    ClassLifetimeConstraint {
        code: format!("{scope}:{}", site.kind),
        reason: reason_for(&site.kind).into(),
        evidence_level: site.evidence.clone(),
        source_route: site.source_route.clone(),
        member: member.into(),
        operation_index: Some(site.operation_index),
        span: site.span.clone(),
        required_contract_domains: domains(&site.kind).iter().map(|s| (*s).into()).collect(),
        status: "unproven".into(),
    }
}

fn mandatory(class_kind: &str, span: &SourceSpan) -> ClassLifetimeConstraint {
    ClassLifetimeConstraint {
        code: "unproven_class_lifetime_contract".into(),
        reason: if class_kind == "clr_static_class" {
            "static type initialization and root lifetime lack CLR parity"
        } else {
            "CLR reference identity, aliasing, GC cycles and finalization lack proof"
        }
        .into(),
        evidence_level: "c5_10_unproven_semantics".into(),
        source_route: "class_scope_untraced".into(),
        member: "<class>".into(),
        operation_index: None,
        span: span.clone(),
        required_contract_domains: if class_kind == "clr_static_class" {
            vec!["static_initialization".into(), "clr_behavior_parity".into()]
        } else {
            vec![
                "lifetime_and_escape".into(),
                "gc_and_finalization".into(),
                "ownership_implementation".into(),
            ]
        },
        status: "unproven".into(),
    }
}

fn sort_constraints(items: &mut [ClassLifetimeConstraint]) {
    items.sort_by(|a, b| {
        (
            &a.span.file,
            a.span.start,
            a.span.end,
            &a.code,
            &a.member,
            &a.operation_index,
        )
            .cmp(&(
                &b.span.file,
                b.span.start,
                b.span.end,
                &b.code,
                &b.member,
                &b.operation_index,
            ))
    });
}

#[must_use]
pub fn catalogue_reference_lifetime_constraints(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
) -> ClassReferenceLifetimeReport {
    let effects = catalogue_reference_effect_routes(root, sources, requests);
    let ownership = assess_class_ownership_policies(root, sources, requests);
    let mut report = ClassReferenceLifetimeReport {
        schema: CLASS_REFERENCE_LIFETIME_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        blockers: effects.blockers,
        source_effects_catalogued: effects.source_effects_catalogued,
        ownership_review_complete: ownership.review_complete,
        constraints_catalogued: false,
        lifetimes_proven: false,
        ownership_resolved: false,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    report.blockers.extend(ownership.blockers);
    if !report.source_effects_catalogued
        || !report.ownership_review_complete
        || !report.blockers.is_empty()
    {
        return report;
    }
    let owners = ownership
        .classes
        .iter()
        .map(|d| ((d.file.as_str(), d.qualified_name.as_str()), d))
        .collect::<BTreeMap<_, _>>();
    let mut seen = BTreeSet::new();
    for class in effects.classes {
        let decl = &class.state.flow.operations.declaration;
        let key = (decl.file.as_str(), decl.qualified_name.as_str());
        let Some(owner) = owners.get(&key) else {
            report.blockers.push(mismatch(
                &decl.span,
                "C5.9 ownership review lacks the exact C5.17 class",
            ));
            continue;
        };
        if !seen.insert((decl.file.clone(), decl.qualified_name.clone())) {
            report
                .blockers
                .push(mismatch(&decl.span, "duplicate lifetime class identity"));
            continue;
        }
        if owner.has_reference_identity != (decl.class_kind != "clr_static_class") {
            report.blockers.push(mismatch(
                &decl.span,
                "C5.9 reference identity disagrees with exact class kind",
            ));
            continue;
        }
        let methods = class
            .methods
            .iter()
            .map(|m| {
                let mut constraints = m
                    .sites
                    .iter()
                    .map(|s| from_site(s, &m.name, "method"))
                    .collect::<Vec<_>>();
                if !m.traced_paths_catalogued {
                    constraints.push(ClassLifetimeConstraint {
                        code: "method_runtime_path_unresolved".into(),
                        reason: "no complete bounded symbolic path; unknown CLR effects possible"
                            .into(),
                        evidence_level: "c5_16_opaque_or_untraced".into(),
                        source_route: "opaque_unresolved".into(),
                        member: m.name.clone(),
                        operation_index: None,
                        span: m.span.clone(),
                        required_contract_domains: vec![
                            "expression_effects".into(),
                            "lifetime_and_escape".into(),
                        ],
                        status: "unproven".into(),
                    });
                }
                sort_constraints(&mut constraints);
                ClassLifetimeMember {
                    name: m.name.clone(),
                    span: m.span.clone(),
                    member_kind: "method".into(),
                    constraints,
                    bounded_path_trace: m.traced_paths_catalogued,
                    lifetime_resolved: false,
                    native_ready: false,
                }
            })
            .collect::<Vec<_>>();
        let constructors = class
            .constructors
            .iter()
            .map(|c| {
                let mut constraints = c
                    .sites
                    .iter()
                    .map(|s| from_site(s, &c.name, "constructor"))
                    .collect::<Vec<_>>();
                sort_constraints(&mut constraints);
                ClassLifetimeMember {
                    name: c.name.clone(),
                    span: c.span.clone(),
                    member_kind: "constructor".into(),
                    constraints,
                    bounded_path_trace: false,
                    lifetime_resolved: false,
                    native_ready: false,
                }
            })
            .collect::<Vec<_>>();
        let mut class_scope_constraints = class
            .class_scope_sites
            .iter()
            .map(|site| from_site(site, "<class>", "class_scope"))
            .collect::<Vec<_>>();
        class_scope_constraints.push(mandatory(&decl.class_kind, &decl.span));
        sort_constraints(&mut class_scope_constraints);
        report.classes.push(ClassLifetimeClass {
            file: decl.file.clone(),
            qualified_name: decl.qualified_name.clone(),
            span: decl.span.clone(),
            class_kind: decl.class_kind.clone(),
            proposed_ownership: owner.candidate,
            ownership_requirements: owner.requirements.clone(),
            methods,
            constructors,
            class_scope_constraints,
            unproven_contract_domains: decl.unproven_contract_domains.clone(),
            lifetime_resolved: false,
            native_ready: false,
        });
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
    report.constraints_catalogued = report.blockers.is_empty()
        && report.classes.len() == owners.len()
        && report.classes.iter().all(|class| {
            !class.native_ready
                && !class.lifetime_resolved
                && !class.unproven_contract_domains.is_empty()
                && !class.class_scope_constraints.is_empty()
                && class
                    .methods
                    .iter()
                    .all(|m| !m.native_ready && !m.lifetime_resolved)
                && class
                    .constructors
                    .iter()
                    .all(|c| !c.native_ready && !c.lifetime_resolved)
        });
    report
}
