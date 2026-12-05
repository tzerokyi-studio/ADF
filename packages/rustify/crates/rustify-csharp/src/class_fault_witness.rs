use crate::{
    ClassOwnershipRequest, CsharpSourceUnit, ParityStep, VmCommand, VmValue,
    lower_reference_class_vm, replay_reference_class_vm, source_pair_fingerprint, vm_parity_steps,
};
use serde::Serialize;

pub const CLASS_FAULT_WITNESS_SCHEMA: &str = "rustify/csharp-class-fault-witness@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassFaultWitness {
    pub schema: &'static str,
    pub case_id: String,
    pub source_fingerprint: String,
    pub receiver_slot: String,
    pub field_name: String,
    pub terminal_index: usize,
    pub expected_fault: String,
    pub prefix: Vec<ParityStep>,
    pub runtime_model_fault_observed: bool,
    pub clr_exception_verified: bool,
    pub native_exception_verified: bool,
    pub native_ready: bool,
}

pub fn witness_terminal_null_read(
    case: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
    commands: &[VmCommand],
) -> Result<ClassFaultWitness, String> {
    if commands.len() < 2 || commands.len() > 256 {
        return Err(
            "fault witness needs 1..255 successful prefix steps and one terminal fault".into(),
        );
    }
    let Some(VmCommand::ReadField {
        receiver, field, ..
    }) = commands.last()
    else {
        return Err("only a terminal null receiver field read is modeled in C5.36".into());
    };
    let lowered = lower_reference_class_vm(case, sources, requests);
    if !lowered.executable_subset_lowered || !lowered.blockers.is_empty() {
        return Err(format!(
            "C5.36 class lowering denied: {:?}",
            lowered.blockers
        ));
    }
    let class = lowered.class.as_ref().ok_or("linked class missing")?;
    if field.starts_with("__property_") {
        return Err("synthetic auto-property backing cannot be used as a CLR field probe".into());
    }
    if !class.fields.iter().any(|member| member.name == *field) {
        return Err(format!(
            "terminal field {field:?} is not declared on the exact class"
        ));
    }
    let replay = replay_reference_class_vm(case, sources, requests, commands);
    let index = commands.len() - 1;
    let expected = format!("class_vm_command:{index}:null_reference");
    if replay.simulated
        || replay.observations.len() != index
        || replay.blockers.len() != 1
        || replay.blockers[0].construct != expected
    {
        return Err(format!(
            "terminal fault was not the exact observed VM null field read: {:?}",
            replay.blockers,
        ));
    }
    if replay.slots.get(receiver) != Some(&VmValue::Reference(None)) {
        return Err("terminal receiver is not a canonical null class handle".into());
    }
    let prefix_commands = &commands[..index];
    let prefix_replay = replay_reference_class_vm(case, sources, requests, prefix_commands);
    let prefix = vm_parity_steps(&prefix_replay, prefix_commands)?;
    if prefix.len() != index {
        return Err("VM prefix trace does not cover every successful command".into());
    }
    Ok(ClassFaultWitness {
        schema: CLASS_FAULT_WITNESS_SCHEMA,
        case_id: case.into(),
        source_fingerprint: source_pair_fingerprint(&sources[0].content, commands),
        receiver_slot: receiver.clone(),
        field_name: field.clone(),
        terminal_index: index,
        expected_fault: "null_reference".into(),
        prefix,
        runtime_model_fault_observed: true,
        clr_exception_verified: false,
        native_exception_verified: false,
        native_ready: false,
    })
}
