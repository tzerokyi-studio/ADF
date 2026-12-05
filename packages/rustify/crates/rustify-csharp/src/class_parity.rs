use crate::{VmCommand, VmReplayReport, VmValue};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const CLASS_PARITY_PROTOCOL: &str = "rustify/csharp-class-parity@1";
const MAX_STDOUT_BYTES: usize = 2 * 1024 * 1024;
const MAX_CASE_ID: usize = 128;
const MAX_STEPS: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParityStep {
    pub command_index: usize,
    pub operation: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ParsedParityTrace {
    pub declared_origin: String,
    pub case_id: String,
    pub source_fingerprint: String,
    pub steps: Vec<ParityStep>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ParityMismatch {
    pub code: String,
    pub command_index: Option<usize>,
    pub original: Option<ParityStep>,
    pub generated: Option<ParityStep>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassParityComparison {
    pub schema: &'static str,
    pub case_id: String,
    pub source_fingerprint: String,
    pub original: Option<ParsedParityTrace>,
    pub generated: Option<ParsedParityTrace>,
    pub structurally_valid: bool,
    pub observations_match: bool,
    pub mismatches: Vec<ParityMismatch>,
    pub clr_parity_verified: bool,
    pub compiler_evidence_present: bool,
    pub native_ready: bool,
}

fn issue(
    code: &str,
    index: Option<usize>,
    reason: impl Into<String>,
    a: Option<ParityStep>,
    b: Option<ParityStep>,
) -> ParityMismatch {
    ParityMismatch {
        code: code.into(),
        command_index: index,
        original: a,
        generated: b,
        reason: reason.into(),
    }
}

pub fn valid_case_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_CASE_ID
        && value.as_bytes()[0].is_ascii_alphanumeric()
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.'))
}

pub fn command_operation(command: &VmCommand) -> &'static str {
    match command {
        VmCommand::New { .. } => "new",
        VmCommand::NewInitialized { .. } => "new_initialized",
        VmCommand::Alias { .. } => "alias",
        VmCommand::Null { .. } => "null",
        VmCommand::Call { .. } => "call",
        VmCommand::ReadField { .. } => "read_field",
        VmCommand::WriteField { .. } => "write_field",
        VmCommand::ReadProperty { .. } => "read_property",
        VmCommand::WriteProperty { .. } => "write_property",
        VmCommand::ReferenceEquals { .. } => "reference_equals",
    }
}

pub fn source_pair_fingerprint(source: &str, script: &[VmCommand]) -> String {
    let script = serde_json::to_vec(script).unwrap_or_default();
    let mut h = 0xcbf29ce484222325_u64;
    for b in source
        .as_bytes()
        .iter()
        .copied()
        .chain([0_u8])
        .chain(script)
    {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("fnv1a64-v1:{h:016x}")
}

fn value_token(value: &VmValue, allocated: &BTreeMap<u64, usize>) -> Result<String, String> {
    match value {
        VmValue::Int32(v) => Ok(format!("i32:{v}")),
        VmValue::Boolean(v) => Ok(format!("bool:{v}")),
        VmValue::Void => Ok("void".into()),
        VmValue::Reference(None) => Ok("ref:null".into()),
        VmValue::Reference(Some(id)) => allocated
            .get(id)
            .map(|index| format!("ref:o{index}"))
            .ok_or_else(|| format!("reference ID {id} had no recorded allocation")),
    }
}

pub fn vm_parity_steps(
    report: &VmReplayReport,
    commands: &[VmCommand],
) -> Result<Vec<ParityStep>, String> {
    if !report.simulated
        || !report.blockers.is_empty()
        || report.observations.len() != commands.len()
        || commands.len() > MAX_STEPS
    {
        return Err("VM replay is partial/blocked or command count mismatched".into());
    }
    let mut allocated = BTreeMap::<u64, usize>::new();
    let mut next = 0_usize;
    let mut steps = Vec::with_capacity(commands.len());
    for (index, (command, event)) in commands.iter().zip(&report.observations).enumerate() {
        if event.command_index != index || event.operation != command_operation(command) {
            return Err(format!(
                "VM command {index} operation/index did not match input"
            ));
        }
        if let Some(VmValue::Reference(Some(id))) = &event.value {
            let allocating = matches!(
                command,
                VmCommand::New { .. } | VmCommand::NewInitialized { .. },
            );
            if allocated.contains_key(id) {
                if allocating {
                    return Err("VM new reused an already observed identity".into());
                }
            } else {
                if !allocating && !matches!(command, VmCommand::Call { .. }) {
                    return Err(format!(
                        "VM command {index} leaked an unregistered object identity",
                    ));
                }
                allocated.insert(*id, next);
                next += 1;
            }
        } else if matches!(
            command,
            VmCommand::New { .. } | VmCommand::NewInitialized { .. },
        ) {
            return Err(format!("VM new at {index} lacked an object identity"));
        }
        let Some(value) = &event.value else {
            return Err(format!("VM observation {index} missing a value"));
        };
        steps.push(ParityStep {
            command_index: index,
            operation: command_operation(command).into(),
            value: value_token(value, &allocated)?,
        });
    }
    Ok(steps)
}

fn check_token(token: &str) -> bool {
    if token == "void" || token == "ref:null" || matches!(token, "bool:true" | "bool:false") {
        return true;
    }
    if let Some(int) = token.strip_prefix("i32:") {
        return !int.starts_with('+')
            && int.parse::<i32>().is_ok()
            && int.parse::<i32>().is_ok_and(|n| n.to_string() == int);
    }
    if let Some(id) = token.strip_prefix("ref:o") {
        return !id.is_empty()
            && id.bytes().all(|b| b.is_ascii_digit())
            && id
                .parse::<usize>()
                .is_ok_and(|v| v.to_string() == id && v < MAX_STEPS);
    }
    false
}

fn parse(
    stdout: &str,
    case: &str,
    fingerprint: &str,
    expected_origin: &str,
    commands: &[VmCommand],
) -> Result<ParsedParityTrace, String> {
    if stdout.len() > MAX_STDOUT_BYTES || stdout.contains('\r') || stdout.contains('\0') {
        return Err("recording exceeds limit or contains CR/NUL bytes".into());
    }
    let lines = stdout.lines().collect::<Vec<_>>();
    if lines.len() != commands.len() + 1 || commands.len() > MAX_STEPS {
        return Err("recording must have exactly one header and one line per command".into());
    }
    let header = lines[0].split('|').collect::<Vec<_>>();
    if header.len() != 4
        || header[0] != CLASS_PARITY_PROTOCOL
        || header[1] != case
        || header[2] != fingerprint
        || header[3] != expected_origin
    {
        return Err("recording protocol/case/fingerprint/origin mismatch".into());
    }
    let mut result = ParsedParityTrace {
        declared_origin: expected_origin.into(),
        case_id: case.into(),
        source_fingerprint: fingerprint.into(),
        steps: Vec::new(),
    };
    for (index, (line, command)) in lines.iter().skip(1).zip(commands).enumerate() {
        let parts = line.split('|').collect::<Vec<_>>();
        if parts.len() != 3
            || parts[0].parse::<usize>().ok() != Some(index)
            || parts[0] != index.to_string()
            || parts[1] != command_operation(command)
            || !check_token(parts[2])
        {
            return Err(format!(
                "invalid operation, index or value token at command {index}"
            ));
        }
        let value = parts[2];
        match command {
            VmCommand::New { .. } if !value.starts_with("ref:o") => {
                return Err(format!(
                    "new at command {index} must return allocated handle"
                ));
            }
            VmCommand::Null { .. } if value != "ref:null" => {
                return Err(format!("null at command {index} must return null handle"));
            }
            VmCommand::ReferenceEquals { .. } if !value.starts_with("bool:") => {
                return Err(format!("identity comparison at {index} must return bool"));
            }
            _ => {}
        }
        result.steps.push(ParityStep {
            command_index: index,
            operation: parts[1].into(),
            value: value.into(),
        });
    }
    let mut objects = BTreeSet::<String>::new();
    let mut next = 0_usize;
    for (index, step) in result.steps.iter().enumerate() {
        if matches!(commands[index], VmCommand::New { .. }) {
            let expected = format!("ref:o{next}");
            if step.value != expected {
                return Err(format!("new at {index} must allocate canonical {expected}"));
            }
            objects.insert(expected);
            next += 1;
        } else if step.value.starts_with("ref:o") && !objects.contains(&step.value) {
            return Err(format!("unknown or future object identity at {index}"));
        }
    }
    Ok(result)
}

#[must_use]
pub fn compare_class_parity_stdout(
    case: &str,
    fingerprint: &str,
    commands: &[VmCommand],
    original_stdout: &str,
    generated_stdout: &str,
) -> ClassParityComparison {
    let mut result = ClassParityComparison {
        schema: CLASS_PARITY_PROTOCOL,
        case_id: case.into(),
        source_fingerprint: fingerprint.into(),
        original: None,
        generated: None,
        structurally_valid: false,
        observations_match: false,
        mismatches: Vec::new(),
        clr_parity_verified: false,
        compiler_evidence_present: false,
        native_ready: false,
    };
    if !valid_case_id(case)
        || fingerprint.len() != 27
        || !fingerprint.starts_with("fnv1a64-v1:")
        || !fingerprint[11..].bytes().all(|b| b.is_ascii_hexdigit())
        || commands.is_empty()
        || commands.len() > MAX_STEPS
    {
        result.mismatches.push(issue(
            "invalid_comparison_contract",
            None,
            "case ID, pairing checksum or command count is invalid",
            None,
            None,
        ));
        return result;
    }
    match parse(original_stdout, case, fingerprint, "clr", commands) {
        Ok(parsed) => result.original = Some(parsed),
        Err(e) => result
            .mismatches
            .push(issue("invalid_clr_recording", None, e, None, None)),
    }
    match parse(generated_stdout, case, fingerprint, "native", commands) {
        Ok(parsed) => result.generated = Some(parsed),
        Err(e) => result
            .mismatches
            .push(issue("invalid_native_recording", None, e, None, None)),
    }
    let (Some(original), Some(generated)) = (&result.original, &result.generated) else {
        return result;
    };
    result.structurally_valid = true;
    for (a, b) in original.steps.iter().zip(&generated.steps) {
        if a != b {
            result.mismatches.push(issue(
                "observable_mismatch",
                Some(a.command_index),
                "original C# and generated Rust observations differ",
                Some(a.clone()),
                Some(b.clone()),
            ));
        }
    }
    result.observations_match = result.mismatches.is_empty();
    result
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassParityTriangulation {
    pub schema: &'static str,
    pub comparison: ClassParityComparison,
    pub vm_model_steps: usize,
    pub original_vs_vm: Vec<ParityMismatch>,
    pub native_vs_vm: Vec<ParityMismatch>,
    pub vm_model_agrees_with_both: bool,
    pub independently_verified_clr_origin: bool,
    pub clr_parity_verified: bool,
    pub native_ready: bool,
}

fn model_differences(
    side: Option<&ParsedParityTrace>,
    expected: &[ParityStep],
    code: &str,
) -> Vec<ParityMismatch> {
    let Some(side) = side else {
        return vec![issue(
            code,
            None,
            "recording not structurally parseable",
            None,
            None,
        )];
    };
    if side.steps.len() != expected.len() {
        return vec![issue(
            code,
            None,
            "VM model has different number of commands",
            None,
            None,
        )];
    }
    let mut differences = Vec::new();
    for (source, model) in side.steps.iter().zip(expected) {
        if source != model {
            differences.push(issue(
                code,
                Some(model.command_index),
                "model and independently labeled transcript differ",
                Some(source.clone()),
                Some(model.clone()),
            ));
        }
    }
    differences
}

#[must_use]
pub fn triangulate_class_parity(
    comparison: ClassParityComparison,
    vm_model: &[ParityStep],
) -> ClassParityTriangulation {
    let original_vs_vm = model_differences(comparison.original.as_ref(), vm_model, "clr_vs_vm");
    let native_vs_vm = model_differences(comparison.generated.as_ref(), vm_model, "native_vs_vm");
    let vm_model_agrees_with_both = comparison.structurally_valid
        && !vm_model.is_empty()
        && original_vs_vm.is_empty()
        && native_vs_vm.is_empty();
    ClassParityTriangulation {
        schema: CLASS_PARITY_PROTOCOL,
        comparison,
        vm_model_steps: vm_model.len(),
        original_vs_vm,
        native_vs_vm,
        vm_model_agrees_with_both,
        independently_verified_clr_origin: false,
        clr_parity_verified: false,
        native_ready: false,
    }
}
