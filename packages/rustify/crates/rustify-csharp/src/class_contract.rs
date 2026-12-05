use crate::{
    ClassEscapeSite, ClassOwnershipCandidate, ClassOwnershipRequest, ClassOwnershipRequirement,
    ClassTypeEdge, CsharpSourceUnit, analyze_reference_escape_constraints,
    analyze_reference_workspace_sources, assess_class_ownership_policies,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const CLASS_CONTRACT_SCHEMA: &str = "rustify/csharp-reference-class-contract@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassContractTypeSite {
    pub site_kind: String,
    pub site_name: String,
    pub declared_type: String,
    pub target_class: Option<String>,
    pub type_resolution: String,
    pub required_ir_operation: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassContractEscapeSite {
    pub kind: String,
    pub member: String,
    pub evidence_level: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassSemanticObligation {
    pub domain: String,
    pub required_ir_form: String,
    pub guarantee: String,
    pub status: String,
    pub source_evidence_kinds: Vec<String>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassLoweringContract {
    pub file: String,
    pub qualified_name: String,
    pub span: SourceSpan,
    pub class_kind: String,
    pub requested_ownership: Option<ClassOwnershipCandidate>,
    pub disposition: String,
    pub type_sites: Vec<ClassContractTypeSite>,
    pub escape_sites: Vec<ClassContractEscapeSite>,
    pub obligations: Vec<ClassSemanticObligation>,
    pub unmet_ownership_requirements: Vec<ClassOwnershipRequirement>,
    pub native_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassContractReport {
    pub schema: &'static str,
    pub root: String,
    pub classes: Vec<ClassLoweringContract>,
    pub blockers: Vec<Unsupported>,
    pub syntax_analyzed: bool,
    pub contract_catalogued: bool,
    pub ownership_review_complete: bool,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

struct ObligationSpec {
    domain: &'static str,
    ir: &'static str,
    guarantee: &'static str,
}

const INSTANCE_OBLIGATIONS: &[ObligationSpec] = &[
    ObligationSpec {
        domain: "type_identity",
        ir: "clr_class_identity",
        guarantee: "A CLR class declaration retains its exact qualified type identity, assembly binding and reference-vs-value distinction",
    },
    ObligationSpec {
        domain: "heap_allocation",
        ir: "clr_allocation_identity",
        guarantee: "Each new class instance has CLR-equivalent identity, constructor order and publication effects",
    },
    ObligationSpec {
        domain: "nullable_reference_handles",
        ir: "clr_nullable_reference_handle",
        guarantee: "Null/default, null guards, dereference and nullable flow match CLR semantics",
    },
    ObligationSpec {
        domain: "reference_aliasing",
        ir: "clr_shared_handle_aliasing",
        guarantee: "Assignments, parameter passing, identity checks and mutable aliases preserve CLR object identity",
    },
    ObligationSpec {
        domain: "field_storage",
        ir: "clr_reference_field_state",
        guarantee: "Instance fields, static roots, initialization order and writes preserve visible shared state",
    },
    ObligationSpec {
        domain: "dispatch_and_subtyping",
        ir: "clr_virtual_dispatch_and_type_binding",
        guarantee: "Inheritance, interfaces, overrides, overload binding and method dispatch have exact CLR targets",
    },
    ObligationSpec {
        domain: "expression_effects",
        ir: "clr_evaluation_and_effect_order",
        guarantee: "Expression evaluation, method/constructor effects and side-effect ordering are preserved",
    },
    ObligationSpec {
        domain: "lifetime_and_escape",
        ir: "clr_reference_lifetime_and_escape",
        guarantee: "Returns, field retention, containers, byref, delegates and closures retain valid identities",
    },
    ObligationSpec {
        domain: "gc_and_finalization",
        ir: "clr_gc_finalization_and_cycles",
        guarantee: "Reachability, cycles, finalization, weak references and collection behavior are accounted for",
    },
    ObligationSpec {
        domain: "exceptions_and_disposal",
        ir: "clr_exception_and_dispose_flow",
        guarantee: "Throw/catch/finally, exceptional flow and disposal/finalizer ordering are preserved",
    },
    ObligationSpec {
        domain: "thread_and_async",
        ir: "clr_concurrency_and_async_model",
        guarantee: "Thread sharing, async continuations, locks, memory ordering and monitor identity are preserved",
    },
    ObligationSpec {
        domain: "reflection_and_interop",
        ir: "clr_metadata_and_interop",
        guarantee: "Reflection, dynamic binding, runtime type tests and external interop obligations are resolved",
    },
    ObligationSpec {
        domain: "ownership_implementation",
        ir: "proven_native_ownership_representation",
        guarantee: "An ownership representation is justified by independently checked alias, lifetime and GC semantics",
    },
    ObligationSpec {
        domain: "native_class_emission",
        ir: "verified_native_class_lowering",
        guarantee: "A class-specific native IR/lowering implementation exists and has passed its preconditions",
    },
    ObligationSpec {
        domain: "native_compiler_validation",
        ir: "native_compiler_evidence",
        guarantee: "Generated instance-class Rust compiles under the configured target and semantics",
    },
    ObligationSpec {
        domain: "clr_behavior_parity",
        ir: "differential_clr_native_evidence",
        guarantee: "Behavior is compared with the original CLR program using meaningful runtime fixtures",
    },
];

const STATIC_OBLIGATIONS: &[ObligationSpec] = &[
    ObligationSpec {
        domain: "static_type_binding",
        ir: "clr_static_type_identity",
        guarantee: "Static class identity and member binding are resolved without inventing instance handles",
    },
    ObligationSpec {
        domain: "static_initialization",
        ir: "clr_static_root_and_init_order",
        guarantee: "Static roots and type initializers preserve CLR initialization and lifetime behavior",
    },
    ObligationSpec {
        domain: "static_dispatch_and_effects",
        ir: "clr_static_member_effects",
        guarantee: "Static method calls, visibility, exceptions, and effects are semantically bound",
    },
    ObligationSpec {
        domain: "native_class_emission",
        ir: "verified_native_static_class_lowering",
        guarantee: "An independent static-class lowering implementation exists for this contract",
    },
    ObligationSpec {
        domain: "native_compiler_validation",
        ir: "native_compiler_evidence",
        guarantee: "Generated Rust has independent native compiler evidence",
    },
    ObligationSpec {
        domain: "clr_behavior_parity",
        ir: "differential_clr_native_evidence",
        guarantee: "Static behavior has been compared against an original CLR oracle",
    },
];

fn required_ir(kind: &str) -> &'static str {
    match kind {
        "field" => "clr_field_type_slot",
        "parameter" => "clr_parameter_handle_or_value",
        "return" => "clr_method_return_handle_or_value",
        "property" => "clr_property_getter_setter_dispatch",
        "base" => "clr_base_type_dispatch_binding",
        _ => "clr_unclassified_type_reference",
    }
}

fn source_evidence(
    domain: &str,
    edges: &[&ClassTypeEdge],
    sites: &[&ClassEscapeSite],
) -> Vec<String> {
    let mut found = BTreeSet::new();
    for edge in edges {
        let relevant = match domain {
            "type_identity" | "static_type_binding" => true,
            "nullable_reference_handles" | "reference_aliasing" => {
                matches!(edge.site_kind.as_str(), "field" | "parameter" | "return")
            }
            "field_storage" | "static_initialization" => {
                matches!(edge.site_kind.as_str(), "field" | "property")
            }
            "dispatch_and_subtyping" | "static_dispatch_and_effects" => {
                matches!(edge.site_kind.as_str(), "base" | "parameter" | "return")
            }
            "lifetime_and_escape" => edge.site_kind == "return",
            _ => false,
        };
        if relevant {
            found.insert(format!("c5.4:{}:{}", edge.site_kind, edge.resolution));
        }
    }
    for site in sites {
        let kind = site.kind.as_str();
        let relevant = match domain {
            "heap_allocation" | "expression_effects" => {
                kind.contains("constructor")
                    || kind.contains("initializer")
                    || kind.contains("call_")
                    || kind.contains("effect")
            }
            "nullable_reference_handles" => kind.contains("null") || kind.contains("return"),
            "reference_aliasing" => {
                kind.contains("store") || kind.contains("argument") || kind.contains("byref")
            }
            "field_storage" | "static_initialization" => {
                kind.contains("field") || kind.contains("store") || kind.contains("initializer")
            }
            "dispatch_and_subtyping" | "static_dispatch_and_effects" => {
                kind.contains("call") || kind.contains("dispatch")
            }
            "lifetime_and_escape" => {
                kind.contains("return")
                    || kind.contains("store")
                    || kind.contains("capture")
                    || kind.contains("escape")
            }
            "gc_and_finalization" => kind.contains("finalizer") || kind.contains("root"),
            "exceptions_and_disposal" => kind.contains("exception") || kind.contains("disposal"),
            "thread_and_async" => {
                kind.contains("monitor") || kind.contains("async") || kind.contains("iterator")
            }
            "reflection_and_interop" => kind.contains("reflection") || kind.contains("interop"),
            _ => false,
        };
        if relevant {
            found.insert(format!("c5.8:{}", kind));
        }
    }
    found.into_iter().collect()
}

fn make_obligations(
    is_instance: bool,
    class_span: &SourceSpan,
    edges: &[&ClassTypeEdge],
    escape: &[&ClassEscapeSite],
) -> Vec<ClassSemanticObligation> {
    let specs = if is_instance {
        INSTANCE_OBLIGATIONS
    } else {
        STATIC_OBLIGATIONS
    };
    specs
        .iter()
        .map(|spec| ClassSemanticObligation {
            domain: spec.domain.into(),
            required_ir_form: spec.ir.into(),
            guarantee: spec.guarantee.into(),
            status: "unproven".into(),
            source_evidence_kinds: source_evidence(spec.domain, edges, escape),
            span: class_span.clone(),
        })
        .collect()
}

fn blocker(root: &str, code: &str, reason: &str) -> Unsupported {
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

#[must_use]
pub fn design_reference_class_contracts(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
) -> ClassContractReport {
    let graph = analyze_reference_workspace_sources(root, sources);
    let escape = analyze_reference_escape_constraints(root, sources);
    let gate = assess_class_ownership_policies(root, sources, requests);
    let mut report = ClassContractReport {
        schema: CLASS_CONTRACT_SCHEMA,
        root: root.into(),
        classes: Vec::new(),
        blockers: gate.blockers.clone(),
        syntax_analyzed: graph.syntax_analyzed && escape.syntax_analyzed && gate.syntax_analyzed,
        contract_catalogued: false,
        ownership_review_complete: gate.review_complete,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    report.blockers.extend(graph.blockers.iter().cloned());
    report.blockers.extend(escape.blockers.iter().cloned());
    report.blockers.sort_by(|a, b| {
        (&a.span.file, a.span.start, &a.construct, &a.reason).cmp(&(
            &b.span.file,
            b.span.start,
            &b.construct,
            &b.reason,
        ))
    });
    report.blockers.dedup_by(|a, b| {
        a.span.file == b.span.file
            && a.span.start == b.span.start
            && a.construct == b.construct
            && a.reason == b.reason
    });
    if !report.syntax_analyzed || !escape.risk_sites_catalogued {
        return report;
    }
    let by_escape = escape
        .classes
        .iter()
        .map(|c| ((c.file.as_str(), c.qualified_name.as_str()), c))
        .collect::<BTreeMap<_, _>>();
    let by_gate = gate
        .classes
        .iter()
        .map(|c| ((c.file.as_str(), c.qualified_name.as_str()), c))
        .collect::<BTreeMap<_, _>>();

    for class in &graph.classes {
        let key = (class.file.as_str(), class.qualified_name.as_str());
        let (Some(escape_class), Some(decision)) = (by_escape.get(&key), by_gate.get(&key)) else {
            report.blockers.push(blocker(
                root,
                "contract_inventory_mismatch",
                "C5.4/C5.8/C5.9 class identity mismatch; contract withheld",
            ));
            continue;
        };
        let edges = graph
            .edges
            .iter()
            .filter(|edge| {
                edge.source_file == class.file && edge.source_class == class.qualified_name
            })
            .collect::<Vec<_>>();
        let escape_sites = escape_class.sites.iter().collect::<Vec<_>>();
        let type_sites = edges
            .iter()
            .map(|edge| ClassContractTypeSite {
                site_kind: edge.site_kind.clone(),
                site_name: edge.site_name.clone(),
                declared_type: edge.declared_type.clone(),
                target_class: edge.target_class.clone(),
                type_resolution: edge.resolution.clone(),
                required_ir_operation: required_ir(&edge.site_kind).into(),
                span: edge.span.clone(),
            })
            .collect();
        let risk_sites = escape_sites
            .iter()
            .map(|site| ClassContractEscapeSite {
                kind: site.kind.clone(),
                member: site.member.clone(),
                evidence_level: site.evidence_level.clone(),
                span: site.span.clone(),
            })
            .collect();
        let is_instance = class.reference_identity_required;
        report.classes.push(ClassLoweringContract {
            file: class.file.clone(),
            qualified_name: class.qualified_name.clone(),
            span: class.span.clone(),
            class_kind: if is_instance {
                "clr_reference_instance_class".into()
            } else {
                "clr_static_class".into()
            },
            requested_ownership: decision.candidate,
            disposition: decision.disposition.clone(),
            type_sites,
            escape_sites: risk_sites,
            obligations: make_obligations(is_instance, &class.span, &edges, &escape_sites),
            unmet_ownership_requirements: decision.requirements.clone(),
            native_ready: false,
        });
    }
    report
        .classes
        .sort_by(|a, b| (&a.file, &a.qualified_name).cmp(&(&b.file, &b.qualified_name)));
    report.contract_catalogued = report.syntax_analyzed
        && escape.risk_sites_catalogued
        && gate.review_complete
        && report.blockers.is_empty()
        && report.classes.len() == graph.classes.len()
        && report.classes.iter().all(|c| {
            !c.obligations.is_empty()
                && c.obligations.iter().all(|o| o.status == "unproven")
                && !c.native_ready
        });

    report
}
