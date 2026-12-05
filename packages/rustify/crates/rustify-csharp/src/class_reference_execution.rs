use crate::{
    ClassIrClass, ClassOwnershipRequest, CsharpSourceUnit, audit_reference_class_readiness,
    build_reference_class_ir,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::BTreeMap;

pub const CLASS_EXECUTION_DESIGN_SCHEMA: &str = "rustify/csharp-class-execution-design@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassExecutionTransition {
    pub code: String,
    pub trigger: String,
    pub precondition: String,
    pub state_change: String,
    pub observable: String,
    pub source_span: SourceSpan,
    pub evidence_status: String,
    pub implemented: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassExecutionDesignClass {
    pub file: String,
    pub qualified_name: String,
    pub span: SourceSpan,
    pub class_kind: String,
    pub state_domains: Vec<String>,
    pub transitions: Vec<ClassExecutionTransition>,
    pub unproven_semantic_domains: Vec<String>,
    pub source_contract_linked: bool,
    pub executable_semantics_resolved: bool,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassExecutionDesignReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassExecutionDesignClass>,
    pub blockers: Vec<Unsupported>,
    pub source_contracts_linked: bool,
    pub execution_contract_catalogued: bool,
    pub runtime_transitions_implemented: bool,
    pub ownership_resolved: bool,
    pub compiler_evidence_present: bool,
    pub clr_parity_evidence_present: bool,
    pub native_ready: bool,
}

fn transition(
    code: &str,
    trigger: &str,
    precondition: &str,
    state_change: &str,
    observable: &str,
    span: &SourceSpan,
) -> ClassExecutionTransition {
    ClassExecutionTransition {
        code: code.into(),
        trigger: trigger.into(),
        precondition: precondition.into(),
        state_change: state_change.into(),
        observable: observable.into(),
        source_span: span.clone(),
        evidence_status: "design_only_unverified".into(),
        implemented: false,
    }
}

fn mismatch(span: &SourceSpan, code: &str, reason: &str) -> Unsupported {
    Unsupported {
        span: span.clone(),
        construct: code.into(),
        reason: reason.into(),
    }
}

fn runtime_design(class: &ClassIrClass) -> Vec<ClassExecutionTransition> {
    let mut out = Vec::new();
    let span = &class.span;
    if class.class_kind == "clr_static_class" {
        out.push(transition(
            "static_type_init",
            "first qualifying static access",
            "exact CLR beforefieldinit and .cctor triggers resolved",
            "initialize static fields in declaration order, then invoke .cctor as required",
            "one-time initialization, recursion, failure and thread ordering preserved",
            span,
        ));
        return out;
    }

    out.push(transition(
        "newobj_arguments",
        "new C(expressions)",
        "selected constructor signature and overload resolved",
        "evaluate receiver-independent arguments in C# order without copying objects",
        "argument effects and exceptions occur before constructor body",
        span,
    ));
    out.push(transition(
        "type_initialization",
        "new or static access",
        "precise static constructor triggering conditions resolved",
        "initialize required static state once with CLR reentrancy/failure semantics",
        "static effects and TypeInitializationException observable in source order",
        span,
    ));
    out.push(transition(
        "allocate_identity",
        "newobj after successful argument evaluation",
        "runtime type known; allocation, escape and GC policies proven",
        "allocate fresh logical object identity with all hierarchy fields default-initialized",
        "ReferenceEquals(new C(), new C()) is false even for equal fields",
        span,
    ));
    out.push(transition(
        "constructor_chain", "instance construction",
        "this/base constructor targets and implicit constructor resolved",
        "run field initializers for each applicable class in textual order, with derived initializers preceding base-constructor bodies; execute constructor chain and bodies exactly once per call",
        "constructor side effects, virtual callbacks and exceptions preserve CLR order",
        span,
    ));
    out.push(transition(
        "object_initializer",
        "new C { Member = value }",
        "constructors completed; exact field/property binding resolved",
        "evaluate and assign initializer members in source order, invoking setters",
        "setter effects and exceptions occur after constructor completion",
        span,
    ));
    out.push(transition(
        "copy_reference_handle",
        "assignment, parameter pass, return",
        "reference/value distinction, alias and lifetime flow proven",
        "copy nullable object handle; never clone referenced object state",
        "all aliases observe subsequent writes to same object",
        span,
    ));
    out.push(transition(
        "reference_identity",
        "ReferenceEquals and reference comparisons",
        "operator overload and reference comparison distinguished",
        "compare null-or-identity handles; operator== may dispatch separately",
        "identity stable independent of physical address and GC relocation",
        span,
    ));
    out.push(transition(
        "null_dereference",
        "instance access through nullable handle",
        "receiver evaluation order and nullable flow known",
        "throw CLR-compatible NullReferenceException when required",
        "no downstream side effects after failing dereference",
        span,
    ));
    out.push(transition(
        "instance_call",
        "obj.Method(args)",
        "exact overload, receiver, dispatch kind and argument types bound",
        "evaluate receiver/arguments in C# order and invoke exact static or virtual target",
        "virtual dispatch during base constructor sees most-derived runtime type",
        span,
    ));
    out.push(transition(
        "object_lifetime",
        "roots, stores, returns and collection",
        "escape, cycle, weak/finalizer, threading and GC effects verified",
        "retain reachable identities and release only under proven lifecycle semantics",
        "live aliases stay valid; GC/finalizer/WeakReference effects not fabricated",
        span,
    ));
    out.push(transition(
        "exception_boundary",
        "initializer, constructor, getter, setter or method throws",
        "exception type, evaluation ordering, unwinding and finally effects resolved",
        "propagate exceptions without returning partially initialized success values",
        "observable error type, cleanup, and side-effect ordering preserved",
        span,
    ));

    for field in &class.fields {
        out.push(transition(
            "field_read_write",
            &format!("field {}", field.name),
            "declaring type, field access, readonly and precise value semantics bound",
            "read or write object slot (not a copied standalone Rust struct)",
            "writes visible through every alias; reads observe correct defaults",
            &field.span,
        ));
        if field.initializer.is_some() {
            out.push(transition(
                "field_initializer",
                &format!("initializer {}", field.name),
                "applicable constructor and field textual order known",
                "evaluate initializer with CLR constructor-chain ordering",
                "initializer effects precede relevant base constructor body",
                &field.span,
            ));
        }
    }
    for ctor in &class.constructors {
        out.push(transition(
            "constructor_body",
            &format!("constructor {} at {}", ctor.name, ctor.span.start),
            "parameter binding, this/base initializer and body effects resolved",
            "execute exactly selected constructor path without duplicate field initialization",
            "new-object identity and exception/effect trace match source",
            &ctor.span,
        ));
    }
    for method in &class.methods {
        out.push(transition(
            "method_body",
            &format!("method {} at {}", method.name, method.span.start),
            "receiver, overload, modifiers and body lowered",
            "execute method with alias-visible field state and CLR dispatch",
            "return, mutation and exception effects preserved",
            &method.span,
        ));
    }
    for property in &class.properties {
        out.push(transition(
            "property_accessor",
            &format!("property {}", property.name),
            "getter/setter/indexer binding and effects resolved",
            "invoke accessor as a call, never silently substitute field access",
            "accessor side effects and exceptions preserved",
            &property.span,
        ));
    }
    for base in &class.base_types {
        out.push(transition(
            "base_type_dispatch",
            &format!("base {}", base.spelling),
            "base/interface binding, override slots and constructor chain proven",
            "dispatch by runtime type; preserve base calls and early virtual callbacks",
            "overridden member may observe default-initialized derived fields",
            &base.span,
        ));
    }
    out
}

#[must_use]
pub fn design_reference_class_execution(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
) -> ClassExecutionDesignReport {
    let ir = build_reference_class_ir(root, sources, requests);
    let gate = audit_reference_class_readiness(root, sources, requests);
    let mut report = ClassExecutionDesignReport {
        schema: CLASS_EXECUTION_DESIGN_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        blockers: ir.blockers.clone(),
        source_contracts_linked: false,
        execution_contract_catalogued: false,
        runtime_transitions_implemented: false,
        ownership_resolved: false,
        compiler_evidence_present: false,
        clr_parity_evidence_present: false,
        native_ready: false,
    };
    report.blockers.extend(gate.blockers.clone());
    if !ir.declarations_catalogued || !gate.research_gate_catalogued || !report.blockers.is_empty()
    {
        return report;
    }
    let by_class = gate
        .classes
        .iter()
        .map(|class| ((class.file.as_str(), class.qualified_name.as_str()), class))
        .collect::<BTreeMap<_, _>>();
    for class in &ir.classes {
        let key = (class.file.as_str(), class.qualified_name.as_str());
        let Some(decision) = by_class.get(&key) else {
            report.blockers.push(mismatch(
                &class.span,
                "execution_design_class_missing",
                "C5.11 class has no exact C5.20 readiness counterpart",
            ));
            continue;
        };
        if class.span.start != decision.span.start
            || class.span.end != decision.span.end
            || class.class_kind != decision.class_kind
            || class.unproven_contract_domains != decision.unproven_semantic_domains
            || !decision.source_catalogues_linked
            || decision.native_ready
        {
            report.blockers.push(mismatch(
                &class.span,
                "execution_design_contract_mismatch",
                "C5.11 and C5.20 declaration, type or proof obligations differ",
            ));
            continue;
        }
        let state_domains = if class.class_kind == "clr_static_class" {
            vec!["static_fields".into(), "type_initialization_state".into()]
        } else {
            vec![
                "heap_object_identity".into(),
                "nullable_reference_handles".into(),
                "instance_field_slots".into(),
                "static_type_state".into(),
                "constructor_frames".into(),
                "dispatch_table".into(),
                "exception_flow".into(),
                "gc_reachability".into(),
            ]
        };
        report.classes.push(ClassExecutionDesignClass {
            file: class.file.clone(),
            qualified_name: class.qualified_name.clone(),
            span: class.span.clone(),
            class_kind: class.class_kind.clone(),
            state_domains,
            transitions: runtime_design(class),
            unproven_semantic_domains: class.unproven_contract_domains.clone(),
            source_contract_linked: true,
            executable_semantics_resolved: false,
            native_ready: false,
        });
    }
    if report.classes.len() != ir.classes.len() || report.classes.len() != gate.classes.len() {
        report.blockers.push(mismatch(
            &SourceSpan {
                file: root.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            "execution_design_inventory_incomplete",
            "class count differs across C5.11, C5.20 and C5.21",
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
    report.blockers.dedup_by(|a, b| {
        a.span.file == b.span.file
            && a.span.start == b.span.start
            && a.span.end == b.span.end
            && a.construct == b.construct
            && a.reason == b.reason
    });
    report.source_contracts_linked = report.blockers.is_empty()
        && !report.classes.is_empty()
        && report
            .classes
            .iter()
            .all(|class| class.source_contract_linked);
    report.execution_contract_catalogued = report.source_contracts_linked
        && report.classes.iter().all(|class| {
            !class.transitions.is_empty()
                && class.transitions.iter().all(|rule| {
                    rule.evidence_status == "design_only_unverified" && !rule.implemented
                })
                && !class.native_ready
        });
    report
}
