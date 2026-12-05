#![forbid(unsafe_code)]

mod bool_getter_class;
mod class_alias;
mod class_auto_property_preview;
mod class_contract;
mod class_diff_preflight;
mod class_escape;
mod class_exception_effects;
mod class_exception_flow;
mod class_exception_native_probe;
mod class_exception_observable;
mod class_exception_source;
mod class_exception_source_parity;
mod class_fault_corpus;
mod class_fault_harness;
mod class_fault_parity;
mod class_fault_witness;
mod class_fix_record_preview;
mod class_graph;
mod class_harness;
mod class_ir;
mod class_ir_semantics;
mod class_native_preview;
mod class_null_flow;
mod class_ownership_gate;
mod class_parity;
mod class_record_chain;
mod class_reference_effects;
mod class_reference_execution;
mod class_reference_flow;
mod class_reference_gate;
mod class_reference_lifetime;
mod class_reference_ops;
mod class_reference_policy;
mod class_reference_readiness;
mod class_reference_state;
mod class_vm;
mod class_vm_lower;
mod class_vm_replay;
mod classes;
mod constant_class;
mod emit;
mod enum_inventory;
mod enum_source;
mod migration_feedback;
mod native_batch;
mod objects;
mod packed_primitive;
mod plain_data;
mod primary_constructor_struct;
mod primary_value;
mod unity_pose_follow;
mod workspace;
pub use bool_getter_class::{BoolGetter, BoolGetterClass, lower_bool_getter_class};
pub use class_alias::{
    CLASS_ALIAS_SCHEMA, CLASS_IDENTITY_SCHEMA, ClassAliasEvent, ClassAliasMethod, ClassAliasReport,
    ClassIdentityMethod, ClassIdentityObservation, ClassIdentityReport, analyze_reference_aliases,
    analyze_reference_identity,
};
pub use class_auto_property_preview::{
    CLASS_AUTO_PROPERTY_PREVIEW_SCHEMA, ClassAutoPropertyPreview, lower_auto_property_class_preview,
};
pub use class_contract::{
    CLASS_CONTRACT_SCHEMA, ClassContractEscapeSite, ClassContractReport, ClassContractTypeSite,
    ClassLoweringContract, ClassSemanticObligation, design_reference_class_contracts,
};
pub use class_diff_preflight::{
    CLASS_DIFFERENTIAL_PREFLIGHT_SCHEMA, ClassDifferentialObligation, ClassDifferentialPreflight,
    audit_class_differential_preflight,
};
pub use class_escape::{
    CLASS_ESCAPE_SCHEMA, ClassEscapeClass, ClassEscapeReport, ClassEscapeSite,
    analyze_reference_escape_constraints,
};
pub use class_exception_effects::{
    CLASS_EXCEPTION_EFFECTS_SCHEMA, ClassExceptionEffectSite, ClassExceptionEffectsReport,
    catalogue_class_exception_effects,
};
pub use class_exception_flow::{
    CLASS_EXCEPTION_FLOW_SCHEMA, ExceptionCatch, ExceptionCompletion, ExceptionFlowTrace,
    ExceptionStep, replay_class_exception_flow,
};
pub use class_exception_native_probe::{
    CLASS_EXCEPTION_NATIVE_OBSERVABLE_PARITY_SCHEMA, CLASS_EXCEPTION_NATIVE_PROBE_SCHEMA,
    ClassExceptionNativeObservableParity, ClassExceptionNativeProbe,
    compare_class_exception_native_observables, emit_class_exception_native_probe,
};
pub use class_exception_observable::{
    CLASS_EXCEPTION_OBSERVABLE_PARITY_SCHEMA, CLASS_EXCEPTION_OBSERVABLE_PROTOCOL,
    CLASS_EXCEPTION_ORACLE_SCHEMA, ClassExceptionObservableParity, ClassExceptionOracleBundle,
    build_class_exception_oracle_package, compare_class_exception_observable_stdout,
    expected_exception_observable_stdout,
};
pub use class_exception_source::{
    CLASS_EXCEPTION_SOURCE_SCHEMA, ClassExceptionSourceReport, lower_class_exception_source,
};
pub use class_exception_source_parity::{
    CLASS_EXCEPTION_SOURCE_PARITY_SCHEMA, CLASS_EXCEPTION_SOURCE_PROTOCOL,
    ClassExceptionSourceParityReport, compare_class_exception_source_stdout,
    expected_exception_source_stdout,
};
pub use class_fault_corpus::{
    CLASS_FAULT_CORPUS_SCHEMA, ClassFaultCorpus, ClassFaultProbe, generate_null_read_fault_probes,
};
pub use class_fault_harness::{
    CLASS_FAULT_HARNESS_SCHEMA, ClassFaultHarnessBundle, build_null_read_fault_harness,
};
pub use class_fault_parity::{
    CLASS_FAULT_PROTOCOL, ClassFaultComparison, FaultParsedTrace, FaultTraceMismatch,
    compare_class_fault_stdout,
};
pub use class_fault_witness::{
    CLASS_FAULT_WITNESS_SCHEMA, ClassFaultWitness, witness_terminal_null_read,
};
pub use class_fix_record_preview::{
    FIX_RECORD_PREVIEW_SCHEMA, FixRecordBridgePreview, lower_fix_record_mock_preview,
};
pub use class_graph::{
    CLASS_GRAPH_SCHEMA, ClassGraphNode, ClassGraphReport, ClassTypeEdge,
    analyze_reference_workspace_sources,
};
pub use class_harness::{CLASS_HARNESS_SCHEMA, ClassHarnessBundle, build_paired_class_harness};
pub use class_ir::{
    CLASS_IR_SCHEMA, ClassIrClass, ClassIrConstructor, ClassIrField, ClassIrMethod, ClassIrOpaque,
    ClassIrParameter, ClassIrProperty, ClassIrReport, ClassIrType, build_reference_class_ir,
};
pub use class_ir_semantics::{
    CLASS_IR_SEMANTICS_SCHEMA, ClassIrConstructorEvidence, ClassIrLinkedClass,
    ClassIrMethodEvidence, ClassIrSemanticsReport, link_reference_class_ir_semantics,
};
pub use class_native_preview::{
    CLASS_NATIVE_PREVIEW_SCHEMA, ClassNativePreview, emit_reference_class_preview,
};
pub use class_null_flow::{
    CLASS_NULL_FLOW_SCHEMA, ClassNullFlowEvent, ClassNullFlowMethod, ClassNullFlowReport,
    analyze_reference_null_flow,
};
pub use class_ownership_gate::{
    CLASS_OWNERSHIP_GATE_SCHEMA, ClassOwnershipCandidate, ClassOwnershipDecision,
    ClassOwnershipGateReport, ClassOwnershipRequest, ClassOwnershipRequirement,
    assess_class_ownership_policies,
};
pub use class_parity::{
    CLASS_PARITY_PROTOCOL, ClassParityComparison, ClassParityTriangulation, ParityMismatch,
    ParityStep, ParsedParityTrace, command_operation, compare_class_parity_stdout,
    source_pair_fingerprint, triangulate_class_parity, valid_case_id, vm_parity_steps,
};
pub use class_record_chain::{
    RECORD_CHAIN_PREVIEW_SCHEMA, RecordChainPreview, lower_record_chain_preview,
};
pub use class_reference_effects::{
    CLASS_REFERENCE_EFFECTS_SCHEMA, ClassReferenceClassEffects, ClassReferenceConstructorEffects,
    ClassReferenceEffectNode, ClassReferenceEffectPathSummary, ClassReferenceEffectSite,
    ClassReferenceEffectsReport, ClassReferenceMethodEffects, catalogue_reference_effect_routes,
};
pub use class_reference_execution::{
    CLASS_EXECUTION_DESIGN_SCHEMA, ClassExecutionDesignClass, ClassExecutionDesignReport,
    ClassExecutionTransition, design_reference_class_execution,
};
pub use class_reference_flow::{
    CLASS_REFERENCE_FLOW_SCHEMA, ClassFlowEdge, ClassFlowNode, ClassReferenceFlowClass,
    ClassReferenceFlowReport, ClassReferenceMethodFlow, catalogue_reference_flow_shapes,
};
pub use class_reference_gate::{
    CLASS_REFERENCE_GATE_SCHEMA, ClassReferenceGateDecision, ClassReferenceGateFinding,
    ClassReferenceGateReport, audit_reference_operations,
    validate_reference_operations_against_sources,
};
pub use class_reference_lifetime::{
    CLASS_REFERENCE_LIFETIME_SCHEMA, ClassLifetimeClass, ClassLifetimeConstraint,
    ClassLifetimeMember, ClassReferenceLifetimeReport, catalogue_reference_lifetime_constraints,
};
pub use class_reference_ops::{
    CLASS_REFERENCE_OPS_SCHEMA, ClassReferenceClassOps, ClassReferenceConstructorOps,
    ClassReferenceMethodOps, ClassReferenceOp, ClassReferenceOpsReport,
    catalogue_reference_operations,
};
pub use class_reference_policy::{
    CLASS_REFERENCE_POLICY_SCHEMA, ClassPolicyCandidateReview, ClassPolicyConcern,
    ClassPolicyMatrixClass, ClassReferencePolicyReport, review_reference_policy_matrix,
};
pub use class_reference_readiness::{
    CLASS_REFERENCE_READINESS_SCHEMA, ClassReadinessCheck, ClassReadinessDecision,
    ClassReferenceReadinessReport, audit_reference_class_readiness,
};
pub use class_reference_state::{
    CLASS_REFERENCE_STATE_SCHEMA, ClassReferenceJoinCheck, ClassReferenceSlotState,
    ClassReferenceStateClass, ClassReferenceStateEdge, ClassReferenceStateMethod,
    ClassReferenceStateNode, ClassReferenceStateReport, propagate_reference_states,
};
pub use class_vm::{
    CLASS_VM_SCHEMA, ClassVm, VmCallable, VmClass, VmEvent, VmExpr, VmFault, VmField, VmMemberInit,
    VmObject, VmParameter, VmStatement, VmType, VmValue,
};
pub use class_vm_lower::{CLASS_VM_LOWER_SCHEMA, ClassVmLowerReport, lower_reference_class_vm};
pub use class_vm_replay::{
    CLASS_VM_REPLAY_SCHEMA, VmCommand, VmInitializer, VmInput, VmObservation, VmReplayReport,
    replay_reference_class_vm,
};
pub use classes::{
    CLASS_SCHEMA, ReferenceClass, ReferenceClassReport, ReferenceEvidence, ReferenceField,
    ReferenceMember, analyze_reference_classes,
};
pub use constant_class::{Constant, ConstantClass, lower_constant_class};
pub use enum_inventory::{EnumInventory, EnumInventoryEntry, inventory_csharp_enums};
pub use enum_source::{CSHARP_ENUM_SCHEMA, EnumMember, EnumTranslation, lower_csharp_enum};
pub use migration_feedback::{
    MIGRATION_DIFF_SCHEMA, MIGRATION_FEEDBACK_SCHEMA, MigrationFeedback, MigrationFeedbackDiff,
    MigrationFeedbackEntry, diff_migration_feedback, scan_migration_feedback,
    scan_migration_feedback_with_cache,
};
pub use native_batch::{
    NATIVE_BATCH_SCHEMA, NativeBatchModule, NativeBatchReport, generate_native_enum_batch,
    generate_native_enum_batch_cached,
};
pub use objects::{
    VALUE_SCHEMA, ValueConstructor, ValueField, ValueFieldAssignment, ValueMethod, ValueReport,
    ValueStruct, analyze_value_source,
};
pub use packed_primitive::{
    PackedPrimitiveField, PackedPrimitiveTranslation, lower_packed_primitive_struct,
};
pub use plain_data::{PlainData, PlainField, PlainKind, lower_plain_data};
pub use primary_constructor_struct::{
    PrimaryCtorStruct, PrimaryField, PrimaryParameter, lower_primary_constructor_struct,
};
pub use primary_value::{
    PRIMARY_VALUE_SCHEMA, PrimaryValueTranslation, lower_primary_value_source,
};
pub use unity_pose_follow::{UNITY_POSE_FOLLOW_SCHEMA, UnityPoseFollowIr, lower_unity_pose_follow};
pub use workspace::{
    CsharpSourceUnit, CsharpWorkspaceEdge, CsharpWorkspaceFile, CsharpWorkspaceReport,
    CsharpWorkspaceType, WORKSPACE_SCHEMA, analyze_workspace_sources,
};

