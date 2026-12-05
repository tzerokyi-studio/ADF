use crate::{
    CLASS_PARITY_PROTOCOL, ClassOwnershipRequest, CsharpSourceUnit, VmCommand, VmInitializer,
    VmInput, VmType, command_operation, emit_reference_class_preview, lower_reference_class_vm,
    replay_reference_class_vm, source_pair_fingerprint, valid_case_id, vm_parity_steps,
};
use serde::Serialize;

pub const CLASS_HARNESS_SCHEMA: &str = "rustify/csharp-paired-class-harness@1";

const CSHARP_SANDBOX_PROJECT: &str = r#"<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net8.0</TargetFramework>
    <LangVersion>12.0</LangVersion>
    <EnableDefaultCompileItems>false</EnableDefaultCompileItems>
    <ImplicitUsings>disable</ImplicitUsings>
    <Nullable>disable</Nullable>
    <CheckForOverflowUnderflow>false</CheckForOverflowUnderflow>
    <AllowUnsafeBlocks>false</AllowUnsafeBlocks>
    <Deterministic>true</Deterministic>
  </PropertyGroup>
  <ItemGroup>
    <Compile Include="OriginalSource.cs" />
    <Compile Include="OriginalHarness.cs" />
  </ItemGroup>
</Project>
"#;

#[derive(Debug, Clone, Serialize)]
pub struct ClassHarnessBundle {
    pub schema: &'static str,
    pub case_id: String,
    pub source_fingerprint: String,
    pub original_source_file: String,
    pub source_class: String,
    pub clr_harness_source: String,
    pub native_harness_source: String,
    pub oracle_project_source: String,
    pub expected_vm_steps: Vec<crate::ParityStep>,
    pub clr_executed: bool,
    pub rust_compiled: bool,
    pub parity_verified: bool,
    pub native_ready: bool,
}

fn slot(name: &str) -> Result<String, String> {
    let mut chars = name.chars();
    if name.is_empty()
        || name.len() > 128
        || !chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(format!("invalid scenario slot identifier {name:?}"));
    }
    Ok(format!("slot_{name}"))
}

fn field(name: &str) -> Result<String, String> {
    let mut chars = name.chars();
    if name.is_empty()
        || name.len() > 128
        || !chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(format!("unsupported source field/member name {name:?}"));
    }
    Ok(name.into())
}

fn literal(input: &VmInput, rust: bool) -> Result<String, String> {
    match input {
        VmInput::Int32 { value } => {
            if rust {
                Ok(format!("({value}_i32)"))
            } else {
                Ok(format!("{value}"))
            }
        }
        VmInput::Boolean { value } => Ok(value.to_string()),
        VmInput::Null => Ok(if rust { "None" } else { "null" }.into()),
        VmInput::Slot { name } => Ok(if rust {
            format!("{}.clone()", slot(name)?)
        } else {
            slot(name)?
        }),
    }
}

fn arguments(inputs: &[VmInput], rust: bool) -> Result<String, String> {
    inputs
        .iter()
        .map(|v| literal(v, rust))
        .collect::<Result<Vec<_>, _>>()
        .map(|a| a.join(", "))
}

fn find_method<'a>(class: &'a crate::VmClass, name: &str) -> Result<&'a crate::VmCallable, String> {
    let found = class
        .methods
        .iter()
        .filter(|m| m.name == name)
        .collect::<Vec<_>>();
    if found.len() == 1 {
        Ok(found[0])
    } else {
        Err(format!("method {name:?} is not unique/exactly resolved"))
    }
}

fn find_field(class: &crate::VmClass, name: &str) -> Result<VmType, String> {
    class
        .fields
        .iter()
        .find(|f| f.name == name)
        .map(|f| f.ty.clone())
        .ok_or_else(|| format!("unknown class field {name}"))
}

fn token(expr: &str, ty: &VmType, rust: bool) -> Result<String, String> {
    match (ty, rust) {
        (VmType::Int32, true) => Ok(format!("format!(\"i32:{{}}\", {expr})")),
        (VmType::Int32, false) => Ok(format!(
            "\"i32:\" + {expr}.ToString(System.Globalization.CultureInfo.InvariantCulture)"
        )),
        (VmType::Boolean, true) => Ok(format!("format!(\"bool:{{}}\", {expr})")),
        (VmType::Boolean, false) => Ok(format!("({expr} ? \"bool:true\" : \"bool:false\")")),
        (VmType::Reference(_), true) => Ok(format!("__rustify_ref(&{expr}, &__rustify_registry)")),
        (VmType::Reference(_), false) => Ok(format!("RustifyRef({expr})")),
        (VmType::Void, _) => Ok("\"void\"".into()),
    }
}

