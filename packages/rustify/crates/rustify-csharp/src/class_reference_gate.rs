use crate::{
    ClassOwnershipRequest, ClassReferenceClassOps, ClassReferenceMethodOps, ClassReferenceOp,
    ClassReferenceOpsReport, CsharpSourceUnit, catalogue_reference_operations,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const CLASS_REFERENCE_GATE_SCHEMA: &str = "rustify/csharp-reference-operation-gate@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceGateFinding {
    pub code: String,
    pub reason: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceGateDecision {
    pub file: String,
    pub qualified_name: String,
    pub span: SourceSpan,
    pub source_replay_matches: bool,
    pub structural_invariants_valid: bool,
    pub operation_count: usize,
    pub unresolved_effect_count: usize,
    pub potential_escape_count: usize,
    pub unproven_contract_domains: Vec<String>,
    pub findings: Vec<ClassReferenceGateFinding>,
    pub disposition: String,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceGateReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassReferenceGateDecision>,
    pub blockers: Vec<Unsupported>,
    pub source_replayed: bool,
    pub source_ops_catalogued: bool,
    pub source_integrity_valid: bool,
    pub ownership_resolved: bool,
    pub executable_semantics_resolved: bool,
    pub gate_passed: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

fn finding(code: &str, reason: impl Into<String>, at: &SourceSpan) -> ClassReferenceGateFinding {
    ClassReferenceGateFinding {
        code: code.into(),
        reason: reason.into(),
        span: at.clone(),
    }
}

fn global_blocker(root: &str, code: &str, reason: &str) -> Unsupported {
    Unsupported {
        span: SourceSpan {
            file: root.into(),
            start: 0,
            end: 0,
            line: 1,
            column: 1,
        },
        construct: code.into(),
        reason: reason.into(),
    }
}

fn source_span_is_valid(span: &SourceSpan, source: &CsharpSourceUnit) -> bool {
    let start = span.start as usize;
    let end = span.end as usize;
    span.file == source.path
        && start < end
        && end <= source.content.len()
        && source.content.is_char_boundary(start)
        && source.content.is_char_boundary(end)
        && span.line > 0
        && span.column > 0
}

fn inside(inner: &SourceSpan, outer: &SourceSpan) -> bool {
    inner.file == outer.file && inner.start >= outer.start && inner.end <= outer.end
}

fn ops_sorted(ops: &[ClassReferenceOp]) -> bool {
    ops.windows(2).all(|pair| {
        (pair[0].span().start, pair[0].span().end) <= (pair[1].span().start, pair[1].span().end)
    })
}

fn check_operation(
    operation: &ClassReferenceOp,
    owner: &SourceSpan,
    source: Option<&CsharpSourceUnit>,
    findings: &mut Vec<ClassReferenceGateFinding>,
) {
    let span = operation.span();
    if !source.is_some_and(|unit| source_span_is_valid(span, unit)) || !inside(span, owner) {
        findings.push(finding(
            "operation_span_outside_scope",
            format!(
                "symbolic {} has no valid UTF-8 source span inside its declaration",
                operation.kind_name()
            ),
            span,
        ));
    }
    match operation {
        ClassReferenceOp::CopyHandle {
            slot,
            from_slot,
            declared_class,
            ..
        } if slot.is_empty() || from_slot.is_empty() || declared_class.is_empty() => {
            findings.push(finding(
                "invalid_handle_copy",
                "handle-copy source, destination and class must be explicit",
                span,
            ));
        }
        ClassReferenceOp::NewHandleCandidate {
            slot,
            declared_class,
            ..
        } if slot.is_empty() || declared_class.is_empty() => {
            findings.push(finding(
                "invalid_creation_candidate",
                "new-handle evidence needs a source slot and declared class",
                span,
            ));
        }
        ClassReferenceOp::IdentityPredicate {
            predicate,
            symbolic_result,
            ..
        } if !matches!(
            predicate.as_str(),
            "object_reference_equals" | "is_null_pattern"
        ) || !matches!(
            symbolic_result.as_str(),
            "unknown" | "definitely_true" | "definitely_false"
        ) =>
        {
            findings.push(finding(
                "unsupported_identity_claim",
                "identity checks may contain only a bounded symbolic observation",
                span,
            ));
        }
        ClassReferenceOp::NullFlowState { phase, .. }
            if !matches!(
                phase.as_str(),
                "guard_true" | "guard_false" | "join" | "local" | "assignment"
            ) =>
        {
            findings.push(finding(
                "unrecognized_null_flow_phase",
                "unknown branch phase is not a proof or executable instruction",
                span,
            ));
        }
        ClassReferenceOp::PotentialEscape { evidence_level, .. } if evidence_level.is_empty() => {
            findings.push(finding(
                "escape_missing_evidence_level",
                "potential effects must retain their source evidence level",
                span,
            ));
        }
        ClassReferenceOp::UnresolvedEffect {
            construct, reason, ..
        } if construct.is_empty() || reason.is_empty() => {
            findings.push(finding(
                "incomplete_unknown_effect",
                "unresolved effects require a reason and source construct",
                span,
            ));
        }
        _ => {}
    }
}

fn check_method(
    method: &ClassReferenceMethodOps,
    owner: &ClassReferenceClassOps,
    source: Option<&CsharpSourceUnit>,
    findings: &mut Vec<ClassReferenceGateFinding>,
) {
    if !source.is_some_and(|unit| source_span_is_valid(&method.span, unit))
        || !inside(&method.span, &owner.declaration.span)
    {
        findings.push(finding(
            "method_span_outside_class",
            "method must lie within exactly one class declaration",
            &method.span,
        ));
    }
    if method.native_ready {
        findings.push(finding(
            "forged_method_readiness",
            "source-only method cannot assert native readiness",
            &method.span,
        ));
    }
    if !matches!(
        method.source_trace.as_str(),
        "straight_line" | "branch_flow" | "unresolved"
    ) {
        findings.push(finding(
            "invalid_trace_kind",
            "only C5.12 full-method trace categories are accepted",
            &method.span,
        ));
    }
    if method.source_trace == "unresolved"
        && !method
            .operations
            .iter()
            .any(|op| matches!(op, ClassReferenceOp::UnresolvedEffect { .. }))
    {
        findings.push(finding(
            "untraced_method_missing_unknown",
            "missing full-method trace must retain an unresolved effect",
            &method.span,
        ));
    }
    if method.has_unresolved_effects
        != method
            .operations
            .iter()
            .any(ClassReferenceOp::blocks_lowering)
    {
        findings.push(finding(
            "unresolved_flag_mismatch",
            "unresolved flag must reflect actual potential/unknown effect nodes",
            &method.span,
        ));
    }
    if !ops_sorted(&method.operations) {
        findings.push(finding(
            "out_of_order_method_operations",
            "symbolic operations must preserve source-order positions",
            &method.span,
        ));
    }
    for op in &method.operations {
        check_operation(op, &method.span, source, findings);
    }
}

fn check_class(
    class: &ClassReferenceClassOps,
    source: Option<&CsharpSourceUnit>,
) -> Vec<ClassReferenceGateFinding> {
    let mut findings = Vec::new();
    let decl = &class.declaration;
    if !source.is_some_and(|unit| source_span_is_valid(&decl.span, unit))
        || decl.file != decl.span.file
    {
        findings.push(finding(
            "class_span_invalid",
            "class declaration must have a valid source-file span",
            &decl.span,
        ));
    }
    if class.native_ready || decl.native_ready {
        findings.push(finding(
            "forged_class_readiness",
            "C# class IR has no native emitter or CLR proof",
            &decl.span,
        ));
    }
    if decl.unproven_contract_domains.is_empty() {
        findings.push(finding(
            "missing_semantic_obligations",
            "a class cannot drop the C5.10 unproven obligation domains",
            &decl.span,
        ));
    }
    if class.methods.len() != decl.methods.len()
        || class.constructors.len() != decl.constructors.len()
    {
        findings.push(finding(
            "member_inventory_mismatch",
            "typed method/constructor inventory cannot be omitted",
            &decl.span,
        ));
    }
    let mut declared_methods = BTreeMap::new();
    for method in &decl.methods {
        let key = (method.span.start, method.span.end);
        if declared_methods.insert(key, method.name.as_str()).is_some() {
            findings.push(finding(
                "duplicate_method_span",
                "two method declarations cannot claim one source span",
                &method.span,
            ));
        }
    }
    let mut linked_methods = BTreeSet::new();
    for method in &class.methods {
        let key = (method.span.start, method.span.end);
        if !linked_methods.insert(key) || declared_methods.get(&key) != Some(&method.name.as_str())
        {
            findings.push(finding(
                "method_identity_mismatch",
                "linked methods must match exact source spans and names",
                &method.span,
            ));
        }
        check_method(method, class, source, &mut findings);
    }
    let mut declared_ctors = BTreeMap::new();
    for ctor in &decl.constructors {
        let key = (ctor.span.start, ctor.span.end);
        if declared_ctors.insert(key, ctor.name.as_str()).is_some() {
            findings.push(finding(
                "duplicate_constructor_span",
                "constructor identities require separate source spans",
                &ctor.span,
            ));
        }
    }
    let mut linked_ctors = BTreeSet::new();
    for ctor in &class.constructors {
        let key = (ctor.span.start, ctor.span.end);
        if !linked_ctors.insert(key) || declared_ctors.get(&key) != Some(&ctor.name.as_str()) {
            findings.push(finding(
                "constructor_identity_mismatch",
                "linked constructor does not match its C5.11 declaration",
                &ctor.span,
            ));
        }
        if ctor.native_ready
            || !source.is_some_and(|unit| source_span_is_valid(&ctor.span, unit))
            || !inside(&ctor.span, &decl.span)
        {
            findings.push(finding(
                "constructor_state_invalid",
                "constructor has invalid source location or forged readiness",
                &ctor.span,
            ));
        }
        if !ctor.operations.iter().any(|op| {
            matches!(
                op, ClassReferenceOp::UnresolvedEffect { construct, .. }
                    if construct == "constructor_execution"
            )
        }) {
            findings.push(finding(
                "constructor_effects_omitted",
                "constructor effects cannot be considered classified",
                &ctor.span,
            ));
        }
        if !ops_sorted(&ctor.operations) {
            findings.push(finding(
                "out_of_order_constructor_operations",
                "constructor operations must retain source-order positions",
                &ctor.span,
            ));
        }
        for op in &ctor.operations {
            check_operation(op, &ctor.span, source, &mut findings);
        }
    }
    if decl.implicit_constructor == "implicit_default_semantics_unresolved"
        && !class.class_scope_operations.iter().any(|op| {
            matches!(
                op, ClassReferenceOp::UnresolvedEffect { construct, .. }
                    if construct == "implicit_default_constructor"
            )
        })
    {
        findings.push(finding(
            "implicit_constructor_effects_omitted",
            "implicit CLR constructor remains unresolved",
            &decl.span,
        ));
    }
    if !ops_sorted(&class.class_scope_operations) {
        findings.push(finding(
            "out_of_order_class_operations",
            "class-scope operations must retain source-order positions",
            &decl.span,
        ));
    }
    for op in &class.class_scope_operations {
        check_operation(op, &decl.span, source, &mut findings);
    }
    findings
}

fn same_json<T: Serialize>(a: &T, b: &T) -> bool {
    match (serde_json::to_value(a), serde_json::to_value(b)) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

fn evaluate(
    root: &str,
    sources: &[CsharpSourceUnit],
    candidate: &ClassReferenceOpsReport,
    expected: &ClassReferenceOpsReport,
) -> ClassReferenceGateReport {
    let mut report = ClassReferenceGateReport {
        schema: CLASS_REFERENCE_GATE_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        blockers: expected.blockers.clone(),
        source_replayed: true,
        source_ops_catalogued: expected.source_ops_catalogued,
        source_integrity_valid: false,
        ownership_resolved: false,
        executable_semantics_resolved: false,
        gate_passed: false,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    if !expected.source_ops_catalogued {
        report.blockers.push(global_blocker(
            root,
            "source_operation_catalogue_incomplete",
            "the source inventory was not complete; no operation gate review is possible",
        ));
        return report;
    }
    if !same_json(candidate, expected) {
        report.blockers.push(global_blocker(
            root,
            "candidate_report_replay_mismatch",
            "candidate report differs from canonical C5.13 source analysis",
        ));
    }
    if candidate.schema != expected.schema || candidate.root != expected.root {
        report.blockers.push(global_blocker(
            root,
            "source_report_identity_mismatch",
            "schema/root do not match the independently replayed source inventory",
        ));
    }
    if !candidate.source_ops_catalogued
        || !candidate.syntax_analyzed
        || !candidate.declarations_catalogued
        || candidate.ownership_resolved
        || candidate.executable_semantics_resolved
        || candidate.native_ready
        || candidate.native_compiler_checked
        || candidate.verified_against_original
    {
        report.blockers.push(global_blocker(
            root,
            "forged_source_report_status",
            "source report completion/verification flags are incompatible with C5.13",
        ));
    }
    let mut source_index = BTreeMap::new();
    for source in sources {
        if source_index.insert(source.path.as_str(), source).is_some() {
            report.blockers.push(global_blocker(
                root,
                "duplicate_source_unit",
                "source paths must be unique before independent operation replay",
            ));
        }
    }
    let mut candidate_index = BTreeMap::new();
    for class in &candidate.classes {
        let key = (
            class.declaration.file.as_str(),
            class.declaration.qualified_name.as_str(),
        );
        if candidate_index.insert(key, class).is_some() {
            report.blockers.push(global_blocker(
                root,
                "duplicate_candidate_class",
                "a repeated class cannot replace previous symbolic operations",
            ));
        }
    }
    if candidate.classes.len() != expected.classes.len() {
        report.blockers.push(global_blocker(
            root,
            "class_inventory_count_mismatch",
            "candidate class count differs from independently regenerated C5.13",
        ));
    }
    let mut seen_expected = BTreeSet::new();
    for canonical in &expected.classes {
        let file = canonical.declaration.file.as_str();
        let qualified_name = canonical.declaration.qualified_name.as_str();
        let key = (file, qualified_name);
        seen_expected.insert(key);
        let matched = candidate_index.get(&key).copied();
        let mut findings = if let Some(value) = matched {
            check_class(value, source_index.get(file).copied())
        } else {
            vec![finding(
                "missing_class_operations",
                "the source has a class with no matching candidate operations",
                &canonical.declaration.span,
            )]
        };
        let source_replay_matches = matched.is_some_and(|value| same_json(value, canonical));
        if !source_replay_matches {
            findings.push(finding(
                "source_replay_mismatch",
                "typed declaration, operation evidence or status differs from independent replay",
                &canonical.declaration.span,
            ));
        }
        findings.sort_by(|a, b| {
            (a.span.start, a.span.end, &a.code, &a.reason).cmp(&(
                b.span.start,
                b.span.end,
                &b.code,
                &b.reason,
            ))
        });
        let structural_invariants_valid = findings.is_empty();
        let ops = canonical
            .class_scope_operations
            .iter()
            .chain(canonical.methods.iter().flat_map(|m| m.operations.iter()))
            .chain(
                canonical
                    .constructors
                    .iter()
                    .flat_map(|c| c.operations.iter()),
            );
        let mut operation_count = 0;
        let mut unresolved_effect_count = 0;
        let mut potential_escape_count = 0;
        for op in ops {
            operation_count += 1;
            match op {
                ClassReferenceOp::UnresolvedEffect { .. } => unresolved_effect_count += 1,
                ClassReferenceOp::PotentialEscape { .. } => potential_escape_count += 1,
                _ => {}
            }
        }
        report.classes.push(ClassReferenceGateDecision {
            file: file.into(),
            qualified_name: qualified_name.into(),
            span: canonical.declaration.span.clone(),
            source_replay_matches,
            structural_invariants_valid,
            operation_count,
            unresolved_effect_count,
            potential_escape_count,
            unproven_contract_domains: canonical.declaration.unproven_contract_domains.clone(),
            findings,
            disposition: "blocked".into(),
            native_ready: false,
        });
    }
    for key in candidate_index.keys() {
        if !seen_expected.contains(key) {
            report.blockers.push(global_blocker(
                root,
                "unexpected_candidate_class",
                "candidate contains a class absent from independent source replay",
            ));
        }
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
    report.source_integrity_valid = report.blockers.is_empty()
        && report.classes.len() == expected.classes.len()
        && report.classes.iter().all(|c| {
            c.source_replay_matches
                && c.structural_invariants_valid
                && !c.unproven_contract_domains.is_empty()
                && !c.native_ready
        });
    report
}

#[must_use]
pub fn validate_reference_operations_against_sources(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
    candidate: &ClassReferenceOpsReport,
) -> ClassReferenceGateReport {
    let expected = catalogue_reference_operations(root, sources, requests);
    evaluate(root, sources, candidate, &expected)
}

#[must_use]
pub fn audit_reference_operations(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
) -> ClassReferenceGateReport {
    let expected = catalogue_reference_operations(root, sources, requests);
    evaluate(root, sources, &expected, &expected)
}
