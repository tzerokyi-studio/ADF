use serde::Serialize;
use std::collections::BTreeSet;
use tree_sitter::{Node, Parser};

pub const CSHARP_ENUM_SCHEMA: &str = "rustify/csharp-enum-source@1";
const MAX_BYTES: usize = 1024 * 1024;
const MAX_MEMBERS: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EnumMember {
    pub name: String,
    pub value: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EnumTranslation {
    pub schema: &'static str,
    pub source_path: String,
    pub name: String,
    pub members: Vec<EnumMember>,
    pub is_flags: bool,
    pub is_obsolete: bool,
    pub rust_underlying_type: String,
    pub generated_rust_compiled: bool,
    pub verified_against_original_clr: bool,
}

fn source_text<'a>(node: Node<'_>, source: &'a str) -> Result<&'a str, String> {
    source
        .get(node.byte_range())
        .ok_or_else(|| "invalid C# source byte span".to_string())
}

fn identifier(raw: &str) -> bool {
    let mut chars = raw.chars();
    !raw.is_empty()
        && raw.len() <= 128
        && chars
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
        && !matches!(
            raw,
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
                | "yield"
                | "try"
                | "abstract"
                | "become"
                | "box"
                | "gen"
                | "macro"
                | "override"
                | "priv"
                | "typeof"
                | "unsized"
                | "virtual"
        )
}

fn declaration_text<'a>(source: &'a str, node: Node<'_>) -> Result<(&'a str, &'a str), String> {
    let raw = source_text(node, source)?;
    let open = raw.find('{').ok_or("enum body missing opening brace")?;
    let close = raw.rfind('}').ok_or("enum body missing closing brace")?;
    if close <= open {
        return Err("invalid enum body bounds".into());
    }
    Ok((&raw[..open], &raw[open + 1..close]))
}

fn enum_children<'tree>(node: Node<'tree>, target: &mut Vec<Node<'tree>>) {
    for index in 0..node.named_child_count() {
        if let Some(child) = node.named_child(index as u32) {
            if child.kind() == "enum_member_declaration" {
                target.push(child);
            } else {
                enum_children(child, target);
            }
        }
    }
}

fn find_enum<'tree>(
    node: Node<'tree>,
    enums: &mut Vec<Node<'tree>>,
    other_types: &mut Vec<String>,
) {
    for index in 0..node.named_child_count() {
        if let Some(child) = node.named_child(index as u32) {
            match child.kind() {
                "enum_declaration" => enums.push(child),
                "class_declaration"
                | "struct_declaration"
                | "interface_declaration"
                | "record_declaration"
                | "delegate_declaration" => {
                    other_types.push(child.kind().to_string());
                }
                _ => find_enum(child, enums, other_types),
            }
        }
    }
}