use rustify_core::SourceLanguage;
use rustify_core::ir::{
    BinaryOperator, EffectSummary, ErrorSemantics, Evidence, Expression, ExpressionKind, Function,
    Literal, Module, NumberSemantics, Parameter, Project, ProofStatus, SourceSemantics, SourceSpan,
    Statement, StatementKind, StringSemantics, SymbolId, Type, UNIVERSAL_IR_SCHEMA, UnaryOperator,
    UnitCoverage, Unsupported, validate_project,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::{Node, Parser};

pub const CSHARP_SCHEMA: &str = "rustify/csharp-native-slice@1";
const NAN_SYMBOL: &str = "rustify-csharp::intrinsic::float_is_nan";

#[derive(Debug, Clone, Serialize)]
pub struct CsharpReport {
    pub schema: &'static str,
    pub source: String,
    pub discovered: usize,
    pub lowered: usize,
    pub blockers: Vec<Unsupported>,
    pub ir: Project,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

impl CsharpReport {
    #[must_use]
    pub fn complete(&self) -> bool {
        self.discovered > 0
            && self.discovered == self.lowered
            && self.blockers.is_empty()
            && validate_project(&self.ir).ready_for_lowering
    }

    pub fn emit_rust(&self) -> Result<String, String> {
        if !self.complete() {
            return Err("C# lowering is incomplete; emission refused".into());
        }
        emit::emit(&self.ir)
    }
}

fn text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    node.utf8_text(source.as_bytes()).unwrap_or("")
}

fn named<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}

