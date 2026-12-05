use tree_sitter::{Node, Parser};

#[derive(Debug, Clone)]
pub struct ConstantClass {
    pub source_path: String,
    pub name: String,
    pub constants: Vec<Constant>,
}

#[derive(Debug, Clone)]
pub struct Constant {
    pub name: String,
    pub rust_type: &'static str,
    pub rust_value: String,
}

fn safe(name: &str) -> bool {
    let mut chars = name.chars();
    name.len() <= 128
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !matches!(
            name,
            "as" | "break"
                | "const"
                | "crate"
                | "else"
                | "enum"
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
                | "async"
                | "await"
                | "dyn"
                | "extern"
        )
}

fn compact(raw: &str) -> String {
    raw.chars().filter(|c| !c.is_whitespace()).collect()
}

fn remove_comments(source: &str) -> Result<String, String> {
    let bytes = source.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            let mut closed = false;
            while i + 1 < bytes.len() {
                if bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    i += 2;
                    closed = true;
                    break;
                }
                i += 1;
            }
            if !closed {
                return Err("unterminated block comment".into());
            }
        } else if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| "invalid UTF-8 in C# source".into())
}

fn types<'t>(node: Node<'t>, found: &mut Vec<Node<'t>>) {
    for i in 0..node.named_child_count() {
        if let Some(child) = node.named_child(i as u32) {
            if matches!(
                child.kind(),
                "class_declaration"
                    | "struct_declaration"
                    | "record_declaration"
                    | "interface_declaration"
                    | "enum_declaration"
                    | "delegate_declaration"
            ) {
                found.push(child);
            } else {
                types(child, found);
            }
        }
    }
}

fn number(ty: &str, literal: &str) -> Result<(&'static str, String), String> {
    if ty == "bool" {
        return match literal {
            "true" | "false" => Ok(("bool", literal.into())),
            _ => Err("bool const requires literal true or false".into()),
        };
    }
    let (rust, min, max): (&str, i128, i128) = match ty {
        "sbyte" => ("i8", i8::MIN.into(), i8::MAX.into()),
        "byte" => ("u8", 0, u8::MAX.into()),
        "short" => ("i16", i16::MIN.into(), i16::MAX.into()),
        "ushort" => ("u16", 0, u16::MAX.into()),
        "int" => ("i32", i32::MIN.into(), i32::MAX.into()),
        "uint" => ("u32", 0, u32::MAX.into()),
        "long" => ("i64", i64::MIN.into(), i64::MAX.into()),
        "ulong" => ("u64", 0, u64::MAX.into()),
        _ => return Err("unsupported literal-only C# constant type".into()),
    };
    let negative = literal.starts_with('-');
    let raw = if negative { &literal[1..] } else { literal };
    let numeric = raw.trim_end_matches(['U', 'u', 'L', 'l']);
    let digits = numeric.replace('_', "");
    if digits.is_empty() {
        return Err("constant integer missing digits".into());
    }
    let unsigned = if let Some(hex) = digits
        .strip_prefix("0x")
        .or_else(|| digits.strip_prefix("0X"))
    {
        if hex.is_empty() || !hex.bytes().all(|x| x.is_ascii_hexdigit()) {
            return Err("invalid hexadecimal constant".into());
        }
        u128::from_str_radix(hex, 16).map_err(|_| "hexadecimal constant overflow")?
    } else {
        if !digits.bytes().all(|x| x.is_ascii_digit()) {
            return Err("constant expression is not a signed/unsigned numeric literal".into());
        }
        digits
            .parse::<u128>()
            .map_err(|_| "integer constant overflow")?
    };
    if unsigned > i128::MAX as u128 {
        return Err("constant exceeds bounded integer lowering".into());
    }
    let value = if negative {
        -(unsigned as i128)
    } else {
        unsigned as i128
    };
    if value < min || value > max {
        return Err(format!("{ty} const literal out of range"));
    }
    Ok((
        match rust {
            "i8" => "i8",
            "u8" => "u8",
            "i16" => "i16",
            "u16" => "u16",
            "i32" => "i32",
            "u32" => "u32",
            "i64" => "i64",
            "u64" => "u64",
            _ => unreachable!(),
        },
        value.to_string(),
    ))
}

