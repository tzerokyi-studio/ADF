use crate::{
    ClassOwnershipRequest, CsharpSourceUnit, VmCommand, audit_reference_class_readiness,
    build_paired_class_harness,
};
use serde::Serialize;
use std::collections::BTreeSet;

pub const CLASS_DIFFERENTIAL_PREFLIGHT_SCHEMA: &str =
    "rustify/csharp-class-differential-preflight@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassDifferentialObligation {
    pub code: String,
    pub evidence: String,
    pub status: String,
    pub instruction: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassDifferentialPreflight {
    pub schema: &'static str,
    pub case_id: String,
    pub bounded_source_linked: bool,
    pub paired_harness_authored: bool,
    pub source_fingerprint: Option<String>,
    pub obligations: Vec<ClassDifferentialObligation>,
    pub source_blockers: Vec<String>,
    pub original_executed: bool,
    pub native_compiled: bool,
    pub original_native_diff_observed: bool,
    pub c520_class_readiness_granted: bool,
    pub production_class_emission_allowed: bool,
}

fn obligation(
    code: &str,
    evidence: &str,
    status: &str,
    instruction: &str,
) -> ClassDifferentialObligation {
    ClassDifferentialObligation {
        code: code.into(),
        evidence: evidence.into(),
        status: status.into(),
        instruction: instruction.into(),
    }
}

fn script_coverage(commands: &[VmCommand]) -> BTreeSet<&'static str> {
    let mut found = BTreeSet::new();
    let allocations = commands
        .iter()
        .filter(|c| matches!(c, VmCommand::New { .. } | VmCommand::NewInitialized { .. }))
        .count();
    for command in commands {
        match command {
            VmCommand::New { .. } => {
                found.insert("constructor_creation");
            }
            VmCommand::NewInitialized { .. } => {
                found.insert("constructor_creation");
                found.insert("object_initializer");
            }
            VmCommand::Alias { .. } => {
                found.insert("alias_copy");
            }
            VmCommand::ReferenceEquals { .. } => {
                found.insert("reference_identity");
            }
            VmCommand::ReadField { .. } => {
                found.insert("field_read");
            }
            VmCommand::WriteField { .. } => {
                found.insert("field_write");
            }
            VmCommand::ReadProperty { .. } => {
                found.insert("auto_property_read");
            }
            VmCommand::WriteProperty { .. } => {
                found.insert("auto_property_write");
            }
            VmCommand::Call { .. } => {
                found.insert("instance_method");
            }
            VmCommand::Null { .. } => {
                found.insert("null_handle");
            }
        }
    }
    if allocations >= 2 {
        found.insert("fresh_identity_pair");
    }
    found
}

#[must_use]
pub fn audit_class_differential_preflight(
    case: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
    commands: &[VmCommand],
) -> ClassDifferentialPreflight {
    let readonly = audit_reference_class_readiness(case, sources, requests);
    let bundle = build_paired_class_harness(case, sources, requests, commands);
    let coverage = script_coverage(commands);
    let (fingerprint, authored, additional_blockers) = match bundle {
        Ok(bundle) => (Some(bundle.source_fingerprint), true, Vec::new()),
        Err(reason) => (None, false, vec![reason]),
    };
    let mut report = ClassDifferentialPreflight {
        schema: CLASS_DIFFERENTIAL_PREFLIGHT_SCHEMA,
        case_id: case.into(),
        bounded_source_linked: readonly.source_inventory_consistent,
        paired_harness_authored: authored,
        source_fingerprint: fingerprint,
        obligations: Vec::new(),
        source_blockers: readonly
            .blockers
            .iter()
            .map(|b| format!("{}:{}: {}", b.span.file, b.span.line, b.reason))
            .chain(additional_blockers)
            .collect(),
        original_executed: false,
        native_compiled: false,
        original_native_diff_observed: false,
        c520_class_readiness_granted: false,
        production_class_emission_allowed: false,
    };
    report.obligations.push(obligation(
        "source_contract_replay",
        if readonly.source_inventory_consistent {
            "source_catalogued"
        } else {
            "blocked"
        },
        if readonly.source_inventory_consistent {
            "catalogued_not_proven"
        } else {
            "blocked"
        },
        "C5.11 and C5.20 type/operation inventory must remain identical",
    ));
    report.obligations.push(obligation(
        "paired_harness_generation",
        if authored {
            "authored_source"
        } else {
            "blocked"
        },
        if authored { "design_only" } else { "blocked" },
        "Produce original C# and native Rust harness; do not automatically execute either",
    ));
    for (code, explanation) in [
        (
            "constructor_creation",
            "Test constructor argument/initializer order",
        ),
        (
            "fresh_identity_pair",
            "Create distinct objects and compare their identity",
        ),
        (
            "alias_copy",
            "Copy a reference and observe shared mutable state",
        ),
        (
            "reference_identity",
            "Compare null and/or shared object identities",
        ),
        ("field_read", "Read an aliased field after writes"),
        ("field_write", "Write a field from a distinct alias"),
        (
            "instance_method",
            "Invoke instance method and compare effects/return",
        ),
        (
            "null_handle",
            "Include a null reference without inventing GC semantics",
        ),
    ] {
        report.obligations.push(obligation(
            code,
            if coverage.contains(code) {
                "scripted_vm_candidate"
            } else {
                "not_exercised"
            },
            if coverage.contains(code) {
                "model_only"
            } else {
                "missing_scenario"
            },
            explanation,
        ));
    }
    for (code, instruction) in [
        (
            "clr_sandbox_execution",
            "Only user-approved, externally isolated CLR execution can record original outputs",
        ),
        (
            "native_compiler_and_runtime",
            "Compile and run generated Rust on a trusted target before recording native outputs",
        ),
        (
            "independent_origin_attestation",
            "Caller-supplied stdout labels cannot prove actual CLR or native provenance",
        ),
        (
            "original_native_diff",
            "Compare complete, exact, case-fingerprinted recordings, including negative cases",
        ),
        (
            "exceptions_disposal",
            "Exception types, null dereference, finally and cleanup remain outside VM harness",
        ),
        (
            "gc_lifetime_finalization",
            "Rc/RefCell cannot prove CLR tracing GC, weak references or finalizers",
        ),
        (
            "inheritance_virtual_dispatch",
            "Base constructor and virtual/interface dispatch are not implemented",
        ),
        (
            "async_thread_interop",
            "Thread, async, lock, reflection, events and external interop are not implemented",
        ),
        (
            "whole_application_validation",
            "Source project, native project and dependencies require later whole-app gates",
        ),
    ] {
        report.obligations.push(obligation(
            code,
            "no_execution_evidence",
            "unproven",
            instruction,
        ));
    }
    report
}