fn span(path: &str, node: Node<'_>) -> SourceSpan {
    let pos = node.start_position();
    SourceSpan {
        file: path.to_owned(),
        start: u32::try_from(node.start_byte()).unwrap_or(u32::MAX),
        end: u32::try_from(node.end_byte()).unwrap_or(u32::MAX),
        line: u32::try_from(pos.row + 1).unwrap_or(u32::MAX),
        column: u32::try_from(pos.column + 1).unwrap_or(u32::MAX),
    }
}

fn unsupported(path: &str, node: Node<'_>, reason: impl Into<String>) -> Unsupported {
    Unsupported {
        span: span(path, node),
        construct: node.kind().to_owned(),
        reason: reason.into(),
    }
}

fn required<'a>(node: Node<'a>, field: &str) -> Result<Node<'a>, String> {
    node.child_by_field_name(field)
        .ok_or_else(|| format!("C# grammar node {} has no {field} field", node.kind()))
}

fn primitive(source: &str) -> Result<Type, String> {
    Ok(match source.trim() {
        "int" => Type::Integer {
            bits: 32,
            signed: true,
        },
        "float" => Type::Float { bits: 32 },
        "double" => Type::Float { bits: 64 },
        "bool" => Type::Boolean,
        other => {
            return Err(format!(
                "unsupported C# type {other:?}; no implicit f64 mapping"
            ));
        }
    })
}

fn ident(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        && !matches!(
            name,
            "as" | "async"
                | "await"
                | "break"
                | "const"
                | "continue"
                | "crate"
                | "dyn"
                | "else"
                | "enum"
                | "extern"
                | "false"
                | "fn"
                | "for"
                | "if"
                | "impl"
                | "in"
                | "let"
                | "loop"
                | "match"
                | "mod"
                | "move"
                | "mut"
                | "pub"
                | "ref"
                | "return"
                | "self"
                | "Self"
                | "static"
                | "struct"
                | "super"
                | "trait"
                | "true"
                | "type"
                | "unsafe"
                | "use"
                | "where"
                | "while"
                | "yield"
                | "gen"
                | "try"
                | "union"
        )
}

#[derive(Clone)]
struct Binding {
    symbol: SymbolId,
    ty: Type,
}

#[derive(Clone)]
pub(crate) struct StaticSignature {
    pub(crate) name: String,
    pub(crate) symbol: SymbolId,
    pub(crate) returns: Type,
    pub(crate) parameters: Vec<Parameter>,
}

struct Lowerer<'a> {
    path: &'a str,
    source: &'a str,
    owner: String,
    namespace: String,
    returns: Type,
    bindings: BTreeMap<String, Binding>,
    calls: BTreeMap<String, StaticSignature>,
    external_calls: BTreeMap<String, StaticSignature>,
    used_nan: bool,
    scope_id: usize,
}

