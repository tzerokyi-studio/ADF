use crate::{
    ClassOwnershipRequest, ClassVm, CsharpSourceUnit, VmEvent, VmFault, VmValue,
    lower_reference_class_vm,
};
use rustify_core::ir::{SourceSpan, Unsupported};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const CLASS_VM_REPLAY_SCHEMA: &str = "rustify/csharp-class-vm-replay@1";
const MAX_COMMANDS: usize = 256;
const MAX_SLOTS: usize = 512;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum VmInput {
    Int32 { value: i32 },
    Boolean { value: bool },
    Slot { name: String },
    Null,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum VmCommand {
    New {
        slot: String,
        args: Vec<VmInput>,
    },
    NewInitialized {
        slot: String,
        args: Vec<VmInput>,
        initializers: Vec<VmInitializer>,
    },
    Alias {
        source: String,
        slot: String,
    },
    Null {
        slot: String,
    },
    Call {
        receiver: String,
        method: String,
        #[serde(default)]
        args: Vec<VmInput>,
        save_as: Option<String>,
    },
    ReadField {
        receiver: String,
        field: String,
        save_as: String,
    },
    WriteField {
        receiver: String,
        field: String,
        value: VmInput,
    },
    ReadProperty {
        receiver: String,
        property: String,
        save_as: String,
    },
    WriteProperty {
        receiver: String,
        property: String,
        value: VmInput,
    },
    ReferenceEquals {
        left: String,
        right: String,
        save_as: String,
    },
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum VmInitializer {
    Field { name: String, value: VmInput },
    Property { name: String, value: VmInput },
}

#[derive(Debug, Clone, Serialize)]
pub struct VmObservation {
    pub command_index: usize,
    pub operation: String,
    pub value: Option<VmValue>,
}

#[derive(Debug, Clone, Serialize)]
pub struct VmReplayReport {
    pub schema: &'static str,
    pub root: String,
    pub class_name: Option<String>,
    pub source_lowered: bool,
    pub simulated: bool,
    pub observations: Vec<VmObservation>,
    pub slots: BTreeMap<String, VmValue>,
    pub trace: Vec<VmEvent>,
    pub heap_object_count: usize,
    pub blockers: Vec<Unsupported>,
    pub native_ready: bool,
    pub verified_against_original: bool,
    pub native_compiler_checked: bool,
}

fn fault(root: &str, index: usize, vm: VmFault) -> Unsupported {
    Unsupported {
        span: SourceSpan {
            file: root.into(),
            start: 0,
            end: 0,
            line: 1,
            column: 1,
        },
        construct: format!("class_vm_command:{index}:{}", vm.code),
        reason: vm.reason,
    }
}

fn validate_slot(name: &str) -> Result<(), VmFault> {
    if name.is_empty()
        || name.len() > 128
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        || name.as_bytes()[0].is_ascii_digit()
    {
        return Err(VmFault {
            code: "invalid_slot".into(),
            reason: format!("unsafe or invalid scenario slot name {name:?}"),
        });
    }
    Ok(())
}

fn register_slot(
    slots: &mut BTreeMap<String, VmValue>,
    slot: &str,
    value: VmValue,
) -> Result<(), VmFault> {
    validate_slot(slot)?;
    if slots.len() >= MAX_SLOTS || slots.contains_key(slot) {
        return Err(VmFault {
            code: "duplicate_or_full_slot".into(),
            reason: format!("slot {slot} already exists or scenario cap reached"),
        });
    }
    slots.insert(slot.into(), value);
    Ok(())
}

fn value_of(slots: &BTreeMap<String, VmValue>, name: &str) -> Result<VmValue, VmFault> {
    validate_slot(name)?;
    slots.get(name).cloned().ok_or_else(|| VmFault {
        code: "unknown_slot".into(),
        reason: format!("unbound scenario slot {name}"),
    })
}

fn reference(slots: &BTreeMap<String, VmValue>, name: &str) -> Result<Option<u64>, VmFault> {
    match value_of(slots, name)? {
        VmValue::Reference(id) => Ok(id),
        _ => Err(VmFault {
            code: "nonreference_slot".into(),
            reason: format!("slot {name} does not contain a class handle"),
        }),
    }
}

fn resolve(slots: &BTreeMap<String, VmValue>, input: &VmInput) -> Result<VmValue, VmFault> {
    match input {
        VmInput::Int32 { value } => Ok(VmValue::Int32(*value)),
        VmInput::Boolean { value } => Ok(VmValue::Boolean(*value)),
        VmInput::Slot { name } => value_of(slots, name),
        VmInput::Null => Ok(VmValue::Reference(None)),
    }
}

fn run(
    vm: &mut ClassVm,
    slots: &mut BTreeMap<String, VmValue>,
    command: &VmCommand,
) -> Result<Option<VmValue>, VmFault> {
    match command {
        VmCommand::New { slot, args } => {
            validate_slot(slot)?;
            if slots.len() >= MAX_SLOTS || slots.contains_key(slot) {
                return Err(VmFault {
                    code: "duplicate_or_full_slot".into(),
                    reason: format!("slot {slot} already allocated or limit reached"),
                });
            }
            if args.len() > 16 {
                return Err(VmFault {
                    code: "too_many_args".into(),
                    reason: "at most 16 parameters".into(),
                });
            }
            let args = args
                .iter()
                .map(|v| resolve(slots, v))
                .collect::<Result<Vec<_>, _>>()?;
            let handle = VmValue::Reference(Some(vm.allocate(&args)?));
            register_slot(slots, slot, handle.clone())?;
            Ok(Some(handle))
        }
        VmCommand::NewInitialized {
            slot,
            args,
            initializers,
        } => {
            validate_slot(slot)?;
            if slots.len() >= MAX_SLOTS
                || slots.contains_key(slot)
                || args.len() > 16
                || initializers.is_empty()
                || initializers.len() > 32
            {
                return Err(VmFault {
                    code: "initializer_preflight".into(),
                    reason: "bounded object initializer slot/argument/member count invalid".into(),
                });
            }
            let args = args
                .iter()
                .map(|value| resolve(slots, value))
                .collect::<Result<Vec<_>, _>>()?;
            let mut pending = Vec::new();
            let mut used = std::collections::BTreeSet::new();
            for initializer in initializers {
                let (name, input, property) = match initializer {
                    VmInitializer::Field { name, value } => (name, value, false),
                    VmInitializer::Property { name, value } => (name, value, true),
                };
                validate_slot(name)?;
                if !used.insert(name.clone()) {
                    return Err(VmFault {
                        code: "duplicate_initializer".into(),
                        reason: format!("member {name} initialized more than once"),
                    });
                }
                let storage = if property {
                    format!("__property_{name}")
                } else {
                    name.clone()
                };
                let declared = vm.class().fields.iter().find(|field| field.name == storage);
                if declared.is_none() || property != storage.starts_with("__property_") {
                    return Err(VmFault {
                        code: "unbound_initializer".into(),
                        reason: format!(
                            "initializer member {name} is not an eligible field/property"
                        ),
                    });
                }
                pending.push((storage, input));
            }
            let id = vm.allocate(&args)?;
            for (storage, input) in pending {
                let applied = (|| -> Result<(), VmFault> {
                    let value = resolve(slots, input)?;
                    vm.write_field(Some(id), &storage, value)
                })();
                if let Err(fault) = applied {
                    vm.abandon_unpublished(id);
                    return Err(fault);
                }
            }
            let handle = VmValue::Reference(Some(id));
            register_slot(slots, slot, handle.clone())?;
            Ok(Some(handle))
        }
        VmCommand::Alias { source, slot } => {
            let value = value_of(slots, source)?;
            if !matches!(value, VmValue::Reference(_)) {
                return Err(VmFault {
                    code: "nonreference_alias".into(),
                    reason: "only class handles alias".into(),
                });
            }
            register_slot(slots, slot, value.clone())?;
            Ok(Some(value))
        }
        VmCommand::Null { slot } => {
            register_slot(slots, slot, VmValue::Reference(None))?;
            Ok(Some(VmValue::Reference(None)))
        }
        VmCommand::Call {
            receiver,
            method,
            args,
            save_as,
        } => {
            if args.len() > 16 {
                return Err(VmFault {
                    code: "too_many_args".into(),
                    reason: "at most 16 parameters".into(),
                });
            }
            if let Some(slot) = save_as {
                validate_slot(slot)?;
                if slots.len() >= MAX_SLOTS || slots.contains_key(slot) {
                    return Err(VmFault {
                        code: "duplicate_or_full_slot".into(),
                        reason: format!("destination slot {slot} unavailable"),
                    });
                }
            }
            let id = reference(slots, receiver)?;
            let args = args
                .iter()
                .map(|v| resolve(slots, v))
                .collect::<Result<Vec<_>, _>>()?;
            let result = vm.call(id, method, &args)?;
            if let Some(slot) = save_as {
                register_slot(slots, slot, result.clone())?;
            }
            Ok(Some(result))
        }
        VmCommand::ReadField {
            receiver,
            field,
            save_as,
        } => {
            validate_slot(save_as)?;
            if slots.len() >= MAX_SLOTS || slots.contains_key(save_as) {
                return Err(VmFault {
                    code: "duplicate_or_full_slot".into(),
                    reason: format!("destination slot {save_as} unavailable"),
                });
            }
            let id = reference(slots, receiver)?;
            let value = vm.read_field(id, field)?;
            register_slot(slots, save_as, value.clone())?;
            Ok(Some(value))
        }
        VmCommand::WriteField {
            receiver,
            field,
            value,
        } => {
            let id = reference(slots, receiver)?;
            let value = resolve(slots, value)?;
            vm.write_field(id, field, value.clone())?;
            Ok(Some(value))
        }
        VmCommand::ReadProperty {
            receiver,
            property,
            save_as,
        } => {
            validate_slot(property)?;
            validate_slot(save_as)?;
            if slots.len() >= MAX_SLOTS || slots.contains_key(save_as) {
                return Err(VmFault {
                    code: "duplicate_or_full_slot".into(),
                    reason: format!("property read destination {save_as} unavailable"),
                });
            }
            let storage = format!("__property_{property}");
            let field = vm.class().fields.iter().find(|field| field.name == storage);
            if field.is_none() {
                return Err(VmFault {
                    code: "unbound_property".into(),
                    reason: format!("auto property {property} not present"),
                });
            }
            let id = reference(slots, receiver)?;
            let result = vm.read_field(id, &storage)?;
            register_slot(slots, save_as, result.clone())?;
            Ok(Some(result))
        }
        VmCommand::WriteProperty {
            receiver,
            property,
            value,
        } => {
            validate_slot(property)?;
            let storage = format!("__property_{property}");
            let field = vm.class().fields.iter().find(|field| field.name == storage);
            if field.is_none() {
                return Err(VmFault {
                    code: "unbound_property".into(),
                    reason: format!("auto property {property} not present"),
                });
            }
            let id = reference(slots, receiver)?;
            let value = resolve(slots, value)?;
            vm.write_field(id, &storage, value.clone())?;
            Ok(Some(value))
        }
        VmCommand::ReferenceEquals {
            left,
            right,
            save_as,
        } => {
            validate_slot(save_as)?;
            if slots.len() >= MAX_SLOTS || slots.contains_key(save_as) {
                return Err(VmFault {
                    code: "duplicate_or_full_slot".into(),
                    reason: format!("destination slot {save_as} unavailable"),
                });
            }
            let left = value_of(slots, left)?;
            let right = value_of(slots, right)?;
            let equal = ClassVm::reference_equals(&left, &right).ok_or_else(|| VmFault {
                code: "nonreference_comparison".into(),
                reason: "ReferenceEquals requires reference handles".into(),
            })?;
            let value = VmValue::Boolean(equal);
            register_slot(slots, save_as, value.clone())?;
            Ok(Some(value))
        }
    }
}

#[must_use]
pub fn replay_reference_class_vm(
    root: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
    commands: &[VmCommand],
) -> VmReplayReport {
    let lowered = lower_reference_class_vm(root, sources, requests);
    let mut report = VmReplayReport {
        schema: CLASS_VM_REPLAY_SCHEMA,
        root: root.into(),
        class_name: lowered
            .class
            .as_ref()
            .map(|class| class.qualified_name.clone()),
        source_lowered: lowered.executable_subset_lowered,
        simulated: false,
        observations: Vec::new(),
        slots: BTreeMap::new(),
        trace: Vec::new(),
        heap_object_count: 0,
        blockers: lowered.blockers,
        native_ready: false,
        verified_against_original: false,
        native_compiler_checked: false,
    };
    if !lowered.executable_subset_lowered || !report.blockers.is_empty() {
        return report;
    }
    if commands.len() > MAX_COMMANDS {
        report.blockers.push(Unsupported {
            span: SourceSpan {
                file: root.into(),
                start: 0,
                end: 0,
                line: 1,
                column: 1,
            },
            construct: "class_vm_command_limit".into(),
            reason: format!("maximum {MAX_COMMANDS} explicit scenario commands"),
        });
        return report;
    }
    let Some(class) = lowered.class else {
        return report;
    };
    let mut vm = ClassVm::new(class);
    for (index, command) in commands.iter().enumerate() {
        match run(&mut vm, &mut report.slots, command) {
            Ok(value) => report.observations.push(VmObservation {
                command_index: index,
                operation: match command {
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
                .into(),
                value,
            }),
            Err(error) => {
                report.blockers.push(fault(root, index, error));
                break;
            }
        }
    }
    report.heap_object_count = vm.objects().len();
    report.trace = vm.events().to_vec();
    report.simulated = report.blockers.is_empty();
    report
}
