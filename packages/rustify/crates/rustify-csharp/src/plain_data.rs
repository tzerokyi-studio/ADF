use tree_sitter::{Node, Parser};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlainKind {
    Value,
    Reference,
}

#[derive(Debug, Clone)]
pub struct PlainField {
    pub name: String,
    pub rust_type: &'static str,
    pub zero: &'static str,
}

#[derive(Debug, Clone)]
pub struct PlainData {
    pub source_path: String,
    pub name: String,
    pub kind: PlainKind,
    pub serializable_attribute: bool,
    pub fields: Vec<PlainField>,
}

fn safe_ident(name: &str) -> bool {
    let mut chars = name.chars();
    !name.is_empty()
        && name.len() <= 128
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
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
        )
}

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn collect_types<'a>(node: Node<'a>, output: &mut Vec<Node<'a>>) {
    for i in 0..node.named_child_count() {
        if let Some(child) = node.named_child(i as u32) {
            match child.kind() {
                "enum_declaration"
                | "struct_declaration"
                | "class_declaration"
                | "interface_declaration"
                | "record_declaration"
                | "delegate_declaration" => output.push(child),
                _ => collect_types(child, output),
            }
        }
    }
}

fn primitive_type(name: &str) -> Option<(&'static str, &'static str)> {
    match name {
        "bool" => Some(("bool", "false")),
        "byte" => Some(("u8", "0")),
        "sbyte" => Some(("i8", "0")),
        "short" => Some(("i16", "0")),
        "ushort" => Some(("u16", "0")),
        "int" => Some(("i32", "0")),
        "uint" => Some(("u32", "0")),
        "long" => Some(("i64", "0")),
        "ulong" => Some(("u64", "0")),
        "float" => Some(("f32", "0.0")),
        "double" => Some(("f64", "0.0")),
        _ => None,
    }
}

pub fn lower_plain_data(path: &str, source: &str) -> Result<PlainData, String> {
    if !path.ends_with(".cs") || source.len() > 1024 * 1024 {
        return Err("plain data requires a .cs file <= 1MiB".into());
    }
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|err| format!("C# parser failed: {err}"))?;
    let tree = parser.parse(source, None).ok_or("empty C# tree")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err("C# source contains syntax errors".into());
    }
    let mut declarations = Vec::new();
    collect_types(root, &mut declarations);
    if declarations.len() != 1 {
        return Err("plain data needs exactly one nonnested type".into());
    }
    let node = declarations[0];
    let kind = match node.kind() {
        "class_declaration" => PlainKind::Reference,
        "struct_declaration" => PlainKind::Value,
        _ => return Err("not a plain C# class/struct".into()),
    };
    let name_node = node
        .child_by_field_name("name")
        .ok_or("missing type name")?;
    let name = name_node
        .utf8_text(source.as_bytes())
        .map_err(|_| "invalid class name span")?;
    if !safe_ident(name) {
        return Err("unportable C# type identifier".into());
    }
    let prefix = source
        .get(..node.start_byte())
        .ok_or("invalid prefix span")?;
    let before = prefix.trim_end();
    let serializable_prefix = before.ends_with("[Serializable]");
    if before.ends_with(']') && !serializable_prefix {
        return Err("unsupported C# type attribute".into());
    }
    if serializable_prefix {
        let earlier = &before[..before.len() - "[Serializable]".len()];
        if earlier.trim_end().ends_with(']') {
            return Err("multiple C# attributes require explicit mapping".into());
        }
    }
    let raw = node
        .utf8_text(source.as_bytes())
        .map_err(|_| "invalid type span")?;
    let open = raw.find('{').ok_or("no declaration body")?;
    let expected_head = match kind {
        PlainKind::Reference => format!("publicclass{name}"),
        PlainKind::Value => format!("publicstruct{name}"),
    };
    let raw_head = compact(&raw[..open]);
    let serializable_inside = raw_head.starts_with("[Serializable]");
    if serializable_inside && serializable_prefix {
        return Err("duplicate Serializable attribute".into());
    }
    let normalized_head = raw_head.strip_prefix("[Serializable]").unwrap_or(&raw_head);
    if normalized_head != expected_head || !raw.trim_end().ends_with('}') {
        return Err("modifiers, inheritance, generics and unknown attributes unsupported".into());
    }
    let serializable_attribute = serializable_prefix || serializable_inside;
    let body = node
        .child_by_field_name("body")
        .ok_or("type body missing")?;
    if body.kind() != "declaration_list" {
        return Err("unexpected C# declaration body".into());
    }
    let mut fields = Vec::new();
    let mut cursor = body.walk();
    for member in body.named_children(&mut cursor) {
        if member.kind() != "field_declaration" {
            return Err(format!(
                "unsupported member {} (methods/inheritance not erased)",
                member.kind()
            ));
        }
        let value = member
            .utf8_text(source.as_bytes())
            .map_err(|_| "invalid field span")?;
        let token = compact(value);
        let declaration = token
            .strip_prefix("public")
            .ok_or("only public primitive fields are eligible")?;
        let (cs_type, tail) = [
            "ushort", "sbyte", "double", "ulong", "short", "float", "uint", "long", "byte", "bool",
            "int",
        ]
        .into_iter()
        .find_map(|ty| declaration.strip_prefix(ty).map(|tail| (ty, tail)))
        .ok_or("field uses unsupported type, modifier or initializer")?;
        let name = tail.strip_suffix(';').ok_or("field missing semicolon")?;
        if !safe_ident(name) || name == "new" || name == "default" {
            return Err("field is not one safe uninitialized identifier".into());
        }
        if fields.iter().any(|f: &PlainField| f.name == name) {
            return Err("duplicate field identifier".into());
        }
        let (rust_type, zero) = primitive_type(cs_type).ok_or("unknown C# primitive")?;
        fields.push(PlainField {
            name: name.into(),
            rust_type,
            zero,
        });
        if fields.len() > 64 {
            return Err("plain class exceeds bounded 64-field limit".into());
        }
    }
    if fields.is_empty() {
        return Err("empty marker or inherited class is not a data port".into());
    }
    let actual_body = body
        .utf8_text(source.as_bytes())
        .map_err(|_| "invalid body span")?;
    let expected_body = format!(
        "{{{}}}",
        fields
            .iter()
            .map(|f| format!(
                "public{}{};",
                match f.rust_type {
                    "bool" => "bool",
                    "u8" => "byte",
                    "i8" => "sbyte",
                    "i16" => "short",
                    "u16" => "ushort",
                    "i32" => "int",
                    "u32" => "uint",
                    "i64" => "long",
                    "u64" => "ulong",
                    "f32" => "float",
                    "f64" => "double",
                    _ => unreachable!(),
                },
                f.name
            ))
            .collect::<String>()
    );
    if compact(actual_body) != expected_body {
        return Err("unknown class member/comment/directive cannot be silently dropped".into());
    }
    Ok(PlainData {
        source_path: path.into(),
        name: name.into(),
        kind,
        serializable_attribute,
        fields,
    })
}