impl Lowerer<'_> {
    fn fail(&self, node: Node<'_>, reason: impl Into<String>) -> Unsupported {
        unsupported(self.path, node, reason)
    }

    fn expression(&mut self, node: Node<'_>) -> Result<Expression, Unsupported> {
        let kind = node.kind();
        let (ty, expr) = match kind {
            "identifier" => {
                let name = text(node, self.source);
                let binding = self.bindings.get(name).ok_or_else(|| {
                    self.fail(node, format!("unresolved or non-local identifier {name:?}"))
                })?;
                (
                    binding.ty.clone(),
                    ExpressionKind::Reference {
                        symbol: binding.symbol.clone(),
                    },
                )
            }
            "integer_literal" => {
                let raw = text(node, self.source).replace('_', "");
                if !raw.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(self.fail(node, "only decimal i32 literals supported"));
                }
                let value = raw.parse::<i32>().map_err(|_| {
                    self.fail(
                        node,
                        "integer constant outside i32 range; C# width inference required",
                    )
                })?;
                (
                    primitive("int").expect("known primitive"),
                    ExpressionKind::Literal {
                        value: Literal::Integer {
                            decimal: value.to_string(),
                        },
                    },
                )
            }
            "real_literal" => {
                let raw = text(node, self.source).replace('_', "");
                let (number, is_f32) = match raw.strip_suffix('f').or_else(|| raw.strip_suffix('F'))
                {
                    Some(n) => (n, true),
                    None => (raw.trim_end_matches(['d', 'D']), false),
                };
                if number.is_empty() || number.chars().any(|c| c == 'm' || c == 'M') {
                    return Err(self.fail(node, "decimal and malformed real literals unsupported"));
                }
                let (ty, value) = if is_f32 {
                    let n = number
                        .parse::<f32>()
                        .map_err(|_| self.fail(node, "invalid f32 literal"))?;
                    (Type::Float { bits: 32 }, f64::from(n))
                } else {
                    let n = number
                        .parse::<f64>()
                        .map_err(|_| self.fail(node, "invalid f64 literal"))?;
                    (Type::Float { bits: 64 }, n)
                };
                (
                    ty,
                    ExpressionKind::Literal {
                        value: Literal::F64Bits {
                            bits: value.to_bits(),
                        },
                    },
                )
            }
            "boolean_literal" => (
                Type::Boolean,
                ExpressionKind::Literal {
                    value: Literal::Boolean {
                        value: text(node, self.source) == "true",
                    },
                },
            ),
            "parenthesized_expression" => {
                let first = named(node)
                    .into_iter()
                    .next()
                    .ok_or_else(|| self.fail(node, "empty ()"))?;
                return self.expression(first);
            }
            "unary_expression" | "prefix_unary_expression" => {
                let child = node
                    .child_by_field_name("argument")
                    .or_else(|| named(node).into_iter().next())
                    .ok_or_else(|| self.fail(node, "missing unary operand"))?;
                let value = self.expression(child)?;
                let operator = if text(node, self.source).trim_start().starts_with('!') {
                    if value.ty != Type::Boolean {
                        return Err(self.fail(node, "! requires bool"));
                    }
                    UnaryOperator::LogicalNot
                } else if text(node, self.source).trim_start().starts_with('-') {
                    if !matches!(
                        &value.ty,
                        Type::Integer {
                            bits: 32,
                            signed: true
                        } | Type::Float { bits: 32 | 64 }
                    ) {
                        return Err(self.fail(node, "unary - requires supported numeric type"));
                    }
                    UnaryOperator::Negate
                } else {
                    return Err(self.fail(node, "unsupported unary operator"));
                };
                (
                    value.ty.clone(),
                    ExpressionKind::Unary {
                        operator,
                        operand: Box::new(value),
                    },
                )
            }
            "binary_expression" => {
                let lhs =
                    self.expression(required(node, "left").map_err(|e| self.fail(node, e))?)?;
                let rhs =
                    self.expression(required(node, "right").map_err(|e| self.fail(node, e))?)?;
                let op_node = required(node, "operator").map_err(|e| self.fail(node, e))?;
                let op = text(op_node, self.source);
                if lhs.ty != rhs.ty {
                    return Err(self.fail(
                        node,
                        format!("C# coercion not supported: {:?} {op} {:?}", lhs.ty, rhs.ty),
                    ));
                }
                let numeric = matches!(
                    &lhs.ty,
                    Type::Integer {
                        bits: 32,
                        signed: true
                    } | Type::Float { bits: 32 | 64 }
                );
                let (out_ty, operator) = match op {
                    "&&" if lhs.ty == Type::Boolean => (Type::Boolean, BinaryOperator::And),
                    "||" if lhs.ty == Type::Boolean => (Type::Boolean, BinaryOperator::Or),
                    "==" => (Type::Boolean, BinaryOperator::Equal),
                    "!=" => (Type::Boolean, BinaryOperator::NotEqual),
                    "<" if numeric => (Type::Boolean, BinaryOperator::LessThan),
                    "<=" if numeric => (Type::Boolean, BinaryOperator::LessOrEqual),
                    ">" if numeric => (Type::Boolean, BinaryOperator::GreaterThan),
                    ">=" if numeric => (Type::Boolean, BinaryOperator::GreaterOrEqual),
                    "+" if numeric => (lhs.ty.clone(), BinaryOperator::Add),
                    "-" if numeric => (lhs.ty.clone(), BinaryOperator::Subtract),
                    "*" if numeric => (lhs.ty.clone(), BinaryOperator::Multiply),
                    "/" if matches!(lhs.ty, Type::Float { bits: 32 | 64 }) => {
                        (lhs.ty.clone(), BinaryOperator::Divide)
                    }
                    _ => {
                        return Err(self.fail(
                            node,
                            format!("unsupported C# operation {op:?} on {:?}", lhs.ty),
                        ));
                    }
                };
                (
                    out_ty,
                    ExpressionKind::Binary {
                        operator,
                        left: Box::new(lhs),
                        right: Box::new(rhs),
                    },
                )
            }
            "invocation_expression" => {
                let fun = required(node, "function").map_err(|e| self.fail(node, e))?;
                let name = text(fun, self.source);
                let argument_list = required(node, "arguments").map_err(|e| self.fail(node, e))?;
                let mut arguments = Vec::new();
                for arg in named(argument_list) {
                    if arg.kind() != "argument" || arg.child_by_field_name("name").is_some() {
                        return Err(self.fail(
                            arg,
                            "named/out/ref/optional arguments require C# overload resolution",
                        ));
                    }
                    let actual = named(arg);
                    if actual.len() != 1
                        || text(arg, self.source).trim_start().starts_with("ref ")
                        || text(arg, self.source).trim_start().starts_with("out ")
                        || text(arg, self.source).trim_start().starts_with("in ")
                    {
                        return Err(self.fail(
                            arg,
                            "only one positional by-value primitive argument is supported",
                        ));
                    }
                    arguments.push(self.expression(actual[0])?);
                }
                let (symbol, returns, parameters) = if name == "float.IsNaN" {
                    if arguments.len() != 1 || arguments[0].ty != (Type::Float { bits: 32 }) {
                        return Err(
                            self.fail(node, "float.IsNaN requires one exact C# float (f32)")
                        );
                    }
                    self.used_nan = true;
                    (
                        SymbolId(NAN_SYMBOL.into()),
                        Type::Boolean,
                        vec![Type::Float { bits: 32 }],
                    )
                } else if fun.kind() == "member_access_expression" {
                    let qualifier_node =
                        required(fun, "expression").map_err(|e| self.fail(fun, e))?;
                    let member_node = required(fun, "name").map_err(|e| self.fail(fun, e))?;
                    if !matches!(qualifier_node.kind(), "identifier" | "qualified_name")
                        || self
                            .bindings
                            .contains_key(text(qualifier_node, self.source))
                    {
                        return Err(self.fail(
                            fun,
                            "instance/dynamic C# member call cannot be bound as a static class",
                        ));
                    }
                    let caller_name = text(qualifier_node, self.source);
                    let full_class = if caller_name.contains('.') || self.namespace.is_empty() {
                        caller_name.to_owned()
                    } else {
                        format!("{}.{}", self.namespace, caller_name)
                    };
                    let member_name = text(member_node, self.source);
                    let full_key = format!("{full_class}.{member_name}");
                    let signature = self.external_calls.get(&full_key)
                        .ok_or_else(|| self.fail(fun,
                            format!("unresolved C# static target {full_key:?}; no blind method dispatch")))?
                        .clone();
                    if signature.symbol.0 == self.owner {
                        return Err(
                            self.fail(node, "recursive C# call requires cycle/termination review")
                        );
                    }
                    if arguments.len() != signature.parameters.len()
                        || arguments
                            .iter()
                            .zip(&signature.parameters)
                            .any(|(a, p)| a.ty != p.ty)
                    {
                        return Err(self.fail(node,
                            "cross-file C# static method needs exact primitive argument types and arity"));
                    }
                    (
                        signature.symbol,
                        signature.returns,
                        signature.parameters.iter().map(|p| p.ty.clone()).collect(),
                    )
                } else if fun.kind() == "identifier" && !self.bindings.contains_key(name) {
                    let signature = self
                        .calls
                        .get(name)
                        .ok_or_else(|| {
                            self.fail(
                                fun,
                                "unresolved or external C# call; same-class static functions only",
                            )
                        })?
                        .clone();
                    if signature.symbol.0 == self.owner {
                        return Err(self.fail(
                            node,
                            "recursive C# static calls require stack/termination semantics review",
                        ));
                    }
                    if arguments.len() != signature.parameters.len() {
                        return Err(self.fail(node, "C# static function call arity mismatch"));
                    }
                    for (actual, expected) in arguments.iter().zip(&signature.parameters) {
                        if actual.ty != expected.ty {
                            return Err(self.fail(
                                node,
                                "C# static call has no exact primitive overload match",
                            ));
                        }
                    }
                    (
                        signature.symbol,
                        signature.returns,
                        signature.parameters.iter().map(|p| p.ty.clone()).collect(),
                    )
                } else {
                    return Err(self.fail(
                        fun,
                        "dynamic/member/external calls are not mapped to native Rust",
                    ));
                };
                (
                    returns.clone(),
                    ExpressionKind::Call {
                        callee: Box::new(Expression {
                            span: span(self.path, fun),
                            ty: Type::Function {
                                parameters,
                                returns: Box::new(returns),
                                is_async: false,
                            },
                            effects: EffectSummary::pure(),
                            kind: ExpressionKind::Reference { symbol },
                        }),
                        arguments,
                    },
                )
            }
            _ => return Err(self.fail(node, format!("unsupported C# expression {kind}"))),
        };
        Ok(Expression {
            span: span(self.path, node),
            ty,
            effects: EffectSummary::pure(),
            kind: expr,
        })
    }

    fn local_declaration(&mut self, declaration: Node<'_>) -> Result<StatementKind, Unsupported> {
        let dtype = text(
            required(declaration, "type").map_err(|e| self.fail(declaration, e))?,
            self.source,
        );
        let decls = named(declaration)
            .into_iter()
            .filter(|c| c.kind() == "variable_declarator")
            .collect::<Vec<_>>();
        if decls.len() != 1 {
            return Err(self.fail(declaration, "only one initialized local supported"));
        }
        let var = decls[0];
        let name_node = required(var, "name").map_err(|e| self.fail(var, e))?;
        let name = text(name_node, self.source);
        if !ident(name) || self.bindings.contains_key(name) {
            return Err(self.fail(var, "duplicate or invalid local variable identifier"));
        }
        let value_node = named(var)
            .into_iter()
            .find(|n| n.id() != name_node.id())
            .ok_or_else(|| self.fail(var, "local initializer required"))?;
        let value = self.expression(value_node)?;
        let ty = if dtype == "var" {
            value.ty.clone()
        } else {
            primitive(dtype).map_err(|e| self.fail(declaration, e))?
        };
        if ty != value.ty {
            return Err(self.fail(var, "implicit numeric conversion of local unsupported"));
        }
        self.scope_id += 1;
        let symbol = SymbolId(format!("{}::local:{}:{}", self.owner, self.scope_id, name));
        self.bindings.insert(
            name.into(),
            Binding {
                symbol: symbol.clone(),
                ty: ty.clone(),
            },
        );
        Ok(StatementKind::Let {
            symbol,
            ty,
            value: Some(value),
            mutable: false,
        })
    }

    fn plain_assignment(&mut self, assignment: Node<'_>) -> Result<StatementKind, Unsupported> {
        if assignment.kind() != "assignment_expression" {
            return Err(self.fail(assignment, "only a plain local assignment is supported"));
        }
        let op = required(assignment, "operator").map_err(|e| self.fail(assignment, e))?;
        if text(op, self.source) != "=" {
            return Err(self.fail(
                op,
                "compound C# assignment needs a separate evaluation policy",
            ));
        }
        let lhs = required(assignment, "left").map_err(|e| self.fail(assignment, e))?;
        if lhs.kind() != "identifier" {
            return Err(self.fail(lhs, "field/property/index assignment not supported"));
        }
        let target = self.expression(lhs)?;
        let rhs = required(assignment, "right").map_err(|e| self.fail(assignment, e))?;
        let value = self.expression(rhs)?;
        if target.ty != value.ty {
            return Err(self.fail(
                assignment,
                "C# assignment requires explicit matching primitive types",
            ));
        }
        Ok(StatementKind::Assign { target, value })
    }

    fn statements(&mut self, node: Node<'_>) -> Result<Vec<Statement>, Unsupported> {
        if node.kind() == "block" {
            let outer = self.bindings.clone();
            let mut statements = Vec::new();
            for child in named(node) {
                if child.kind() == "comment" {
                    continue;
                }
                if child.kind() == "block" {
                    let inner = self.statements(child)?;
                    statements.push(Statement {
                        span: span(self.path, child),
                        effects: EffectSummary::pure(),
                        kind: StatementKind::Block { statements: inner },
                    });
                } else {
                    statements.extend(self.statements(child)?);
                }
            }
            self.bindings = outer;
            return Ok(statements);
        }
        let kind = match node.kind() {
            "return_statement" => {
                let expr = named(node)
                    .into_iter()
                    .next()
                    .ok_or_else(|| self.fail(node, "void return unsupported"))?;
                let expr = self.expression(expr)?;
                if expr.ty != self.returns {
                    return Err(self.fail(
                        node,
                        format!(
                            "return type mismatch: expected {:?}, got {:?}",
                            self.returns, expr.ty
                        ),
                    ));
                }
                StatementKind::Return { value: Some(expr) }
            }
            "if_statement" => {
                let condition =
                    self.expression(required(node, "condition").map_err(|e| self.fail(node, e))?)?;
                if condition.ty != Type::Boolean {
                    return Err(self.fail(
                        node,
                        "if condition must be bool (no implicit C# truthiness)",
                    ));
                }
                let consequence = required(node, "consequence").map_err(|e| self.fail(node, e))?;
                let before = self.bindings.clone();
                let then_branch = self.statements(consequence)?;
                self.bindings = before.clone();
                let else_branch = match node.child_by_field_name("alternative") {
                    Some(alt) => self.statements(alt)?,
                    None => Vec::new(),
                };
                self.bindings = before;
                StatementKind::If {
                    condition,
                    then_branch,
                    else_branch,
                }
            }
            "while_statement" => {
                let cond_node = required(node, "condition").map_err(|e| self.fail(node, e))?;
                let condition = self.expression(cond_node)?;
                if condition.ty != Type::Boolean {
                    return Err(self.fail(cond_node, "while condition must be a C# bool"));
                }
                let before = self.bindings.clone();
                let body_node = required(node, "body").map_err(|e| self.fail(node, e))?;
                let body = self.statements(body_node)?;
                self.bindings = before;
                StatementKind::While { condition, body }
            }
            "for_statement" => {
                let outer = self.bindings.clone();
                let mut cursor = node.walk();
                let inits = node
                    .children_by_field_name("initializer", &mut cursor)
                    .filter(|n| n.is_named())
                    .collect::<Vec<_>>();
                if inits.len() != 1 || inits[0].kind() != "variable_declaration" {
                    return Err(
                        self.fail(node, "for requires exactly one initialized primitive local")
                    );
                }
                let init = inits[0];
                let initializer = Statement {
                    span: span(self.path, init),
                    effects: EffectSummary::pure(),
                    kind: self.local_declaration(init)?,
                };
                let cond_node = required(node, "condition").map_err(|e| self.fail(node, e))?;
                let condition = self.expression(cond_node)?;
                if condition.ty != Type::Boolean {
                    return Err(self.fail(cond_node, "for condition must be a C# bool"));
                }
                let mut cursor = node.walk();
                let updates = node
                    .children_by_field_name("update", &mut cursor)
                    .filter(|n| n.is_named())
                    .collect::<Vec<_>>();
                if updates.len() != 1 {
                    return Err(self.fail(node, "for requires one plain assignment update"));
                }
                let update = updates[0];
                let step = Statement {
                    span: span(self.path, update),
                    effects: EffectSummary::pure(),
                    kind: self.plain_assignment(update)?,
                };
                let body_node = required(node, "body").map_err(|e| self.fail(node, e))?;
                let body = self.statements(body_node)?;
                self.bindings = outer;
                StatementKind::For {
                    initializer: Some(Box::new(initializer)),
                    condition: Some(condition),
                    step: Some(Box::new(step)),
                    body,
                }
            }
            "expression_statement" => {
                let assignment = named(node)
                    .into_iter()
                    .next()
                    .ok_or_else(|| self.fail(node, "empty expression statement"))?;
                if assignment.kind() != "assignment_expression" {
                    return Err(self.fail(
                        assignment,
                        "only local/parameter plain assignment statements are allowed",
                    ));
                }
                self.plain_assignment(assignment)?
            }
            "local_declaration_statement" => {
                let declaration = named(node)
                    .into_iter()
                    .find(|n| n.kind() == "variable_declaration")
                    .ok_or_else(|| self.fail(node, "missing local declaration"))?;
                self.local_declaration(declaration)?
            }
            _ => return Err(self.fail(node, format!("unsupported C# statement {}", node.kind()))),
        };
        Ok(vec![Statement {
            span: span(self.path, node),
            effects: EffectSummary::pure(),
            kind,
        }])
    }
}

