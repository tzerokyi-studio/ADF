use crate::{
    CLASS_FAULT_PROTOCOL, CLASS_PARITY_PROTOCOL, ClassFaultWitness, ClassOwnershipRequest,
    CsharpSourceUnit, VmCommand, build_paired_class_harness, command_operation,
    source_pair_fingerprint, witness_terminal_null_read,
};
use serde::Serialize;

pub const CLASS_FAULT_HARNESS_SCHEMA: &str = "rustify/csharp-null-fault-harness@1";

#[derive(Debug, Clone, Serialize)]
pub struct ClassFaultHarnessBundle {
    pub schema: &'static str,
    pub case_id: String,
    pub source_fingerprint: String,
    pub source_file: String,
    pub source_class: String,
    pub original_harness_source: String,
    pub native_harness_source: String,
    pub oracle_project_source: String,
    pub witness: ClassFaultWitness,
    pub clr_executed: bool,
    pub generated_rust_compiled: bool,
    pub clr_exception_verified: bool,
    pub native_ready: bool,
}

fn safe_member(name: &str) -> Result<&str, String> {
    if name.is_empty()
        || name.len() > 128
        || !name.as_bytes()[0].is_ascii_alphabetic()
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err(format!(
            "invalid negative-path field/receiver symbol {name:?}"
        ));
    }
    Ok(name)
}

fn replace_header(
    text: &str,
    case: &str,
    prefix_fingerprint: &str,
    full_fingerprint: &str,
    origin: &str,
) -> Result<String, String> {
    let before = format!("{CLASS_PARITY_PROTOCOL}|{case}|{prefix_fingerprint}|{origin}");
    let after = format!("{CLASS_FAULT_PROTOCOL}|{case}|{full_fingerprint}|{origin}");
    if text.matches(&before).count() != 1 {
        return Err("paired source lacks its unique verified model header".into());
    }
    Ok(text.replacen(&before, &after, 1))
}

pub fn build_null_read_fault_harness(
    case: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
    commands: &[VmCommand],
) -> Result<ClassFaultHarnessBundle, String> {
    if sources.len() != 1 {
        return Err("C5.38 needs exactly one original source file".into());
    }
    let witness = witness_terminal_null_read(case, sources, requests, commands)?;
    let prefix = &commands[..witness.terminal_index];
    let base = build_paired_class_harness(case, sources, requests, prefix)?;
    let Some(VmCommand::ReadField { .. }) = commands.last() else {
        return Err("only a final null read is supported".into());
    };
    let full_fingerprint = source_pair_fingerprint(&sources[0].content, commands);
    if full_fingerprint != witness.source_fingerprint {
        return Err("C5.45 source and full script fingerprint disagrees with VM witness".into());
    }
    let clr_body = base
        .clr_harness_source
        .strip_suffix("    }\n}\n")
        .ok_or("unexpected CLR harness main footer")?;
    let native_body = base
        .native_harness_source
        .strip_suffix("}\n")
        .ok_or("unexpected Rust harness main footer")?;
    let mut clr = replace_header(
        clr_body,
        case,
        &base.source_fingerprint,
        &full_fingerprint,
        "clr",
    )?;
    let mut native = replace_header(
        native_body,
        case,
        &base.source_fingerprint,
        &full_fingerprint,
        "native",
    )?;
    let recv = format!("slot_{}", safe_member(&witness.receiver_slot)?);
    let field = safe_member(&witness.field_name)?;
    let index = witness.terminal_index;
    let operation = command_operation(&commands[index]);

    clr.push_str(&format!(
        "        try {{\n\
         \x20           var __observed_{index} = {recv}.{field};\n\
         \x20           System.Console.WriteLine(\"{index}|{operation}|unexpected_success\");\n\
         \x20       }} catch (System.NullReferenceException) {{\n\
         \x20           System.Console.WriteLine(\"{index}|{operation}|fault:null_reference\");\n\
         \x20       }}\n\
         \x20   }}\n}}\n"
    ));

    let native_ty = base
        .source_class
        .split('.')
        .map(safe_member)
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .map(|p| {
            let mut chars = p.chars();
            let first = chars.next().unwrap_or_default().to_ascii_uppercase();
            format!("{first}{}", chars.as_str())
        })
        .collect::<String>();
    let native_ty = format!("Csharp{native_ty}");
    native.push_str(&format!(
        "    let __fault_{index}: Result<(), &'static str> = (|| {{\n\
         \x20       let object = {recv}.as_ref().ok_or(\"null_reference\")?;\n\
         \x20       let _ = {native_ty}::read_{field}(object);\n\
         \x20       Ok(())\n\
         \x20   }})();\n\
         \x20   if matches!(__fault_{index}, Err(\"null_reference\")) {{\n\
         \x20       println!(\"{index}|{operation}|fault:null_reference\");\n\
         \x20   }} else {{\n\
         \x20       println!(\"{index}|{operation}|unexpected_success\");\n\
         \x20   }}\n}}\n"
    ));
    Ok(ClassFaultHarnessBundle {
        schema: CLASS_FAULT_HARNESS_SCHEMA,
        case_id: case.into(),
        source_fingerprint: full_fingerprint,
        source_file: sources[0].path.clone(),
        source_class: base.source_class,
        original_harness_source: clr,
        native_harness_source: native,
        oracle_project_source: base.oracle_project_source,
        witness,
        clr_executed: false,
        generated_rust_compiled: false,
        clr_exception_verified: false,
        native_ready: false,
    })
}