pub fn lower_csharp_enum(path: &str, raw_source: &str) -> Result<EnumTranslation, String> {
    if !path.ends_with(".cs") || raw_source.len() > MAX_BYTES {
        return Err("enum input must be a .cs source <= 1 MiB".into());
    }
    let source = raw_source.strip_prefix('\u{feff}').unwrap_or(raw_source);
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|e| format!("C# grammar unavailable: {e}"))?;
    let tree = parser
        .parse(source, None)
        .ok_or("C# parser returned no source tree")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err("invalid C# AST; no native enum output".into());
    }
    let mut declarations = Vec::new();
    let mut other_types = Vec::new();
    find_enum(root, &mut declarations, &mut other_types);
    if declarations.len() != 1 || !other_types.is_empty() {
        return Err(format!(
            "expected exactly one standalone enum; found {} enums and {} other declarations",
            declarations.len(),
            other_types.len()
        ));
    }
    let enum_node = declarations[0];
    let (header, _body) = declaration_text(source, enum_node)?;
    let prefix = source
        .get(..enum_node.start_byte())
        .ok_or("invalid enum prefix span")?
        .trim_end();
    let prefix_flags = prefix.ends_with("[Flags]") || prefix.ends_with("[System.Flags]");
    let prefix_obsolete = prefix.ends_with("[Obsolete]") || prefix.ends_with("[System.Obsolete]");
    if prefix.ends_with(']') && !prefix_flags && !prefix_obsolete {
        return Err("unknown C# enum attributes are not safe to ignore".into());
    }
    if prefix_flags || prefix_obsolete {
        let prior = prefix
            .strip_suffix("[Flags]")
            .or_else(|| prefix.strip_suffix("[System.Flags]"))
            .or_else(|| prefix.strip_suffix("[Obsolete]"))
            .or_else(|| prefix.strip_suffix("[System.Obsolete]"))
            .ok_or("bad C# enum attribute boundary")?
            .trim_end();
        if prior.ends_with(']') {
            return Err("multiple enum attributes require independent lowering".into());
        }
    }
    let header = header.trim_start();
    let inline_flags = header.starts_with("[Flags]") || header.starts_with("[System.Flags]");
    let inline_obsolete =
        header.starts_with("[Obsolete]") || header.starts_with("[System.Obsolete]");
    let header = if let Some(rest) = header.strip_prefix("[Flags]") {
        rest.trim_start()
    } else if let Some(rest) = header.strip_prefix("[System.Flags]") {
        rest.trim_start()
    } else if let Some(rest) = header.strip_prefix("[Obsolete]") {
        rest.trim_start()
    } else if let Some(rest) = header.strip_prefix("[System.Obsolete]") {
        rest.trim_start()
    } else {
        header
    };
    if (prefix_flags || inline_flags) && (prefix_obsolete || inline_obsolete) {
        return Err("combined enum attributes not yet supported".into());
    }
    let is_flags = prefix_flags || inline_flags;
    let is_obsolete = prefix_obsolete || inline_obsolete;
    let (header, underlying) = match header.split_once(':') {
        Some((left, right)) => (left.trim_end(), right.trim()),
        None => (header, "int"),
    };
    let rust_underlying_type = match underlying {
        "sbyte" => "i8",
        "byte" => "u8",
        "short" => "i16",
        "ushort" => "u16",
        "int" => "i32",
        "uint" => "u32",
        "long" => "i64",
        _ => {
            return Err(
                "unsupported enum underlying type (ulong/native aliases not lowered)".into(),
            );
        }
    };
    let header_words: Vec<&str> = header.split_whitespace().collect();
    let name = match header_words.as_slice() {
        ["enum", name] | ["public", "enum", name] | ["internal", "enum", name] => *name,
        _ => {
            return Err(
                "unsupported enum declaration: attributes, underlying type, or modifiers".into(),
            );
        }
    };
    if !identifier(name) {
        return Err("unsafe or unsupported enum type identifier".into());
    }
    let mut nodes = Vec::new();
    enum_children(enum_node, &mut nodes);
    if nodes.is_empty() || nodes.len() > MAX_MEMBERS {
        return Err("enum must declare 1..=256 members".into());
    }
    let mut names = BTreeSet::new();
    let mut discriminants = BTreeSet::new();
    let mut next_value = Some(0_i64);
    let mut members: Vec<EnumMember> = Vec::new();
    for node in nodes {
        let raw_member = source_text(node, source)?.trim();
        let (raw_member, description) = if let Some(tail) = raw_member.strip_prefix('[') {
            let boundary = tail.find(']').ok_or("unclosed enum member attribute")?;
            let annotation = tail[..boundary].trim();
            let literal = annotation
                .strip_prefix("Description(\"")
                .or_else(|| annotation.strip_prefix("System.ComponentModel.Description(\""))
                .and_then(|value| value.strip_suffix("\")"))
                .ok_or("unsupported enum member attribute")?;
            if literal.is_empty()
                || !literal
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b' ' | b'.'))
            {
                return Err("unsupported Description attribute literal".into());
            }
            let member = tail[boundary + 1..].trim_start();
            if member.starts_with('[') {
                return Err("multiple enum member attributes unsupported".into());
            }
            (member, Some(literal.to_owned()))
        } else {
            (raw_member, None)
        };
        if is_flags && description.is_some() {
            return Err("Flags Description metadata needs alias-safe lowering".into());
        }
        let parts: Vec<&str> = raw_member.split('=').map(str::trim).collect();
        let (member_name, value) = match parts.as_slice() {
            [member_name] => (
                *member_name,
                next_value.ok_or("implicit enum discriminant overflowed i64")?,
            ),
            [member_name, value] => {
                let value = if is_flags && value.contains('|') {
                    let mut bits = 0_i64;
                    for term in value.split('|').map(str::trim) {
                        let known = members
                            .iter()
                            .find(|member| member.name == term)
                            .ok_or_else(|| {
                                format!("unknown/forward flags constant {term} for {member_name}")
                            })?;
                        bits |= known.value;
                    }
                    bits
                } else {
                    let literal = value.replace('_', "");
                    if rust_underlying_type.starts_with('u') && literal.starts_with('-') {
                        return Err(format!("negative unsigned enum constant for {member_name}"));
                    }
                    if let Some(hex) = literal
                        .strip_prefix("0x")
                        .or_else(|| literal.strip_prefix("0X"))
                    {
                        i64::from_str_radix(hex, 16)
                            .map_err(|_| format!("invalid hex enum constant for {member_name}"))?
                    } else if !literal.is_empty()
                        && literal
                            .trim_start_matches('-')
                            .bytes()
                            .all(|c| c.is_ascii_digit())
                    {
                        literal.parse::<i64>().map_err(|_| {
                            format!("enum constant out of i64 range for {member_name}")
                        })?
                    } else {
                        return Err(format!("unsupported enum constant for {member_name}"));
                    }
                };
                (*member_name, value)
            }
            _ => return Err("nonliteral enum initializer or member syntax".into()),
        };
        if !(match rust_underlying_type {
            "i8" => (i8::MIN as i64..=i8::MAX as i64).contains(&value),
            "u8" => (0..=u8::MAX as i64).contains(&value),
            "i16" => (i16::MIN as i64..=i16::MAX as i64).contains(&value),
            "u16" => (0..=u16::MAX as i64).contains(&value),
            "i32" => (i32::MIN as i64..=i32::MAX as i64).contains(&value),
            "u32" => (0..=u32::MAX as i64).contains(&value),
            "i64" => true,
            _ => false,
        }) {
            return Err(format!(
                "enum constant outside {rust_underlying_type} range for {member_name}"
            ));
        }
        if !identifier(member_name) || !names.insert(member_name.to_owned()) {
            return Err(format!("duplicate/unsafe enum member: {member_name}"));
        }
        if !discriminants.insert(value) && !is_flags {
            return Err(format!(
                "duplicate discriminant {value}: C# enum alias requires separate lowering"
            ));
        }
        members.push(EnumMember {
            name: member_name.to_owned(),
            value,
            description,
        });
        next_value = value.checked_add(1);
    }
    Ok(EnumTranslation {
        schema: CSHARP_ENUM_SCHEMA,
        source_path: path.into(),
        name: name.into(),
        members,
        is_flags,
        is_obsolete,
        rust_underlying_type: rust_underlying_type.into(),
        generated_rust_compiled: false,
        verified_against_original_clr: false,
    })
}