fn all_paths_return(stmts: &[Statement]) -> bool {
    stmts.iter().any(|s| match &s.kind {
        StatementKind::Return { .. } => true,
        StatementKind::If {
            then_branch,
            else_branch,
            ..
        } => all_paths_return(then_branch) && all_paths_return(else_branch),
        StatementKind::Block { statements } => all_paths_return(statements),
        _ => false,
    })
}

fn signature(
    path: &str,
    source: &str,
    namespace: &str,
    class: &str,
    node: Node<'_>,
) -> Result<StaticSignature, Unsupported> {
    let mods = named(node)
        .into_iter()
        .filter(|n| n.kind() == "modifier")
        .map(|n| text(n, source))
        .collect::<BTreeSet<_>>();
    if mods != BTreeSet::from(["public", "static"]) {
        return Err(unsupported(
            path,
            node,
            "only public static non-async, non-generic methods supported",
        ));
    }
    if node.child_by_field_name("type_parameters").is_some() {
        return Err(unsupported(path, node, "generic methods unsupported"));
    }
    let name_node = required(node, "name").map_err(|e| unsupported(path, node, e))?;
    let name = text(name_node, source);
    if !ident(name) {
        return Err(unsupported(
            path,
            name_node,
            "unsafe/unsupported Rust identifier",
        ));
    }
    let return_node = required(node, "returns").map_err(|e| unsupported(path, node, e))?;
    let returns =
        primitive(text(return_node, source)).map_err(|e| unsupported(path, return_node, e))?;
    let param_list = required(node, "parameters").map_err(|e| unsupported(path, node, e))?;
    let mut parameters = Vec::new();
    let mut seen_names = BTreeSet::new();
    let mut signature_types = Vec::new();
    for param in named(param_list) {
        if param.kind() != "parameter"
            || named(param)
                .iter()
                .any(|child| matches!(child.kind(), "modifier" | "attribute_list"))
            || text(param, source).contains('=')
            || text(param, source)
                .split_whitespace()
                .any(|word| matches!(word, "ref" | "out" | "in" | "params" | "this"))
        {
            return Err(unsupported(
                path,
                param,
                "parameter attrs/default/ref/out/in/params unsupported",
            ));
        }
        let pname_node = required(param, "name").map_err(|e| unsupported(path, param, e))?;
        let pname = text(pname_node, source);
        if !ident(pname) || !seen_names.insert(pname) {
            return Err(unsupported(
                path,
                param,
                "duplicate or invalid parameter name",
            ));
        }
        let ty_node = required(param, "type").map_err(|e| unsupported(path, param, e))?;
        let ty = primitive(text(ty_node, source)).map_err(|e| unsupported(path, ty_node, e))?;
        signature_types.push(text(ty_node, source).to_owned());
        let symbol = SymbolId(format!("{path}::{namespace}.{class}.{name}::param:{pname}"));
        parameters.push(Parameter {
            symbol,
            name: pname.into(),
            span: span(path, param),
            ty,
        });
    }
    Ok(StaticSignature {
        name: name.into(),
        symbol: SymbolId(format!(
            "{path}::{namespace}.{class}.{name}({})",
            signature_types.join(",")
        )),
        returns,
        parameters,
    })
}

