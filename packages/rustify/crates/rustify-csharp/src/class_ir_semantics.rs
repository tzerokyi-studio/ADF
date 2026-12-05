use crate::{
    ClassAliasEvent, ClassAliasMethod, ClassAliasReport, ClassEscapeSite, ClassIdentityObservation,
    ClassIrClass, ClassIrReport, ClassNullFlowEvent, ClassNullFlowMethod, ClassNullFlowReport,
    ClassOwnershipRequest, CsharpSourceUnit, analyze_reference_aliases,
    analyze_reference_escape_constraints, analyze_reference_null_flow, build_reference_class_ir,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const CLASS_IR_SEMANTICS_SCHEMA: &str = "rustify/csharp-class-ir-semantics@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassIrMethodEvidence {
    pub name: String,
    pub span: SourceSpan,
    pub straight_line_traced: bool,
    pub branch_null_traced: bool,
    pub observation_source: String,
    pub alias_events: Vec<ClassAliasEvent>,
    pub branch_events: Vec<ClassNullFlowEvent>,
    pub identity_observations: Vec<ClassIdentityObservation>,
    pub potential_escapes: Vec<ClassEscapeSite>,
    pub analysis_blockers: Vec<Unsupported>,
    pub executable_semantics: String,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassIrConstructorEvidence {
    pub name: String,
    pub span: SourceSpan,
    pub potential_escapes: Vec<ClassEscapeSite>,
    pub executable_semantics: String,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassIrLinkedClass {
    pub declaration: ClassIrClass,
    pub methods: Vec<ClassIrMethodEvidence>,
    pub constructors: Vec<ClassIrConstructorEvidence>,
    pub potential_escapes: Vec<ClassEscapeSite>,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassIrSemanticsReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassIrLinkedClass>,
    pub blockers: Vec<Unsupported>,
    pub syntax_analyzed: bool,
    pub declarations_catalogued: bool,
    pub source_evidence_linked: bool,
    pub executable_semantics_resolved: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

type MethodKey<'a> = (&'a str, &'a str, u32, u32);

fn method_key<'a>(file: &'a str, owner: &'a str, span: &SourceSpan) -> MethodKey<'a> {
    (file, owner, span.start, span.end)
}

fn located_inside(inner: &SourceSpan, outer: &SourceSpan) -> bool {
    inner.file == outer.file && inner.start >= outer.start && inner.end <= outer.end
}

fn local_blockers(blockers: &[Unsupported], scope: &SourceSpan) -> Vec<Unsupported> {
    blockers
        .iter()
        .filter(|b| located_inside(&b.span, scope))
        .cloned()
        .collect()
}

fn local_escapes(sites: &[ClassEscapeSite], scope: &SourceSpan) -> Vec<ClassEscapeSite> {
    sites
        .iter()
        .filter(|s| located_inside(&s.span, scope))
        .cloned()
        .collect()
}

fn mismatch(path: &str, span: &SourceSpan, reason: &str) -> Unsupported {
    Unsupported {
        span: span.clone(),
        construct: "class_ir_semantic_link".into(),
        reason: format!("{path}: {reason}"),
    }
}

fn method_evidence(
    method: &crate::ClassIrMethod,
    location: (&str, &str),
    alias: &BTreeMap<MethodKey<'_>, &ClassAliasMethod>,
    branch: &BTreeMap<MethodKey<'_>, &ClassNullFlowMethod>,
    alias_blockers: &[Unsupported],
    branch_blockers: &[Unsupported],
    risks: &[ClassEscapeSite],
) -> ClassIrMethodEvidence {
    let (file, owner) = location;
    let key = method_key(file, owner, &method.span);
    let exact_alias = alias.get(&key).copied();
    let exact_branch = branch.get(&key).copied();
    let straight_line_traced = exact_alias.is_some();
    let branch_null_traced = exact_branch.is_some();
    let has_branch_refinement = exact_branch.is_some_and(|flow| {
        flow.events
            .iter()
            .any(|e| matches!(e.kind.as_str(), "guard_true" | "guard_false" | "join"))
    });
    let (observation_source, identity_observations) =
        if has_branch_refinement || exact_alias.is_none() {
            if let Some(flow) = exact_branch {
                ("branch_flow", flow.observations.clone())
            } else {
                ("unresolved", Vec::new())
            }
        } else if let Some(flow) = exact_alias {
            ("straight_line", flow.observations.clone())
        } else {
            ("unresolved", Vec::new())
        };
    let mut analysis_blockers = local_blockers(alias_blockers, &method.span);
    analysis_blockers.extend(local_blockers(branch_blockers, &method.span));
    analysis_blockers.sort_by(|a, b| {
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
    analysis_blockers.dedup_by(|a, b| {
        a.span.file == b.span.file
            && a.span.start == b.span.start
            && a.span.end == b.span.end
            && a.construct == b.construct
            && a.reason == b.reason
    });
    ClassIrMethodEvidence {
        name: method.name.clone(),
        span: method.span.clone(),
        straight_line_traced,
        branch_null_traced,
        observation_source: observation_source.into(),
        alias_events: exact_alias.map_or_else(Vec::new, |flow| flow.events.clone()),
        branch_events: exact_branch.map_or_else(Vec::new, |flow| flow.events.clone()),
        identity_observations,
        potential_escapes: local_escapes(risks, &method.span),
        analysis_blockers,
        executable_semantics: "unlowered_unverified".into(),
        native_ready: false,
    }
}

fn constructor_evidence(
    ctor: &crate::ClassIrConstructor,
    sites: &[ClassEscapeSite],
) -> ClassIrConstructorEvidence {
    ClassIrConstructorEvidence {
        name: ctor.name.clone(),
        span: ctor.span.clone(),
        potential_escapes: local_escapes(sites, &ctor.span),
        executable_semantics: "constructor_effects_unbound".into(),
        native_ready: false,
    }
}

#[must_use]
pub fn link_reference_class_ir_semantics(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
) -> ClassIrSemanticsReport {
    let skeleton: ClassIrReport = build_reference_class_ir(root, sources, requests);
    let mut report = ClassIrSemanticsReport {
        schema: CLASS_IR_SEMANTICS_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        blockers: skeleton.blockers.clone(),
        syntax_analyzed: skeleton.syntax_analyzed,
        declarations_catalogued: skeleton.declarations_catalogued,
        source_evidence_linked: false,
        executable_semantics_resolved: false,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    if !skeleton.declarations_catalogued {
        return report;
    }
    let escape = analyze_reference_escape_constraints(root, sources);
    if !escape.risk_sites_catalogued {
        report.blockers.extend(escape.blockers);
        return report;
    }
    let alias: ClassAliasReport = analyze_reference_aliases(root, sources);
    let null: ClassNullFlowReport = analyze_reference_null_flow(root, sources);
    let mut straight_index = BTreeMap::<MethodKey<'_>, &ClassAliasMethod>::new();
    let mut branch_index = BTreeMap::<MethodKey<'_>, &ClassNullFlowMethod>::new();
    for method in &alias.methods {
        let key = method_key(&method.file, &method.owner, &method.span);
        if straight_index.insert(key, method).is_some() {
            report.blockers.push(mismatch(
                &method.file,
                &method.span,
                "duplicate C5.5 method span; refusing ambiguous evidence link",
            ));
        }
    }
    for method in &null.methods {
        let key = method_key(&method.file, &method.owner, &method.span);
        if branch_index.insert(key, method).is_some() {
            report.blockers.push(mismatch(
                &method.file,
                &method.span,
                "duplicate C5.7 method span; refusing ambiguous evidence link",
            ));
        }
    }
    let risk_index = escape
        .classes
        .iter()
        .map(|c| ((c.file.as_str(), c.qualified_name.as_str()), c))
        .collect::<BTreeMap<_, _>>();

    let mut matched_straight = BTreeSet::<(String, String, u32, u32)>::new();
    let mut matched_branch = BTreeSet::<(String, String, u32, u32)>::new();
    for declaration in skeleton.classes {
        let key = (
            declaration.file.as_str(),
            declaration.qualified_name.as_str(),
        );
        let Some(risk_class) = risk_index.get(&key) else {
            report.blockers.push(mismatch(
                &declaration.file,
                &declaration.span,
                "C5.8 risk inventory has no matching class source location",
            ));
            continue;
        };
        if risk_class.span.start != declaration.span.start
            || risk_class.span.end != declaration.span.end
        {
            report.blockers.push(mismatch(
                &declaration.file,
                &declaration.span,
                "C5.8 risk and C5.11 class declaration span mismatch",
            ));
            continue;
        }
        let methods = declaration
            .methods
            .iter()
            .map(|method| {
                let key = method_key(&declaration.file, &declaration.qualified_name, &method.span);
                let owned_key = (
                    declaration.file.clone(),
                    declaration.qualified_name.clone(),
                    method.span.start,
                    method.span.end,
                );
                if straight_index.contains_key(&key) {
                    matched_straight.insert(owned_key.clone());
                }
                if branch_index.contains_key(&key) {
                    matched_branch.insert(owned_key);
                }
                method_evidence(
                    method,
                    (&declaration.file, &declaration.qualified_name),
                    &straight_index,
                    &branch_index,
                    &alias.blockers,
                    &null.blockers,
                    &risk_class.sites,
                )
            })
            .collect();
        let constructors = declaration
            .constructors
            .iter()
            .map(|c| constructor_evidence(c, &risk_class.sites))
            .collect();
        report.classes.push(ClassIrLinkedClass {
            methods,
            constructors,
            potential_escapes: risk_class.sites.clone(),
            declaration,
            native_ready: false,
        });
    }
    for (key, method) in &straight_index {
        if !matched_straight.contains(&(key.0.to_owned(), key.1.to_owned(), key.2, key.3)) {
            report.blockers.push(mismatch(
                &method.file,
                &method.span,
                "C5.5 trace does not match an exact C5.11 method declaration",
            ));
        }
    }
    for (key, method) in &branch_index {
        if !matched_branch.contains(&(key.0.to_owned(), key.1.to_owned(), key.2, key.3)) {
            report.blockers.push(mismatch(
                &method.file,
                &method.span,
                "C5.7 trace does not match an exact C5.11 method declaration",
            ));
        }
    }
    report.classes.sort_by(|a, b| {
        (&a.declaration.file, &a.declaration.qualified_name)
            .cmp(&(&b.declaration.file, &b.declaration.qualified_name))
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
    report.source_evidence_linked = report.declarations_catalogued
        && report.blockers.is_empty()
        && report.classes.len() == risk_index.len()
        && report.classes.iter().all(|class| {
            !class.native_ready
                && class.methods.len() == class.declaration.methods.len()
                && class.constructors.len() == class.declaration.constructors.len()
        });
    report
}
