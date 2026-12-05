use crate::{ClassFaultWitness, ParityStep, VmCommand, command_operation, valid_case_id};
use serde::Serialize;
use std::collections::BTreeSet;

pub const CLASS_FAULT_PROTOCOL: &str = "rustify/csharp-class-fault@1";
const MAX_FAULT_STDOUT: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct FaultParsedTrace {
    pub declared_origin: String,
    pub steps: Vec<ParityStep>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FaultTraceMismatch {
    pub code: String,
    pub side: String,
    pub command_index: Option<usize>,
    pub expected: Option<String>,
    pub observed: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassFaultComparison {
    pub schema: &'static str,
    pub case_id: String,
    pub source_fingerprint: String,
    pub original: Option<FaultParsedTrace>,
    pub native: Option<FaultParsedTrace>,
    pub structurally_valid: bool,
    pub pair_observations_match: bool,
    pub model_witness_matches_both: bool,
    pub mismatches: Vec<FaultTraceMismatch>,
    pub independent_clr_origin_verified: bool,
    pub generated_rust_compiled: bool,
    pub clr_exception_parity_verified: bool,
    pub native_ready: bool,
}

fn mismatch(
    code: &str,
    side: &str,
    index: Option<usize>,
    expected: Option<String>,
    observed: Option<String>,
) -> FaultTraceMismatch {
    FaultTraceMismatch {
        code: code.into(),
        side: side.into(),
        command_index: index,
        expected,
        observed,
    }
}

fn valid_value(value: &str) -> bool {
    if matches!(value, "void" | "ref:null" | "bool:true" | "bool:false") {
        return true;
    }
    if let Some(raw) = value.strip_prefix("i32:") {
        return raw.parse::<i32>().is_ok_and(|n| n.to_string() == raw);
    }
    if let Some(raw) = value.strip_prefix("ref:o") {
        return raw
            .parse::<usize>()
            .is_ok_and(|n| n < 256 && n.to_string() == raw);
    }
    false
}

fn parse(
    source: &str,
    origin: &str,
    case: &str,
    fingerprint: &str,
    commands: &[VmCommand],
) -> Result<FaultParsedTrace, String> {
    if source.len() > MAX_FAULT_STDOUT || source.contains('\r') || source.contains('\0') {
        return Err("recording exceeded cap or contains CR/NUL".into());
    }
    let lines = source.lines().collect::<Vec<_>>();
    if lines.len() != commands.len() + 1 {
        return Err("recording needs exactly one header and one line per command".into());
    }
    let header = lines[0].split('|').collect::<Vec<_>>();
    if header.len() != 4
        || header[0] != CLASS_FAULT_PROTOCOL
        || header[1] != case
        || header[2] != fingerprint
        || header[3] != origin
    {
        return Err("unexpected case/fingerprint/protocol/origin declaration".into());
    }
    let mut steps = Vec::with_capacity(commands.len());
    let mut allocated = BTreeSet::<String>::new();
    let mut next_object = 0_usize;
    for (index, (line, command)) in lines.iter().skip(1).zip(commands).enumerate() {
        let parts = line.split('|').collect::<Vec<_>>();
        if parts.len() != 3
            || parts[0] != index.to_string()
            || parts[1] != command_operation(command)
        {
            return Err(format!("invalid command index or operation at {index}"));
        }
        let terminal = index + 1 == commands.len();
        if terminal {
            if !matches!(command, VmCommand::ReadField { .. }) || parts[2] != "fault:null_reference"
            {
                return Err(format!(
                    "terminal null dereference fault missing at {index}"
                ));
            }
        } else {
            if !valid_value(parts[2]) {
                return Err(format!("invalid success token at command {index}"));
            }
            match command {
                VmCommand::New { .. } | VmCommand::NewInitialized { .. } => {
                    let expected = format!("ref:o{next_object}");
                    if parts[2] != expected {
                        return Err(format!(
                            "new at {index} must mint the next logical object {expected}"
                        ));
                    }
                    allocated.insert(expected);
                    next_object += 1;
                }
                VmCommand::Call { .. }
                    if parts[2].starts_with("ref:o") && !allocated.contains(parts[2]) =>
                {
                    let expected = format!("ref:o{next_object}");
                    if parts[2] != expected {
                        return Err(format!(
                            "unregistered method result at {index} has out-of-order identity",
                        ));
                    }
                    allocated.insert(expected);
                    next_object += 1;
                }
                VmCommand::Null { .. } if parts[2] != "ref:null" => {
                    return Err(format!("null assignment at {index} did not produce null"));
                }
                VmCommand::Alias { .. } if !parts[2].starts_with("ref:") => {
                    return Err(format!("alias at {index} did not yield a reference"));
                }
                VmCommand::ReferenceEquals { .. } if !parts[2].starts_with("bool:") => {
                    return Err(format!("identity comparison at {index} did not yield bool"));
                }
                _ => {}
            }
            if parts[2].starts_with("ref:o") && !allocated.contains(parts[2]) {
                return Err(format!(
                    "command {index} used an unallocated logical object ID"
                ));
            }
        }
        steps.push(ParityStep {
            command_index: index,
            operation: parts[1].into(),
            value: parts[2].into(),
        });
    }
    Ok(FaultParsedTrace {
        declared_origin: origin.into(),
        steps,
    })
}

pub fn compare_class_fault_stdout(
    case: &str,
    fingerprint: &str,
    commands: &[VmCommand],
    witness: &ClassFaultWitness,
    original_stdout: &str,
    native_stdout: &str,
) -> ClassFaultComparison {
    let mut result = ClassFaultComparison {
        schema: CLASS_FAULT_PROTOCOL,
        case_id: case.into(),
        source_fingerprint: fingerprint.into(),
        original: None,
        native: None,
        structurally_valid: false,
        pair_observations_match: false,
        model_witness_matches_both: false,
        mismatches: Vec::new(),
        independent_clr_origin_verified: false,
        generated_rust_compiled: false,
        clr_exception_parity_verified: false,
        native_ready: false,
    };
    let fingerprint_ok = fingerprint.len() == 27
        && fingerprint.starts_with("fnv1a64-v1:")
        && fingerprint[11..].bytes().all(|b| b.is_ascii_hexdigit());
    if !valid_case_id(case)
        || !fingerprint_ok
        || case != witness.case_id
        || fingerprint != witness.source_fingerprint
        || commands.len() < 2
        || commands.len() > 256
        || witness.terminal_index != commands.len() - 1
        || witness.prefix.len() != witness.terminal_index
        || witness.expected_fault != "null_reference"
        || !witness.runtime_model_fault_observed
    {
        result.mismatches.push(mismatch(
            "invalid_fault_contract",
            "both",
            None,
            Some("strict C5.36 null-read witness and source pair".into()),
            None,
        ));
        return result;
    }
    match parse(original_stdout, "clr", case, fingerprint, commands) {
        Ok(parsed) => result.original = Some(parsed),
        Err(reason) => result.mismatches.push(mismatch(
            "invalid_clr_recording",
            "clr",
            None,
            None,
            Some(reason),
        )),
    }
    match parse(native_stdout, "native", case, fingerprint, commands) {
        Ok(parsed) => result.native = Some(parsed),
        Err(reason) => result.mismatches.push(mismatch(
            "invalid_native_recording",
            "native",
            None,
            None,
            Some(reason),
        )),
    }
    let (Some(original), Some(native)) = (&result.original, &result.native) else {
        return result;
    };
    result.structurally_valid = true;
    for (index, (left, right)) in original.steps.iter().zip(&native.steps).enumerate() {
        if left != right {
            result.mismatches.push(mismatch(
                "clr_native_observable_mismatch",
                "both",
                Some(index),
                Some(left.value.clone()),
                Some(right.value.clone()),
            ));
        }
    }
    result.pair_observations_match = original.steps == native.steps;
    for (side, observed) in [("clr", original), ("native", native)] {
        for (expected, step) in witness.prefix.iter().zip(&observed.steps) {
            if expected != step {
                result.mismatches.push(mismatch(
                    "vm_model_disagreement",
                    side,
                    Some(step.command_index),
                    Some(expected.value.clone()),
                    Some(step.value.clone()),
                ));
            }
        }
    }
    result.model_witness_matches_both =
        result.pair_observations_match && result.mismatches.is_empty();
    result
}