fn method(
    path: &str,
    source: &str,
    node: Node<'_>,
    sig: &StaticSignature,
    namespace: &str,
    calls: &BTreeMap<String, StaticSignature>,
    external_calls: &BTreeMap<String, StaticSignature>,
) -> Result<(Function, bool), Unsupported> {
    let body = required(node, "body").map_err(|e| unsupported(path, node, e))?;
    if body.kind() != "block" {
        return Err(unsupported(
            path,
            body,
            "expression-bodied and extern methods unsupported",
        ));
    }
    let bindings = sig
        .parameters
        .iter()
        .map(|param| {
            (
                param.name.clone(),
                Binding {
                    symbol: param.symbol.clone(),
                    ty: param.ty.clone(),
                },
            )
        })
        .collect();
    let mut lowerer = Lowerer {
        path,
        source,
        owner: sig.symbol.0.clone(),
        namespace: namespace.into(),
        returns: sig.returns.clone(),
        bindings,
        calls: calls.clone(),
        external_calls: external_calls.clone(),
        used_nan: false,
        scope_id: 0,
    };
    let statements = lowerer.statements(body)?;
    if statements.is_empty() || !all_paths_return(&statements) {
        return Err(unsupported(path, body, "function must return on all paths"));
    }
    Ok((
        Function {
            symbol: sig.symbol.clone(),
            name: sig.name.clone(),
            span: span(path, node),
            parameters: sig.parameters.clone(),
            returns: sig.returns.clone(),
            body: statements,
            is_async: false,
            effects: EffectSummary::pure(),
        },
        lowerer.used_nan,
    ))
}