fn field(text: &str) -> Result<(Constant, String), String> {
    let body = text
        .strip_prefix("publicconst")
        .ok_or("only public const primitive members supported")?;
    let (csharp, suffix) = [
        "ushort", "sbyte", "ulong", "short", "uint", "long", "byte", "bool", "int",
    ]
    .into_iter()
    .find_map(|ty| body.strip_prefix(ty).map(|rest| (ty, rest)))
    .ok_or("unsupported const member declaration")?;
    let (name, value) = suffix.split_once('=').ok_or("const initializer required")?;
    let value = value
        .strip_suffix(';')
        .ok_or("const initializer missing semicolon")?;
    if !safe(name) {
        return Err("unsafe constant identifier".into());
    }
    let (rust_type, rust_value) = number(csharp, value)?;
    Ok((
        Constant {
            name: name.into(),
            rust_type,
            rust_value,
        },
        format!("publicconst{csharp}{name}={value};"),
    ))
}

pub fn lower_constant_class(path: &str, source: &str) -> Result<ConstantClass, String> {
    if !path.ends_with(".cs") || source.len() > 1024 * 1024 {
        return Err("constant class must be a bounded C# source".into());
    }
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|e| format!("C# grammar unavailable: {e}"))?;
    let tree = parser.parse(source, None).ok_or("C# parser empty")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err("C# syntax errors".into());
    }
    let mut declarations = Vec::new();
    types(root, &mut declarations);
    if declarations.len() != 1 || declarations[0].kind() != "class_declaration" {
        return Err("requires one complete nonnested C# class".into());
    }
    let node = declarations[0];
    let name = node
        .child_by_field_name("name")
        .ok_or("class name missing")?
        .utf8_text(source.as_bytes())
        .map_err(|_| "invalid class name")?;
    if !safe(name) {
        return Err("unportable constant class identifier".into());
    }
    let raw = node
        .utf8_text(source.as_bytes())
        .map_err(|_| "invalid type span")?;
    let open = raw.find('{').ok_or("missing constant class body")?;
    let header = compact(&remove_comments(&raw[..open])?);
    if header != format!("publicclass{name}") && header != format!("publicstaticclass{name}") {
        return Err("constant class modifiers/inheritance/attributes unsupported".into());
    }
    let prefix = source.get(..node.start_byte()).ok_or("bad prefix span")?;
    if prefix.trim_end().ends_with(']') {
        return Err("unknown external class attributes unsupported".into());
    }
    let body = node
        .child_by_field_name("body")
        .ok_or("missing class declaration_list")?;
    if body.kind() != "declaration_list" {
        return Err("unsupported constant class body".into());
    }
    let mut constants = Vec::new();
    let mut replay = String::from("{");
    let mut cursor = body.walk();
    for member in body.named_children(&mut cursor) {
        if member.kind() == "comment" {
            continue;
        }
        if member.kind() != "field_declaration" {
            return Err(format!(
                "unsupported constant class member {}",
                member.kind()
            ));
        }
        let raw_member = member
            .utf8_text(source.as_bytes())
            .map_err(|_| "bad const span")?;
        let normalized = compact(&remove_comments(raw_member)?);
        let (constant, exact) = field(&normalized)?;
        if constants.iter().any(|c: &Constant| c.name == constant.name) {
            return Err("duplicate native const name".into());
        }
        constants.push(constant);
        replay.push_str(&exact);
        if constants.len() > 128 {
            return Err("constant class exceeds bounded member budget".into());
        }
    }
    replay.push('}');
    if constants.is_empty() || compact(&remove_comments(&raw[open..])?) != replay {
        return Err("untranslated C# class expression/comment/member detected".into());
    }
    Ok(ConstantClass {
        source_path: path.into(),
        name: name.into(),
        constants,
    })
}

impl ConstantClass {
    pub fn emit_rust(&self) -> String {
        let mut output = format!(
            "// Original C# {}. Constants are native; CLR class metadata parity unverified.\n\
             pub struct {};\nimpl {} {{\n",
            self.source_path, self.name, self.name,
        );
        for constant in &self.constants {
            output.push_str(&format!(
                "    pub const {}: {} = {};\n",
                constant.name, constant.rust_type, constant.rust_value,
            ));
        }
        output.push_str("}\n");
        output
    }
}