impl PlainData {
    pub fn emit_rust(&self) -> String {
        let mut out = format!(
            "// Generated from original {}. CLR/serialization parity unverified.\n",
            self.source_path
        );
        if self.serializable_attribute {
            out.push_str("// Original [Serializable] has NO CLR wire-format parity here.\n");
        }
        match self.kind {
            PlainKind::Value => {
                out.push_str(&format!(
                    "#[derive(Debug, Clone, Copy, Default, PartialEq)]\npub struct {} {{\n",
                    self.name
                ));
                for field in &self.fields {
                    out.push_str(&format!("    pub {}: {},\n", field.name, field.rust_type));
                }
                out.push_str("}\n");
            }
            PlainKind::Reference => {
                let state = format!("{}State", self.name);
                out.push_str(&format!(
                    "use std::rc::Rc;\nuse std::cell::RefCell;\n\
                     #[derive(Debug)]\npub struct {state} {{\n"
                ));
                for f in &self.fields {
                    out.push_str(&format!("    pub {}: {},\n", f.name, f.rust_type));
                }
                out.push_str("}\n");
                out.push_str(&format!(
                    "#[derive(Debug, Clone)]\npub struct {} {{ state: Rc<RefCell<{state}>> }}\n",
                    self.name
                ));
                out.push_str(&format!(
                    "impl {} {{\n    pub fn new() -> Self {{\n        Self {{ state: Rc::new(RefCell::new({state} {{\n",
                    self.name
                ));
                for f in &self.fields {
                    out.push_str(&format!("            {}: {},\n", f.name, f.zero));
                }
                out.push_str("        })) }\n    }\n");
                for f in &self.fields {
                    out.push_str(&format!(
                        "    pub fn get_{}(&self) -> {} {{ self.state.borrow().{}.clone() }}\n\
                         \x20   pub fn set_{}(&self, value: {}) {{ self.state.borrow_mut().{} = value; }}\n",
                        f.name, f.rust_type, f.name, f.name, f.rust_type, f.name
                    ));
                }
                out.push_str(&format!(
                    "    pub fn same_instance(&self, other: &Self) -> bool {{ Rc::ptr_eq(&self.state, &other.state) }}\n\
                     }}\nimpl Default for {} {{ fn default() -> Self {{ Self::new() }} }}\n",
                    self.name
                ));
            }
        }
        out
    }
}