fn nan_intrinsic(path: &str, origin: Node<'_>) -> Function {
    let at = span(path, origin);
    let parameter_symbol = SymbolId(format!("{}::value", NAN_SYMBOL));
    let input = || Expression {
        span: at.clone(),
        ty: Type::Float { bits: 32 },
        effects: EffectSummary::pure(),
        kind: ExpressionKind::Reference {
            symbol: parameter_symbol.clone(),
        },
    };
    Function {
        symbol: SymbolId(NAN_SYMBOL.into()),
        name: "__rustify_f32_is_nan".into(),
        span: at.clone(),
        parameters: vec![Parameter {
            symbol: parameter_symbol.clone(),
            name: "value".into(),
            span: at.clone(),
            ty: Type::Float { bits: 32 },
        }],
        returns: Type::Boolean,
        body: vec![Statement {
            span: at.clone(),
            effects: EffectSummary::pure(),
            kind: StatementKind::Return {
                value: Some(Expression {
                    span: at.clone(),
                    ty: Type::Boolean,
                    effects: EffectSummary::pure(),
                    kind: ExpressionKind::Binary {
                        operator: BinaryOperator::NotEqual,
                        left: Box::new(input()),
                        right: Box::new(input()),
                    },
                }),
            },
        }],
        is_async: false,
        effects: EffectSummary::pure(),
    }
}