fn emit_print(target: &mut String, index: usize, op: &str, value: &str, rust: bool) {
    if rust {
        target.push_str(&format!("    println!(\"{index}|{op}|{{}}\", {value});\n"));
    } else {
        target.push_str(&format!(
            "        System.Console.WriteLine(\"{index}|{op}|\" + {value});\n"
        ));
    }
}

fn register_returned_reference(clr: &mut String, rust: &mut String, value: &str) {
    clr.push_str(&format!(
        "        if ({value} != null && !Objects.Exists(__stored => object.ReferenceEquals(__stored, {value}))) Objects.Add({value});\n",
    ));
    rust.push_str(&format!(
        "    if let Some(__returned_handle) = &{value} {{\n        if !__rustify_registry.iter().any(|__stored| Rc::ptr_eq(__stored, __returned_handle)) {{\n            __rustify_registry.push(Rc::clone(__returned_handle));\n        }}\n    }}\n",
    ));
}

fn build_sources(
    case_id: &str,
    fingerprint: &str,
    class: &crate::VmClass,
    original: &str,
    preview: &crate::ClassNativePreview,
    commands: &[VmCommand],
) -> Result<(String, String), String> {
    let native = &preview.rust_type_name;
    let cs = format!("global::{}", class.qualified_name);
    let mut clr = format!(
        "// C5.28 GENERATED ORIGINAL HARNESS: never automatically execute.\n         // Compile with original source file {original} in an isolated fixture.\n         public static class RustifyOriginalHarness {{\n         private static readonly System.Collections.Generic.List<object> Objects = new();\n         private static string RustifyRef(object value) {{\n             if (value == null) return \"ref:null\";\n             for (int i = 0; i < Objects.Count; i++)\n                 if (object.ReferenceEquals(value, Objects[i]))\n                     return \"ref:o\" + i.ToString(System.Globalization.CultureInfo.InvariantCulture);\n             throw new System.InvalidOperationException(\"Unregistered harness object identity\");\n         }}\n         public static void Main() {{\n             System.Console.WriteLine(\"{CLASS_PARITY_PROTOCOL}|{case_id}|{fingerprint}|clr\");\n"
    );
    let mut rust = format!(
        "// C5.28 GENERATED NATIVE HARNESS: UNVERIFIED and never auto-executed.\n         #![allow(dead_code, unused_variables, non_camel_case_types, clippy::clone_on_copy)]\n         {}\n         fn __rustify_ref(\n             value: &{native}Handle, registry: &[Rc<RefCell<{native}>>],\n         ) -> String {{\n             match value {{\n                 None => \"ref:null\".into(),\n                 Some(value) => registry.iter()\n                     .position(|r| Rc::ptr_eq(r, value))\n                     .map(|i| format!(\"ref:o{{i}}\"))\n                     .expect(\"unregistered harness identity\"),\n             }}\n         }}\n         fn main() {{\n             let mut __rustify_registry: Vec<Rc<RefCell<{native}>>> = Vec::new();\n             println!(\"{CLASS_PARITY_PROTOCOL}|{case_id}|{fingerprint}|native\");\n",
        preview.rust_source,
    );
    for (index, command) in commands.iter().enumerate() {
        let op = command_operation(command);
        match command {
            VmCommand::New { slot: name, args } => {
                let dest = slot(name)?;
                clr.push_str(&format!(
                    "        {cs} {dest} = new {cs}({});\n",
                    arguments(args, false)?,
                ));
                clr.push_str(&format!("        Objects.Add({dest});\n"));
                rust.push_str(&format!(
                    "    let {dest}: {native}Handle = Some({native}::new({}));\n",
                    arguments(args, true)?,
                ));
                rust.push_str(&format!(
                    "    __rustify_registry.push(Rc::clone({dest}.as_ref().expect(\"new returned null\")));\n"
                ));
                emit_print(
                    &mut clr,
                    index,
                    op,
                    &token(
                        &dest,
                        &VmType::Reference(class.qualified_name.clone()),
                        false,
                    )?,
                    false,
                );
                emit_print(
                    &mut rust,
                    index,
                    op,
                    &token(
                        &dest,
                        &VmType::Reference(class.qualified_name.clone()),
                        true,
                    )?,
                    true,
                );
            }
            VmCommand::NewInitialized {
                slot: name,
                args,
                initializers,
            } => {
                let dest = slot(name)?;
                if initializers.is_empty() || initializers.len() > 32 {
                    return Err("requires 1..32 explicit object initializers".into());
                }
                let mut cs_inits = Vec::new();
                let mut rust_inits = String::new();
                let mut seen = std::collections::BTreeSet::new();
                for (init_index, initializer) in initializers.iter().enumerate() {
                    let (name, value, is_property) = match initializer {
                        VmInitializer::Field { name, value } => (name, value, false),
                        VmInitializer::Property { name, value } => (name, value, true),
                    };
                    if !seen.insert(name) {
                        return Err(format!("duplicate initializer {name}"));
                    }
                    let name = field(name)?;
                    let storage = if is_property {
                        format!("__property_{name}")
                    } else {
                        name.clone()
                    };
                    if !is_property && storage.starts_with("__property_") {
                        return Err(
                            "property backing field cannot be assigned as a C# field".into()
                        );
                    }
                    let actual = find_field(class, &storage)?;
                    if is_property != storage.starts_with("__property_") || actual == VmType::Void {
                        return Err(format!(
                            "initializer {name} has unbound field/property kind"
                        ));
                    }
                    cs_inits.push(format!("{name} = {}", literal(value, false)?));
                    rust_inits.push_str(&format!(
                        "    let __init_{index}_{init_index} = {};\n    {native}::write_{storage}({dest}.as_ref().expect(\"object initializer receiver\"), __init_{index}_{init_index});\n",
                        literal(value, true)?,
                    ));
                }
                clr.push_str(&format!(
                    "        {cs} {dest} = new {cs}({}) {{ {} }};\n",
                    arguments(args, false)?,
                    cs_inits.join(", "),
                ));
                clr.push_str(&format!("        Objects.Add({dest});\n"));
                rust.push_str(&format!(
                    "    let {dest}: {native}Handle = Some({native}::new({}));\n",
                    arguments(args, true)?,
                ));
                rust.push_str(&rust_inits);
                rust.push_str(&format!(
                    "    __rustify_registry.push(Rc::clone({dest}.as_ref().expect(\"new returned null\")));\n"
                ));
                let ty = VmType::Reference(class.qualified_name.clone());
                emit_print(&mut clr, index, op, &token(&dest, &ty, false)?, false);
                emit_print(&mut rust, index, op, &token(&dest, &ty, true)?, true);
            }
            VmCommand::Alias { source, slot: name } => {
                let source = slot(source)?;
                let dest = slot(name)?;
                clr.push_str(&format!("        {cs} {dest} = {source};\n"));
                rust.push_str(&format!(
                    "    let {dest}: {native}Handle = {source}.clone();\n"
                ));
                let ty = VmType::Reference(class.qualified_name.clone());
                emit_print(&mut clr, index, op, &token(&dest, &ty, false)?, false);
                emit_print(&mut rust, index, op, &token(&dest, &ty, true)?, true);
            }
            VmCommand::Null { slot: name } => {
                let dest = slot(name)?;
                clr.push_str(&format!("        {cs} {dest} = null;\n"));
                rust.push_str(&format!("    let {dest}: {native}Handle = None;\n"));
                let ty = VmType::Reference(class.qualified_name.clone());
                emit_print(&mut clr, index, op, &token(&dest, &ty, false)?, false);
                emit_print(&mut rust, index, op, &token(&dest, &ty, true)?, true);
            }
            VmCommand::Call {
                receiver,
                method,
                args,
                save_as,
            } => {
                let recv = slot(receiver)?;
                let name = field(method)?;
                let method = find_method(class, &name)?;
                let args_cs = arguments(args, false)?;
                let args_rs = arguments(args, true)?;
                let expr_cs = format!("{recv}.{name}({args_cs})");
                let expr_rs = if args_rs.is_empty() {
                    format!("{native}::method_{name}({recv}.as_ref().expect(\"null receiver\"))")
                } else {
                    format!(
                        "{native}::method_{name}({recv}.as_ref().expect(\"null receiver\"), {args_rs})"
                    )
                };
                if let Some(saved) = save_as {
                    let saved = slot(saved)?;
                    if method.returns == VmType::Void {
                        clr.push_str(&format!("        {expr_cs};\n"));
                        clr.push_str(&format!("        object {saved} = null;\n"));
                        rust.push_str(&format!("    {expr_rs};\n"));
                        rust.push_str(&format!("    let {saved} = ();\n"));
                    } else {
                        clr.push_str(&format!("        var {saved} = {expr_cs};\n"));
                        rust.push_str(&format!("    let {saved} = {expr_rs};\n"));
                    }
                    if matches!(&method.returns, VmType::Reference(_)) {
                        register_returned_reference(&mut clr, &mut rust, &saved);
                    }
                    emit_print(
                        &mut clr,
                        index,
                        op,
                        &token(&saved, &method.returns, false)?,
                        false,
                    );
                    emit_print(
                        &mut rust,
                        index,
                        op,
                        &token(&saved, &method.returns, true)?,
                        true,
                    );
                } else if method.returns == VmType::Void {
                    clr.push_str(&format!("        {expr_cs};\n"));
                    rust.push_str(&format!("    {expr_rs};\n"));
                    emit_print(
                        &mut clr,
                        index,
                        op,
                        &token("", &VmType::Void, false)?,
                        false,
                    );
                    emit_print(&mut rust, index, op, &token("", &VmType::Void, true)?, true);
                } else {
                    let temp = format!("__result_{index}");
                    clr.push_str(&format!("        var {temp} = {expr_cs};\n"));
                    rust.push_str(&format!("    let {temp} = {expr_rs};\n"));
                    if matches!(&method.returns, VmType::Reference(_)) {
                        register_returned_reference(&mut clr, &mut rust, &temp);
                    }
                    emit_print(
                        &mut clr,
                        index,
                        op,
                        &token(&temp, &method.returns, false)?,
                        false,
                    );
                    emit_print(
                        &mut rust,
                        index,
                        op,
                        &token(&temp, &method.returns, true)?,
                        true,
                    );
                }
            }
            VmCommand::ReadField {
                receiver,
                field: member,
                save_as,
            } => {
                let recv = slot(receiver)?;
                let dest = slot(save_as)?;
                let member = field(member)?;
                let field_type = find_field(class, &member)?;
                clr.push_str(&format!("        var {dest} = {recv}.{member};\n"));
                rust.push_str(&format!(
                    "    let {dest} = {native}::read_{member}({recv}.as_ref().expect(\"null receiver\"));\n"
                ));
                emit_print(
                    &mut clr,
                    index,
                    op,
                    &token(&dest, &field_type, false)?,
                    false,
                );
                emit_print(
                    &mut rust,
                    index,
                    op,
                    &token(&dest, &field_type, true)?,
                    true,
                );
            }
            VmCommand::WriteField {
                receiver,
                field: member,
                value,
            } => {
                let recv = slot(receiver)?;
                let member = field(member)?;
                let field_type = find_field(class, &member)?;
                let temp = format!("__written_{index}");
                clr.push_str(&format!(
                    "        var {temp} = {};\n",
                    literal(value, false)?
                ));
                clr.push_str(&format!("        {recv}.{member} = {temp};\n"));
                rust.push_str(&format!("    let {temp} = {};\n", literal(value, true)?));
                rust.push_str(&format!(
                    "    {native}::write_{member}({recv}.as_ref().expect(\"null receiver\"), {temp}.clone());\n"
                ));
                emit_print(
                    &mut clr,
                    index,
                    op,
                    &token(&temp, &field_type, false)?,
                    false,
                );
                emit_print(
                    &mut rust,
                    index,
                    op,
                    &token(&temp, &field_type, true)?,
                    true,
                );
            }
            VmCommand::ReadProperty {
                receiver,
                property,
                save_as,
            } => {
                let recv = slot(receiver)?;
                let dest = slot(save_as)?;
                let property = field(property)?;
                let storage = format!("__property_{property}");
                let property_type = find_field(class, &storage)?;
                clr.push_str(&format!("        var {dest} = {recv}.{property};\n"));
                rust.push_str(&format!(
                    "    let {dest} = {native}::read_{storage}({recv}.as_ref().expect(\"null property receiver\"));\n"
                ));
                emit_print(
                    &mut clr,
                    index,
                    op,
                    &token(&dest, &property_type, false)?,
                    false,
                );
                emit_print(
                    &mut rust,
                    index,
                    op,
                    &token(&dest, &property_type, true)?,
                    true,
                );
            }
            VmCommand::WriteProperty {
                receiver,
                property,
                value,
            } => {
                let recv = slot(receiver)?;
                let property = field(property)?;
                let storage = format!("__property_{property}");
                let property_type = find_field(class, &storage)?;
                let temp = format!("__prop_written_{index}");
                clr.push_str(&format!(
                    "        var {temp} = {};\n        {recv}.{property} = {temp};\n",
                    literal(value, false)?,
                ));
                rust.push_str(&format!(
                    "    let {temp} = {};\n    {native}::write_{storage}({recv}.as_ref().expect(\"null property receiver\"), {temp}.clone());\n",
                    literal(value, true)?,
                ));
                emit_print(
                    &mut clr,
                    index,
                    op,
                    &token(&temp, &property_type, false)?,
                    false,
                );
                emit_print(
                    &mut rust,
                    index,
                    op,
                    &token(&temp, &property_type, true)?,
                    true,
                );
            }
            VmCommand::ReferenceEquals {
                left,
                right,
                save_as,
            } => {
                let left = slot(left)?;
                let right = slot(right)?;
                let dest = slot(save_as)?;
                clr.push_str(&format!(
                    "        bool {dest} = object.ReferenceEquals({left}, {right});\n"
                ));
                rust.push_str(&format!(
                    "    let {dest} = rustify_reference_equals(&{left}, &{right});\n"
                ));
                emit_print(
                    &mut clr,
                    index,
                    op,
                    &token(&dest, &VmType::Boolean, false)?,
                    false,
                );
                emit_print(
                    &mut rust,
                    index,
                    op,
                    &token(&dest, &VmType::Boolean, true)?,
                    true,
                );
            }
        }
    }
    clr.push_str("    }\n}\n");
    rust.push_str("}\n");
    Ok((clr, rust))
}