impl EnumTranslation {
    pub fn emit_rust(&self) -> String {
        if self.is_flags {
            let mut rust = format!(
                "// Bounded C# Flags enum; CLR string formatting/parity unverified.\n\
                 #[repr(transparent)]\n\
                 #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n\
                 pub struct {}(pub {});\n",
                self.name, self.rust_underlying_type
            );
            rust.push_str(&format!(
                "#[allow(non_upper_case_globals)]\nimpl {} {{\n",
                self.name
            ));
            for member in &self.members {
                rust.push_str(&format!(
                    "    pub const {}: Self = Self({});\n",
                    member.name, member.value
                ));
            }
            rust.push_str(&format!(
                "    pub const fn bits(self) -> {} {{ self.0 }}\n}}\n",
                self.rust_underlying_type
            ));
            for (trait_name, method, operator) in [
                ("BitOr", "bitor", "|"),
                ("BitAnd", "bitand", "&"),
                ("BitXor", "bitxor", "^"),
            ] {
                rust.push_str(&format!(
                    "impl std::ops::{trait_name} for {} {{\n    type Output = Self;\n    fn {method}(self, rhs: Self) -> Self {{ Self(self.0 {operator} rhs.0) }}\n}}\n",
                    self.name
                ));
            }
            rust.push_str(&format!(
                "impl std::ops::Not for {} {{\n    type Output = Self;\n    fn not(self) -> Self {{ Self(!self.0) }}\n}}\n",
                self.name
            ));
            return rust;
        }
        let mut rust = format!(
            "// Generated from a bounded C# enum; original CLR parity unverified.\n\
             #[repr({})]\n\
             #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n",
            self.rust_underlying_type
        );
        if self.is_obsolete {
            rust.push_str("#[deprecated(note = \"Original C# enum was marked [Obsolete]\")]\n");
        }
        rust.push_str(&format!("pub enum {} {{\n", self.name));
        for member in &self.members {
            rust.push_str(&format!("    {} = {},\n", member.name, member.value));
        }
        rust.push_str("}\n");
        if self
            .members
            .iter()
            .any(|member| member.description.is_some())
        {
            rust.push_str(&format!(
                "impl {} {{\n    /// Original C# DescriptionAttribute, when present.\n    pub const fn description(self) -> Option<&'static str> {{\n        match self {{\n",
                self.name
            ));
            for member in &self.members {
                let value = member.description.as_ref().map_or_else(
                    || "None".to_owned(),
                    |description| format!("Some({description:?})"),
                );
                rust.push_str(&format!(
                    "            Self::{} => {},\n",
                    member.name, value
                ));
            }
            rust.push_str("        }\n    }\n}\n");
        }
        rust
    }
}
