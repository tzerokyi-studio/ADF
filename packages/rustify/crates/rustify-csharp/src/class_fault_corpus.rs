use crate::{
    ClassFaultWitness, ClassOwnershipRequest, CsharpSourceUnit, VmCommand, VmType,
    build_null_read_fault_harness, emit_reference_class_preview, lower_reference_class_vm,
    replay_reference_class_vm, source_pair_fingerprint, valid_case_id, witness_terminal_null_read,
};
use serde::Serialize;
use std::collections::BTreeSet;

pub const CLASS_FAULT_CORPUS_SCHEMA: &str = "rustify/csharp-class-fault-corpus@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassFaultProbe {
    pub case_id: String,
    pub field_name: String,
    pub scenario: Vec<VmCommand>,
    pub source_fingerprint: String,
    pub witness: ClassFaultWitness,
    pub clr_executed: bool,
    pub native_compiled: bool,
    pub parity_verified: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClassFaultCorpus {
    pub schema: &'static str,
    pub root: String,
    pub class_name: String,
    pub probes: Vec<ClassFaultProbe>,
    pub bounded_source_model: bool,
    pub native_ready: bool,
    pub original_vs_native_verified: bool,
}

fn target_slots(script: &[VmCommand]) -> BTreeSet<&str> {
    let mut result = BTreeSet::new();
    for command in script {
        match command {
            VmCommand::New { slot, .. }
            | VmCommand::NewInitialized { slot, .. }
            | VmCommand::Alias { slot, .. }
            | VmCommand::Null { slot } => {
                result.insert(slot.as_str());
            }
            VmCommand::Call { save_as, .. } => {
                if let Some(name) = save_as {
                    result.insert(name);
                }
            }
            VmCommand::ReadField { save_as, .. }
            | VmCommand::ReadProperty { save_as, .. }
            | VmCommand::ReferenceEquals { save_as, .. } => {
                result.insert(save_as);
            }
            VmCommand::WriteField { .. } | VmCommand::WriteProperty { .. } => {}
        }
    }
    result
}

pub fn generate_null_read_fault_probes(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
    base: &[VmCommand],
) -> Result<ClassFaultCorpus, String> {
    if !valid_case_id(root) || root.len() > 96 || sources.len() != 1 || base.len() > 254 {
        return Err("invalid fault corpus root or model/script size".into());
    }
    let lowered = lower_reference_class_vm(root, sources, requests);
    if !lowered.executable_subset_lowered || !lowered.blockers.is_empty() {
        return Err(format!(
            "C5.41 class source is not in bounded subset: {:?}",
            lowered.blockers
        ));
    }
    emit_reference_class_preview(&lowered)?;
    let class = lowered.class.as_ref().ok_or("C5.41 class IR missing")?;
    if class.fields.is_empty() || class.fields.len() > 32 {
        return Err("C5.41 requires 1..=32 primitive fields".into());
    }
    let replay = replay_reference_class_vm(root, sources, requests, base);
    if !replay.simulated || !replay.blockers.is_empty() {
        return Err("base scenario is not a completed VM prefix".into());
    }
    let used = target_slots(base);
    let mut probes = Vec::with_capacity(class.fields.len());
    for (index, field) in class.fields.iter().enumerate() {
        if field.name.starts_with("__property_") {
            continue;
        }
        if !matches!(field.ty, VmType::Int32 | VmType::Boolean) {
            return Err("fault corpus cannot infer CLR GC/properties from class fields".into());
        }
        let null_slot = format!("RustifyNullProbe{index}");
        let result_slot = format!("RustifyFaultResult{index}");
        if used.contains(null_slot.as_str()) || used.contains(result_slot.as_str()) {
            return Err("reserved deterministic fault-probe slot collides with scenario".into());
        }
        let case_id = format!("{root}-null-{index}");
        let mut script = base.to_vec();
        script.push(VmCommand::Null {
            slot: null_slot.clone(),
        });
        script.push(VmCommand::ReadField {
            receiver: null_slot,
            field: field.name.clone(),
            save_as: result_slot,
        });
        let witness = witness_terminal_null_read(&case_id, sources, requests, &script)?;
        build_null_read_fault_harness(&case_id, sources, requests, &script)?;
        probes.push(ClassFaultProbe {
            case_id,
            field_name: field.name.clone(),
            source_fingerprint: source_pair_fingerprint(&sources[0].content, &script),
            scenario: script,
            witness,
            clr_executed: false,
            native_compiled: false,
            parity_verified: false,
        });
    }
    Ok(ClassFaultCorpus {
        schema: CLASS_FAULT_CORPUS_SCHEMA,
        root: root.into(),
        class_name: class.qualified_name.clone(),
        probes,
        bounded_source_model: true,
        native_ready: false,
        original_vs_native_verified: false,
    })
}