pub fn build_paired_class_harness(
    case_id: &str,
    sources: &[CsharpSourceUnit],
    requests: &[ClassOwnershipRequest],
    commands: &[VmCommand],
) -> Result<ClassHarnessBundle, String> {
    if !valid_case_id(case_id) || commands.is_empty() || commands.len() > 256 || sources.len() != 1
    {
        return Err(
            "paired harness requires one safe case ID, one source and 1..256 commands".into(),
        );
    }
    let lowered = lower_reference_class_vm(case_id, sources, requests);
    if !lowered.executable_subset_lowered || !lowered.blockers.is_empty() {
        return Err(format!(
            "class source is not in the bounded C5.23 subset: {:?}",
            lowered.blockers
        ));
    }
    let preview = emit_reference_class_preview(&lowered)?;
    let class = lowered.class.as_ref().ok_or("bounded VM class missing")?;
    let report = replay_reference_class_vm(case_id, sources, requests, commands);
    if !report.simulated {
        return Err(format!(
            "scenario failed bounded Rust-VM preflight: {:?}",
            report.blockers
        ));
    }
    let canonical = vm_parity_steps(&report, commands)?;
    let fingerprint = source_pair_fingerprint(&sources[0].content, commands);
    let (clr, rust) = build_sources(
        case_id,
        &fingerprint,
        class,
        &sources[0].path,
        &preview,
        commands,
    )?;
    Ok(ClassHarnessBundle {
        schema: CLASS_HARNESS_SCHEMA,
        case_id: case_id.into(),
        source_fingerprint: fingerprint,
        original_source_file: sources[0].path.clone(),
        source_class: class.qualified_name.clone(),
        clr_harness_source: clr,
        native_harness_source: rust,
        oracle_project_source: CSHARP_SANDBOX_PROJECT.into(),
        expected_vm_steps: canonical,
        clr_executed: false,
        rust_compiled: false,
        parity_verified: false,
        native_ready: false,
    })
}
