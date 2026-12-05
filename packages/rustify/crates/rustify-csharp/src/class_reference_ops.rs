use crate::{
    ClassAliasEvent, ClassEscapeSite, ClassIdentityObservation, ClassIrClass,
    ClassIrMethodEvidence, ClassIrSemanticsReport, ClassNullFlowEvent, ClassOwnershipRequest,
    CsharpSourceUnit, link_reference_class_ir_semantics,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;

pub const CLASS_REFERENCE_OPS_SCHEMA: &str = "rustify/csharp-reference-ops@1";

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ClassReferenceOp {
    ParameterHandle {
        slot: String,
        declared_class: String,
        nullability: String,
        provenance: Option<String>,
        span: SourceSpan,
    },
    CopyHandle {
        slot: String,
        from_slot: String,
        declared_class: String,
        nullability: String,
        provenance: Option<String>,
        span: SourceSpan,
    },
    NewHandleCandidate {
        slot: String,
        declared_class: String,
        symbolic_site: Option<String>,
        span: SourceSpan,
    },
    NullHandle {
        slot: String,
        declared_class: String,
        span: SourceSpan,
    },
    ReturnHandle {
        from_slot: Option<String>,
        declared_class: String,
        nullability: String,
        provenance: Option<String>,
        span: SourceSpan,
    },
    NullFlowState {
        phase: String,
        branch: String,
        slot: String,
        nullability: String,
        provenance: Option<String>,
        span: SourceSpan,
    },
    IdentityPredicate {
        predicate: String,
        left: String,
        right: Option<String>,
        symbolic_result: String,
        reason: String,
        span: SourceSpan,
    },
    PotentialEscape {
        site_kind: String,
        member: String,
        expression: String,
        evidence_level: String,
        span: SourceSpan,
    },
    UnresolvedEffect {
        construct: String,
        reason: String,
        span: SourceSpan,
    },
}

impl ClassReferenceOp {
    #[must_use]
    pub fn span(&self) -> &SourceSpan {
        match self {
            Self::ParameterHandle { span, .. }
            | Self::CopyHandle { span, .. }
            | Self::NewHandleCandidate { span, .. }
            | Self::NullHandle { span, .. }
            | Self::ReturnHandle { span, .. }
            | Self::NullFlowState { span, .. }
            | Self::IdentityPredicate { span, .. }
            | Self::PotentialEscape { span, .. }
            | Self::UnresolvedEffect { span, .. } => span,
        }
    }

    #[must_use]
    pub fn kind_name(&self) -> &'static str {
        match self {
            Self::ParameterHandle { .. } => "parameter_handle",
            Self::CopyHandle { .. } => "copy_handle",
            Self::NewHandleCandidate { .. } => "new_handle_candidate",
            Self::NullHandle { .. } => "null_handle",
            Self::ReturnHandle { .. } => "return_handle",
            Self::NullFlowState { .. } => "null_flow_state",
            Self::IdentityPredicate { .. } => "identity_predicate",
            Self::PotentialEscape { .. } => "potential_escape",
            Self::UnresolvedEffect { .. } => "unresolved_effect",
        }
    }

    #[must_use]
    pub fn blocks_lowering(&self) -> bool {
        matches!(
            self,
            Self::PotentialEscape { .. } | Self::UnresolvedEffect { .. }
        )
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceMethodOps {
    pub name: String,
    pub span: SourceSpan,
    pub source_trace: String,
    pub operations: Vec<ClassReferenceOp>,
    pub has_unresolved_effects: bool,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceConstructorOps {
    pub name: String,
    pub span: SourceSpan,
    pub operations: Vec<ClassReferenceOp>,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceClassOps {
    pub declaration: ClassIrClass,
    pub methods: Vec<ClassReferenceMethodOps>,
    pub constructors: Vec<ClassReferenceConstructorOps>,
    pub class_scope_operations: Vec<ClassReferenceOp>,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassReferenceOpsReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassReferenceClassOps>,
    pub blockers: Vec<Unsupported>,
    pub syntax_analyzed: bool,
    pub declarations_catalogued: bool,
    pub source_ops_catalogued: bool,
    pub ownership_resolved: bool,
    pub executable_semantics_resolved: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

fn unbound(
    construct: impl Into<String>,
    reason: impl Into<String>,
    span: &SourceSpan,
) -> ClassReferenceOp {
    ClassReferenceOp::UnresolvedEffect {
        construct: construct.into(),
        reason: reason.into(),
        span: span.clone(),
    }
}

fn alias_op(event: &ClassAliasEvent) -> ClassReferenceOp {
    let span = event.span.clone();
    match event.kind.as_str() {
        "parameter" => ClassReferenceOp::ParameterHandle {
            slot: event.slot.clone(),
            declared_class: event.declared_class.clone(),
            nullability: event.nullability.clone(),
            provenance: event.provenance.clone(),
            span,
        },
        "alias" => match &event.from_slot {
            Some(from_slot) => ClassReferenceOp::CopyHandle {
                slot: event.slot.clone(),
                from_slot: from_slot.clone(),
                declared_class: event.declared_class.clone(),
                nullability: event.nullability.clone(),
                provenance: event.provenance.clone(),
                span,
            },
            None => unbound(
                "alias_without_source",
                "C5.5 alias was missing the source slot; no guessed handle copy",
                &span,
            ),
        },
        "new" => ClassReferenceOp::NewHandleCandidate {
            slot: event.slot.clone(),
            declared_class: event.declared_class.clone(),
            symbolic_site: event.provenance.clone(),
            span,
        },
        "null" => ClassReferenceOp::NullHandle {
            slot: event.slot.clone(),
            declared_class: event.declared_class.clone(),
            span,
        },
        "return_escape" => ClassReferenceOp::ReturnHandle {
            from_slot: event.from_slot.clone(),
            declared_class: event.declared_class.clone(),
            nullability: event.nullability.clone(),
            provenance: event.provenance.clone(),
            span,
        },
        unknown => unbound(
            format!("unknown_c5_5_event:{unknown}"),
            "unrecognized alias trace event cannot become a semantic instruction",
            &span,
        ),
    }
}

fn branch_op(event: &ClassNullFlowEvent) -> ClassReferenceOp {
    let span = event.span.clone();
    match event.kind.as_str() {
        "guard_true" | "guard_false" | "join" | "local" | "assignment" => {
            ClassReferenceOp::NullFlowState {
                phase: event.kind.clone(),
                branch: event.branch.clone(),
                slot: event.slot.clone(),
                nullability: event.nullability.clone(),
                provenance: event.provenance.clone(),
                span,
            }
        }
        unknown => unbound(
            format!("unknown_c5_7_event:{unknown}"),
            "unrecognized null-flow event cannot become a semantic instruction",
            &span,
        ),
    }
}

fn identity_op(obs: &ClassIdentityObservation) -> ClassReferenceOp {
    let span = obs.span.clone();
    match obs.kind.as_str() {
        "object_reference_equals" | "is_null_pattern" => ClassReferenceOp::IdentityPredicate {
            predicate: obs.kind.clone(),
            left: obs.left.clone(),
            right: obs.right.clone(),
            symbolic_result: obs.result.clone(),
            reason: obs.reason.clone(),
            span,
        },
        unknown => unbound(
            format!("unknown_identity_predicate:{unknown}"),
            "identity observation has no supported source predicate operation",
            &span,
        ),
    }
}

fn escape_op(site: &ClassEscapeSite) -> ClassReferenceOp {
    ClassReferenceOp::PotentialEscape {
        site_kind: site.kind.clone(),
        member: site.member.clone(),
        expression: site.expression.clone(),
        evidence_level: site.evidence_level.clone(),
        span: site.span.clone(),
    }
}

fn sorted(operations: &mut [ClassReferenceOp]) {
    operations.sort_by(|a, b| {
        (&a.span().file, a.span().start, a.span().end).cmp(&(
            &b.span().file,
            b.span().start,
            b.span().end,
        ))
    });
}

fn within(inner: &SourceSpan, outer: &SourceSpan) -> bool {
    inner.file == outer.file && inner.start >= outer.start && inner.end <= outer.end
}

fn method_ops(source: &ClassIrMethodEvidence) -> ClassReferenceMethodOps {
    let mut operations = Vec::new();
    let trace = if source.straight_line_traced {
        for event in &source.alias_events {
            operations.push(alias_op(event));
        }
        "straight_line"
    } else if source.branch_null_traced {
        for event in &source.branch_events {
            operations.push(branch_op(event));
        }
        "branch_flow"
    } else {
        operations.push(unbound(
            "untraced_method",
            "C5.5/C5.7 could not model the complete method; effects remain opaque",
            &source.span,
        ));
        "unresolved"
    };
    for observation in &source.identity_observations {
        operations.push(identity_op(observation));
    }
    for site in &source.potential_escapes {
        operations.push(escape_op(site));
    }
    for failure in &source.analysis_blockers {
        operations.push(unbound(
            format!("analysis_blocker:{}", failure.construct),
            &failure.reason,
            &failure.span,
        ));
    }
    if source.executable_semantics != "unlowered_unverified" {
        operations.push(unbound(
            "unrecognized_execution_state",
            "C5.12 method must be unlowered; unexpected status is not a proof",
            &source.span,
        ));
    }
    sorted(&mut operations);
    let has_unresolved_effects = operations.iter().any(ClassReferenceOp::blocks_lowering)
        || source.executable_semantics != "unlowered_unverified";
    ClassReferenceMethodOps {
        name: source.name.clone(),
        span: source.span.clone(),
        source_trace: trace.into(),
        operations,
        has_unresolved_effects,
        native_ready: false,
    }
}

fn constructor_ops(source: &crate::ClassIrConstructorEvidence) -> ClassReferenceConstructorOps {
    let mut operations = vec![unbound(
        "constructor_execution",
        "constructor evaluation order, field initialization and this/base effects are unbound",
        &source.span,
    )];
    for site in &source.potential_escapes {
        operations.push(escape_op(site));
    }
    sorted(&mut operations);
    ClassReferenceConstructorOps {
        name: source.name.clone(),
        span: source.span.clone(),
        operations,
        native_ready: false,
    }
}

fn class_ops(source: crate::ClassIrLinkedClass) -> ClassReferenceClassOps {
    let methods = source.methods.iter().map(method_ops).collect();
    let constructors = source.constructors.iter().map(constructor_ops).collect();
    let mut class_scope_operations = Vec::new();
    for site in &source.potential_escapes {
        let assigned_to_member = source.methods.iter().any(|m| within(&site.span, &m.span))
            || source
                .constructors
                .iter()
                .any(|c| within(&site.span, &c.span));
        if !assigned_to_member {
            class_scope_operations.push(escape_op(site));
        }
    }
    for field in &source.declaration.fields {
        if let Some(initializer) = &field.initializer {
            class_scope_operations.push(unbound(
                format!("field_initializer:{}", field.name),
                "field initializer is opaque and may have CLR execution effects",
                &initializer.span,
            ));
        }
    }
    for property in &source.declaration.properties {
        class_scope_operations.push(unbound(
            format!("property_accessors:{}", property.name),
            "getter/setter dispatch, backing field and effects have not been modeled",
            &property.implementation.span,
        ));
    }
    if source.declaration.implicit_constructor == "implicit_default_semantics_unresolved" {
        class_scope_operations.push(unbound(
            "implicit_default_constructor",
            "the default CLR constructor and initialization sequence are unproven",
            &source.declaration.span,
        ));
    }
    sorted(&mut class_scope_operations);
    ClassReferenceClassOps {
        declaration: source.declaration,
        methods,
        constructors,
        class_scope_operations,
        native_ready: false,
    }
}

#[must_use]
pub fn catalogue_reference_operations(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
) -> ClassReferenceOpsReport {
    let linked: ClassIrSemanticsReport = link_reference_class_ir_semantics(root, sources, requests);
    let mut report = ClassReferenceOpsReport {
        schema: CLASS_REFERENCE_OPS_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        blockers: linked.blockers,
        syntax_analyzed: linked.syntax_analyzed,
        declarations_catalogued: linked.declarations_catalogued,
        source_ops_catalogued: false,
        ownership_resolved: false,
        executable_semantics_resolved: false,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    if !linked.source_evidence_linked || !report.blockers.is_empty() {
        return report;
    }
    let expected_classes = linked.classes.len();
    report.classes = linked.classes.into_iter().map(class_ops).collect();
    report.classes.sort_by(|a, b| {
        (&a.declaration.file, &a.declaration.qualified_name)
            .cmp(&(&b.declaration.file, &b.declaration.qualified_name))
    });
    report.source_ops_catalogued = report.declarations_catalogued
        && report.blockers.is_empty()
        && report.classes.len() == expected_classes
        && report.classes.iter().all(|c| {
            !c.native_ready
                && c.methods.len() == c.declaration.methods.len()
                && c.constructors.len() == c.declaration.constructors.len()
                && c.methods.iter().all(|m| !m.native_ready)
        });
    report
}
