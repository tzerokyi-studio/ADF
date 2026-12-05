#[derive(Debug, Clone)]
pub struct PrimaryCtorStruct {
    pub source_path: String,
    pub name: String,
    pub parameters: Vec<PrimaryParameter>,
    pub fields: Vec<PrimaryField>,
}

#[derive(Debug, Clone)]
pub struct PrimaryParameter {
    pub name: String,
    pub rust_type: &'static str,
    pub csharp_type: &'static str,
}

#[derive(Debug, Clone)]
pub struct PrimaryField {
    pub name: String,
    pub source_param: String,
    pub rust_type: &'static str,
}

fn compact(value: &str) -> String {
    value.chars().filter(|c| !c.is_whitespace()).collect()
}

fn safe(name: &str) -> bool {
    let mut chars = name.chars();
    !name.is_empty()
        && name.len() <= 128
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !matches!(
            name,
            "self" | "Self" | "type" | "mod" | "fn" | "as" | "match" | "static" | "pub"
        )
}

fn primitive(ty: &str) -> Option<&'static str> {
    match ty {
        "bool" => Some("bool"),
        "byte" => Some("u8"),
        "sbyte" => Some("i8"),
        "short" => Some("i16"),
        "ushort" => Some("u16"),
        "int" => Some("i32"),
        "uint" => Some("u32"),
        "long" => Some("i64"),
        "ulong" => Some("u64"),
        "float" => Some("f32"),
        "double" => Some("f64"),
        _ => None,
    }
}

pub fn lower_primary_constructor_struct(
    path: &str,
    source: &str,
) -> Result<PrimaryCtorStruct, String> {
    if !path.ends_with(".cs") || source.len() > 1024 * 1024 {
        return Err("primary constructor requires bounded .cs source".into());
    }
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut declaration = String::new();
    for line in source.lines() {
        let token = line.trim();
        if token.is_empty()
            || token.starts_with("//")
            || token == "#nullable disable"
            || token == "#nullable enable"
            || (token.starts_with("using ") && token.ends_with(';'))
            || (token.starts_with("namespace ") && token.ends_with(';'))
        {
            continue;
        }
        declaration.push_str(token);
    }
    let text = compact(&declaration);
    let rest = text
        .strip_prefix("publicstruct")
        .ok_or("requires public value struct")?;
    let (name, after_name) = rest.split_once('(').ok_or("missing primary constructor")?;
    if !safe(name) {
        return Err("unsafe struct type name".into());
    }
    let (arguments, tail) = after_name
        .split_once(')')
        .ok_or("unterminated primary constructor")?;
    if arguments.is_empty() {
        return Err("empty primary constructor unsupported".into());
    }
    let mut params = Vec::new();
    for arg in arguments.split(',') {
        let (csharp_type, name) = [
            "ushort", "sbyte", "double", "ulong", "short", "float", "uint", "long", "byte", "bool",
            "int",
        ]
        .into_iter()
        .find_map(|ty| arg.strip_prefix(ty).map(|name| (ty, name)))
        .ok_or("unsupported primary constructor argument")?;
        if !safe(name) || params.iter().any(|p: &PrimaryParameter| p.name == name) {
            return Err("invalid or duplicate primary-constructor parameter".into());
        }
        params.push(PrimaryParameter {
            name: name.into(),
            csharp_type,
            rust_type: primitive(csharp_type).ok_or("unknown constructor primitive type")?,
        });
        if params.len() > 32 {
            return Err("bounded primary constructor param limit exceeded".into());
        }
    }
    let body = tail
        .strip_prefix('{')
        .and_then(|x| x.strip_suffix('}'))
        .ok_or("primary constructor needs a closed simple body")?;
    let mut fields = Vec::new();
    let mut normalized_body = String::new();
    for item in body.split(';').filter(|x| !x.is_empty()) {
        let member = item
            .strip_prefix("public")
            .ok_or("only public primitive fields supported")?;
        let (csharp_type, tail) = [
            "ushort", "sbyte", "double", "ulong", "short", "float", "uint", "long", "byte", "bool",
            "int",
        ]
        .into_iter()
        .find_map(|ty| member.strip_prefix(ty).map(|rest| (ty, rest)))
        .ok_or("unsupported field type in primary constructor struct")?;
        let (field_name, assigned) = tail
            .split_once('=')
            .ok_or("primary constructor member must assign one parameter")?;
        let matching = params
            .iter()
            .find(|p| p.name == assigned && p.csharp_type == csharp_type)
            .ok_or("field source must be a same-typed primary parameter")?;
        if !safe(field_name) || fields.iter().any(|f: &PrimaryField| f.name == field_name) {
            return Err("invalid or duplicate primary constructor field name".into());
        }
        fields.push(PrimaryField {
            name: field_name.into(),
            source_param: matching.name.clone(),
            rust_type: matching.rust_type,
        });
        normalized_body.push_str(&format!("public{csharp_type}{field_name}={assigned};"));
        if fields.len() > 64 {
            return Err("bounded primary constructor field limit exceeded".into());
        }
    }
    if fields.is_empty() {
        return Err("empty primary constructor value fields unsupported".into());
    }
    let expected = format!("publicstruct{name}({arguments}){{{normalized_body}}}");
    if text != expected {
        return Err("C# source has unknown declaration tokens or methods".into());
    }
    Ok(PrimaryCtorStruct {
        source_path: path.into(),
        name: name.into(),
        parameters: params,
        fields,
    })
}

impl PrimaryCtorStruct {
    pub fn emit_rust(&self) -> String {
        let mut out = format!(
            "// Real C# source: {}; constructor + numeric field operations.\n\
             // CLR struct layout and reflection parity unverified.\n\
             #[derive(Debug, Clone, Copy, Default, PartialEq)]\npub struct {} {{\n",
            self.source_path, self.name
        );
        for f in &self.fields {
            out.push_str(&format!("    pub {}: {},\n", f.name, f.rust_type));
        }
        out.push_str(&format!("}}\nimpl {} {{\n", self.name));
        out.push_str("    pub fn new(");
        for (index, p) in self.parameters.iter().enumerate() {
            if index != 0 {
                out.push_str(", ");
            }
            out.push_str(&format!("{}: {}", p.name, p.rust_type));
        }
        out.push_str(") -> Self {\n        Self {\n");
        for f in &self.fields {
            out.push_str(&format!("            {}: {},\n", f.name, f.source_param));
        }
        out.push_str("        }\n    }\n}\n");
        out
    }
}