fn collect(
    context: (&str, &str, Node<'_>, &str),
    discovered: &mut usize,
    functions: &mut Vec<Function>,
    blockers: &mut Vec<Unsupported>,
    needs_nan: &mut bool,
    seen: &mut BTreeSet<String>,
    external_calls: &BTreeMap<String, StaticSignature>,
) {
    let (path, source, parent, namespace) = context;
    let mut local_namespace = namespace.to_owned();
    for node in named(parent) {
        match node.kind() {
            "comment" => {}
            "using_directive" => {
                let directive = text(node, source);
                if directive.contains("using static ") || directive.contains('=') {
                    blockers.push(unsupported(
                        path,
                        node,
                        "using aliases/statics require exact symbol resolution",
                    ));
                }
            }
            "file_scoped_namespace_declaration" => {
                local_namespace = node
                    .child_by_field_name("name")
                    .map(|n| text(n, source).to_owned())
                    .unwrap_or_default();
            }
            "namespace_declaration" => {
                if let (Some(name), Some(body)) = (
                    node.child_by_field_name("name"),
                    node.child_by_field_name("body"),
                ) {
                    let next = if local_namespace.is_empty() {
                        text(name, source).into()
                    } else {
                        format!("{}.{}", local_namespace, text(name, source))
                    };
                    collect(
                        (path, source, body, &next),
                        discovered,
                        functions,
                        blockers,
                        needs_nan,
                        seen,
                        external_calls,
                    );
                } else {
                    blockers.push(unsupported(path, node, "invalid namespace declaration"));
                }
            }
            "class_declaration" => {
                let mods = named(node)
                    .into_iter()
                    .filter(|n| n.kind() == "modifier")
                    .map(|n| text(n, source))
                    .collect::<BTreeSet<_>>();
                if mods != BTreeSet::from(["public", "static"])
                    || named(node).iter().any(|n| {
                        matches!(
                            n.kind(),
                            "base_list" | "type_parameter_list" | "attribute_list"
                        )
                    })
                {
                    blockers.push(unsupported(
                        path,
                        node,
                        "only public static classes without inheritance/attrs/generics supported",
                    ));
                    continue;
                }
                let Some(class_name) = node.child_by_field_name("name") else {
                    blockers.push(unsupported(path, node, "class name missing"));
                    continue;
                };
                let Some(body) = node.child_by_field_name("body") else {
                    blockers.push(unsupported(path, node, "class declaration body missing"));
                    continue;
                };
                let class = text(class_name, source);
                if !ident(class) {
                    blockers.push(unsupported(path, class_name, "invalid class name"));
                    continue;
                }
                let mut methods = BTreeMap::<usize, StaticSignature>::new();
                let mut calls = BTreeMap::<String, StaticSignature>::new();
                for member in named(body) {
                    if member.kind() != "method_declaration" {
                        continue;
                    }
                    match signature(path, source, &local_namespace, class, member) {
                        Ok(sig) => {
                            if calls.contains_key(&sig.name) {
                                blockers.push(unsupported(path, member,
                                    "overloaded/duplicate C# methods need exact overload resolution"));
                            } else {
                                methods.insert(member.start_byte(), sig.clone());
                                calls.insert(sig.name.clone(), sig);
                            }
                        }
                        Err(error) => blockers.push(error),
                    }
                }
                for member in named(body) {
                    if member.kind() == "comment" {
                        continue;
                    }
                    *discovered += 1;
                    if member.kind() != "method_declaration" {
                        blockers.push(unsupported(
                            path,
                            member,
                            "only standalone static methods supported in class",
                        ));
                        continue;
                    }
                    let Some(sig) = methods.get(&member.start_byte()) else {
                        continue;
                    };
                    match method(
                        path,
                        source,
                        member,
                        sig,
                        &local_namespace,
                        &calls,
                        external_calls,
                    ) {
                        Ok((f, has_nan)) => {
                            if !seen.insert(f.name.clone()) {
                                blockers.push(unsupported(
                                    path,
                                    member,
                                    "duplicate native Rust function name across classes",
                                ));
                            } else {
                                *needs_nan |= has_nan;
                                functions.push(f);
                            }
                        }
                        Err(error) => blockers.push(error),
                    }
                }
            }
            "preproc_if" | "preproc_define" | "preproc_region" | "preproc_endif" => {
                blockers.push(unsupported(
                    path,
                    node,
                    "C# preprocessing needs configuration-aware analysis",
                ));
            }
            other => blockers.push(unsupported(
                path,
                node,
                format!("unsupported compilation member {other}"),
            )),
        }
    }
}

#[must_use]
pub fn analyze_source(path: &str, source: &str) -> CsharpReport {
    analyze_source_with_symbols(path, source, &BTreeMap::new())
}

pub(crate) fn analyze_source_with_symbols(
    path: &str,
    source: &str,
    external_calls: &BTreeMap<String, StaticSignature>,
) -> CsharpReport {
    let mut blockers = Vec::new();
    let mut functions = Vec::new();
    let mut discovered = 0;
    let mut needs_nan = false;
    let mut seen = BTreeSet::new();
    if !path.ends_with(".cs") || path.is_empty() {
        blockers.push(Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "source".into(),
            reason: "only .cs input accepted".into(),
        });
    } else if source.len() > 1024 * 1024 {
        blockers.push(Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "source".into(),
            reason: "C# slice source exceeds 1 MiB".into(),
        });
    } else {
        let mut parser = Parser::new();
        if parser
            .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
            .is_err()
        {
            blockers.push(Unsupported {
                span: SourceSpan {
                    file: path.into(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                construct: "parser".into(),
                reason: "C# grammar unavailable".into(),
            });
        } else if let Some(tree) = parser.parse(source, None) {
            let root = tree.root_node();
            if root.has_error() {
                let mut bad = root;
                let mut stack = vec![root];
                while let Some(n) = stack.pop() {
                    if n.is_error() || n.is_missing() {
                        bad = n;
                        break;
                    }
                    stack.extend(named(n));
                }
                blockers.push(unsupported(
                    path,
                    bad,
                    "C# syntax has a parse error or missing token",
                ));
            } else {
                collect(
                    (path, source, root, ""),
                    &mut discovered,
                    &mut functions,
                    &mut blockers,
                    &mut needs_nan,
                    &mut seen,
                    external_calls,
                );
                if discovered == 0 && blockers.is_empty() {
                    blockers.push(unsupported(
                        path,
                        root,
                        "no supported public static C# methods found",
                    ));
                }
                if needs_nan {
                    functions.push(nan_intrinsic(path, root));
                }
            }
        } else {
            blockers.push(Unsupported {
                span: SourceSpan {
                    file: path.into(),
                    start: 0,
                    end: 0,
                    line: 1,
                    column: 1,
                },
                construct: "parser".into(),
                reason: "C# parsing failed".into(),
            });
        }
    }
    let lowered = functions
        .iter()
        .filter(|f| f.symbol.0 != NAN_SYMBOL)
        .count();
    let ir = Project {
        schema: UNIVERSAL_IR_SCHEMA.into(),
        root: ".".into(),
        coverage: UnitCoverage {
            discovered,
            classified: discovered,
            unsupported: blockers.len(),
        },
        modules: vec![Module {
            path: path.into(),
            language: SourceLanguage::Csharp,
            semantics: SourceSemantics {
                language: SourceLanguage::Csharp,
                numbers: NumberSemantics::StaticallyTyped,
                strings: StringSemantics::Utf16CodeUnits,
                errors: ErrorSemantics::Exceptions,
            },
            dependencies: vec![],
            exports: functions
                .iter()
                .filter(|f| f.symbol.0 != NAN_SYMBOL)
                .map(|f| f.symbol.clone())
                .collect(),
            functions,
            globals: vec![],
            effects: EffectSummary::pure(),
        }],
        assets: vec![],
        entrypoints: vec![],
        blockers: blockers.clone(),
        evidence: vec![Evidence {
            source_file: path.into(),
            source_fingerprint: "not-recorded".into(),
            rule_id: Some("csharp.pure-static-v0@1".into()),
            recording_ref: None,
            status: ProofStatus::Parsed,
        }],
    };
    CsharpReport {
        schema: CSHARP_SCHEMA,
        source: path.into(),
        discovered,
        lowered,
        blockers,
        ir,
        verified_against_original: false,
        native_compiler_checked: false,
    }
}

pub(crate) fn index_static_symbols(
    path: &str,
    source: &str,
) -> Result<Vec<(String, StaticSignature)>, Unsupported> {
    fn visit(
        path: &str,
        source: &str,
        parent: Node<'_>,
        namespace: &str,
        output: &mut Vec<(String, StaticSignature)>,
    ) -> Result<(), Unsupported> {
        let mut ns = namespace.to_owned();
        for node in named(parent) {
            match node.kind() {
                "file_scoped_namespace_declaration" => {
                    let name = required(node, "name").map_err(|e| unsupported(path, node, e))?;
                    ns = text(name, source).to_owned();
                }
                "namespace_declaration" => {
                    let name = required(node, "name").map_err(|e| unsupported(path, node, e))?;
                    let body = required(node, "body").map_err(|e| unsupported(path, node, e))?;
                    let next = if ns.is_empty() {
                        text(name, source).to_owned()
                    } else {
                        format!("{}.{}", ns, text(name, source))
                    };
                    visit(path, source, body, &next, output)?;
                }
                "class_declaration" => {
                    let mods = named(node)
                        .into_iter()
                        .filter(|n| n.kind() == "modifier")
                        .map(|n| text(n, source))
                        .collect::<BTreeSet<_>>();
                    if mods != BTreeSet::from(["public", "static"])
                        || named(node).iter().any(|n| {
                            matches!(
                                n.kind(),
                                "base_list" | "type_parameter_list" | "attribute_list"
                            )
                        })
                    {
                        continue;
                    }
                    let class_node =
                        required(node, "name").map_err(|e| unsupported(path, node, e))?;
                    let class = text(class_node, source);
                    let body = required(node, "body").map_err(|e| unsupported(path, node, e))?;
                    for m in named(body) {
                        if m.kind() != "method_declaration" {
                            continue;
                        }
                        let sig = signature(path, source, &ns, class, m)?;
                        let owner = if ns.is_empty() {
                            class.to_owned()
                        } else {
                            format!("{ns}.{class}")
                        };
                        output.push((format!("{owner}.{}", sig.name), sig));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|_| Unsupported {
            span: SourceSpan {
                file: path.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "parser".into(),
            reason: "C# grammar unavailable".into(),
        })?;
    let tree = parser.parse(source, None).ok_or_else(|| Unsupported {
        span: SourceSpan {
            file: path.into(),
            start: 0,
            end: 0,
            line: 1,
            column: 1,
        },
        construct: "parser".into(),
        reason: "C# parser failed".into(),
    })?;
    let root = tree.root_node();
    if root.has_error() {
        return Err(unsupported(
            path,
            root,
            "invalid C# syntax in workspace symbol pass",
        ));
    }
    let mut symbols = Vec::new();
    visit(path, source, root, "", &mut symbols)?;
    Ok(symbols)
}
