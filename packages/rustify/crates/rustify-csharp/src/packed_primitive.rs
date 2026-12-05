use serde::Serialize;
use tree_sitter::{Node, Parser};

const MAX_BYTES: usize = 1024 * 1024;
const LAYOUT_ATTR: &str = "[StructLayout(LayoutKind.Sequential,Pack=1)]";

#[derive(Debug, Clone, Serialize)]
pub struct PackedPrimitiveField {
    pub name: String,
    pub rust_type: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PackedPrimitiveTranslation {
    pub source_path: String,
    pub name: String,
    pub fields: Vec<PackedPrimitiveField>,
    pub packed_alignment: usize,
    pub native_compiler_checked: bool,
    pub verified_against_original_clr: bool,
}

fn text<'a>(node: Node<'_>, source: &'a str) -> Result<&'a str, String> {
    source
        .get(node.byte_range())
        .ok_or("invalid C# AST byte span".into())
}

fn compact(raw: &str) -> String {
    raw.chars().filter(|c| !c.is_whitespace()).collect()
}

fn ident(name: &str) -> bool {
    let mut chars = name.chars();
    name.len() <= 128
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !matches!(
            name,
            "Self"
                | "self"
                | "super"
                | "crate"
                | "mod"
                | "type"
                | "struct"
                | "fn"
                | "impl"
                | "match"
                | "enum"
                | "ref"
                | "use"
                | "pub"
                | "where"
                | "const"
                | "let"
                | "move"
                | "as"
                | "static"
                | "trait"
                | "unsafe"
                | "async"
                | "await"
                | "loop"
        )
}

fn types<'a>(node: Node<'a>, found: &mut Vec<Node<'a>>) {
    for i in 0..node.named_child_count() {
        if let Some(child) = node.named_child(i as u32) {
            match child.kind() {
                "struct_declaration"
                | "class_declaration"
                | "interface_declaration"
                | "record_declaration"
                | "enum_declaration"
                | "delegate_declaration" => found.push(child),
                _ => types(child, found),
            }
        }
    }
}

pub fn lower_packed_primitive_struct(
    path: &str,
    raw: &str,
) -> Result<PackedPrimitiveTranslation, String> {
    if !path.ends_with(".cs") || raw.len() > MAX_BYTES {
        return Err("packed struct source must be a bounded .cs file".into());
    }
    let source = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|e| format!("C# parser unavailable: {e}"))?;
    let tree = parser
        .parse(source, None)
        .ok_or("C# parse returned no tree")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err("C# source parse error".into());
    }
    let mut found = Vec::new();
    types(root, &mut found);
    if found.len() != 1 || found[0].kind() != "struct_declaration" {
        return Err("one standalone packed primitive struct required".into());
    }
    let node = found[0];
    let decl = text(node, source)?;
    let open = decl.find('{').ok_or("struct opening brace missing")?;
    let header = compact(&decl[..open]);
    let (header, inline_layout) = match header.strip_prefix(LAYOUT_ATTR) {
        Some(rest) => (rest, true),
        None => (header.as_str(), false),
    };
    let prefix = compact(
        source
            .get(..node.start_byte())
            .ok_or("invalid prefix span")?,
    );
    let prefix_layout = prefix.ends_with(LAYOUT_ATTR);
    if !inline_layout && !prefix_layout {
        return Err("explicit Pack=1 sequential struct attribute required".into());
    }
    if header.contains('[') || header.contains(']') {
        return Err("unknown packed struct attributes unsupported".into());
    }
    let name = header
        .strip_prefix("publicstruct")
        .ok_or("public non-generic C# struct required")?;
    if !ident(name) {
        return Err("invalid or unsafe native packed struct identifier".into());
    }
    let body = node
        .child_by_field_name("body")
        .ok_or("packed struct declaration list missing")?;
    let mut fields = Vec::new();
    for i in 0..body.named_child_count() {
        let member = body.named_child(i as u32).ok_or("missing struct member")?;
        if member.kind() != "field_declaration" {
            return Err(format!(
                "packed struct member {} is not a plain field",
                member.kind()
            ));
        }
        let declaration = compact(text(member, source)?);
        let rest = declaration
            .strip_prefix("public")
            .ok_or("only instance public primitive fields supported")?;
        let primitives = [
            ("IntPtr", "isize"),
            ("ushort", "u16"),
            ("short", "i16"),
            ("ulong", "u64"),
            ("long", "i64"),
            ("uint", "u32"),
            ("int", "i32"),
            ("double", "f64"),
            ("float", "f32"),
            ("sbyte", "i8"),
            ("byte", "u8"),
        ];
        let (rust_type, field) = primitives
            .iter()
            .find_map(|&(csharp, rust)| rest.strip_prefix(csharp).map(|field| (rust, field)))
            .ok_or("interop packed field outside plain numeric/IntPtr subset")?;
        let name = field
            .strip_suffix(';')
            .ok_or("packed field must end in semicolon")?;
        if !ident(name) {
            return Err("unsupported packed field name, initializer or array".into());
        }
        fields.push(PackedPrimitiveField {
            name: name.into(),
            rust_type: rust_type.into(),
        });
    }
    if fields.is_empty() || fields.len() > 64 {
        return Err("packed struct must have 1..=64 primitive fields".into());
    }
    Ok(PackedPrimitiveTranslation {
        source_path: path.into(),
        name: name.into(),
        fields,
        packed_alignment: 1,
        native_compiler_checked: false,
        verified_against_original_clr: false,
    })
}

impl PackedPrimitiveTranslation {
    pub fn emit_rust(&self) -> String {
        let mut out = format!(
            "// Source-derived C# sequential Pack=1 numeric fields only.\n\
             // IntPtr is represented as pointer-width signed integer.\n\
             // Original CLR/Unity interoperability remains unverified.\n\
             #[allow(non_camel_case_types, non_snake_case)]\n\
             #[repr(C, packed(1))]\n\
             #[derive(Clone, Copy, Default)]\n\
             pub struct {} {{\n",
            self.name
        );
        for field in &self.fields {
            out.push_str(&format!("    pub {}: {},\n", field.name, field.rust_type));
        }
        out.push_str("}\n");
        out
    }
}
