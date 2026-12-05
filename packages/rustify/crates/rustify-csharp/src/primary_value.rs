use serde::Serialize;
use tree_sitter::{Node, Parser};

pub const PRIMARY_VALUE_SCHEMA: &str = "rustify/csharp-primary-value@1";
const MAX_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct PrimaryValueTranslation {
    pub schema: &'static str,
    pub source_path: String,
    pub name: String,
    pub field: String,
    pub parameter: String,
    pub csharp_primitive: String,
    pub rust_primitive: String,
    pub equality_object_type_checked: bool,
    pub hash_native_algorithm_lowered: bool,
    pub string_formatting_invariant_only: bool,
    pub native_compiler_checked: bool,
    pub verified_against_original_clr: bool,
}

fn name_safe(input: &str) -> bool {
    let mut chars = input.chars();
    !input.is_empty()
        && input.len() <= 128
        && chars
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
        && !matches!(
            input,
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

fn compact(source: &str) -> String {
    source.chars().filter(|ch| !ch.is_whitespace()).collect()
}

fn source_text<'a>(node: Node<'_>, source: &'a str) -> Result<&'a str, String> {
    source
        .get(node.byte_range())
        .ok_or_else(|| "invalid C# source AST span".to_string())
}

fn find_types<'a>(node: Node<'a>, types: &mut Vec<Node<'a>>) {
    for index in 0..node.named_child_count() {
        if let Some(child) = node.named_child(index as u32) {
            match child.kind() {
                "struct_declaration"
                | "enum_declaration"
                | "class_declaration"
                | "record_declaration"
                | "interface_declaration"
                | "delegate_declaration" => {
                    types.push(child);
                }
                _ => find_types(child, types),
            }
        }
    }
}

pub fn lower_primary_value_source(
    path: &str,
    raw_source: &str,
) -> Result<PrimaryValueTranslation, String> {
    if !path.ends_with(".cs") || raw_source.len() > MAX_BYTES {
        return Err("primary-value input must be one .cs file <= 1 MiB".into());
    }
    let source = raw_source.strip_prefix('\u{feff}').unwrap_or(raw_source);
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|e| format!("C# parser unavailable: {e}"))?;
    let tree = parser
        .parse(source, None)
        .ok_or("C# parser returned no tree")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err("invalid C# syntax: no native primary value output".into());
    }
    let mut types = Vec::new();
    find_types(root, &mut types);
    if types.len() != 1 || types[0].kind() != "struct_declaration" {
        return Err(
            "one standalone primitive struct required; cross-type linking unsupported".into(),
        );
    }
    let node = types[0];
    let declaration = source_text(node, source)?;
    let open = declaration
        .find('{')
        .ok_or("struct body opening brace not found")?;
    let close = declaration
        .rfind('}')
        .ok_or("struct body closing brace not found")?;
    if close <= open {
        return Err("invalid C# struct bounds".into());
    }
    let header = compact(&declaration[..open]);
    let after_keyword = header
        .strip_prefix("publicstruct")
        .ok_or("only public non-generic non-attribute C# primary structs supported")?;
    let left = after_keyword
        .find('(')
        .ok_or("missing primary constructor")?;
    if !after_keyword.ends_with(')') {
        return Err("unsupported primary constructor syntax, base list or attributes".into());
    }
    let name = &after_keyword[..left];
    if !name_safe(name) {
        return Err("unsafe primary-value type name".into());
    }
    let params = &after_keyword[left + 1..after_keyword.len() - 1];
    let (primitive, parameter) = if let Some(p) = params.strip_prefix("long") {
        ("long", p)
    } else if let Some(p) = params.strip_prefix("int") {
        ("int", p)
    } else {
        return Err("only single signed long/int primary constructor supported".into());
    };
    if !name_safe(parameter) || parameter == name {
        return Err("unsafe primary-constructor parameter".into());
    }
    let type_child = node
        .child_by_field_name("body")
        .ok_or("missing C# struct declaration list")?;
    let mut fields = Vec::new();
    let mut methods = Vec::new();
    for index in 0..type_child.named_child_count() {
        let child = type_child
            .named_child(index as u32)
            .ok_or("missing struct body member")?;
        match child.kind() {
            "field_declaration" => fields.push(child),
            "method_declaration" => methods.push(child),
            _ => {
                return Err(format!(
                    "unsupported C# primary-value member: {}",
                    child.kind()
                ));
            }
        }
    }
    if fields.len() != 1 || methods.len() != 3 {
        return Err(
            "expected one initialized private field and three overridden primitive methods".into(),
        );
    }
    let field_decl = compact(source_text(fields[0], source)?);
    let start = format!("private{primitive}");
    let rest = field_decl
        .strip_prefix(&start)
        .ok_or("expected one private signed primitive field")?;
    let (field, initializer) = rest
        .split_once('=')
        .ok_or("missing value-struct field initializer")?;
    if !name_safe(field) || initializer != format!("{parameter};") || field == name {
        return Err(
            "field must be initialized directly from its primary-constructor parameter".into(),
        );
    }
    let expected = [
        format!(
            "publicoverrideboolEquals(objectobj)=>objis{name}id&&this.{field}.Equals(id.{field});"
        ),
        format!("publicoverrideintGetHashCode()=>this.{field}.GetHashCode();"),
        format!("publicoverridestringToString()=>this.{field}.ToString();"),
    ];
    let actual: Vec<String> = methods
        .iter()
        .map(|m| source_text(*m, source).map(compact))
        .collect::<Result<_, _>>()?;
    for candidate in &expected {
        if !actual.contains(candidate) {
            return Err(
                "unverified Equals/GetHashCode/ToString semantics: native output denied".into(),
            );
        }
    }
    Ok(PrimaryValueTranslation {
        schema: PRIMARY_VALUE_SCHEMA,
        source_path: path.into(),
        name: name.into(),
        field: field.into(),
        parameter: parameter.into(),
        csharp_primitive: primitive.into(),
        rust_primitive: if primitive == "long" { "i64" } else { "i32" }.into(),
        equality_object_type_checked: true,
        hash_native_algorithm_lowered: true,
        string_formatting_invariant_only: true,
        native_compiler_checked: false,
        verified_against_original_clr: false,
    })
}

impl PrimaryValueTranslation {
    pub fn emit_rust(&self) -> String {
        let hash = if self.csharp_primitive == "long" {
            format!(
                "(self.{} as i32) ^ ((self.{} >> 32) as i32)",
                self.field, self.field
            )
        } else {
            format!("self.{}", self.field)
        };
        format!(
            "// Source-derived C# primary value slice. CLR parity UNVERIFIED.\n\
             // Formatting is invariant decimal only; .NET current-culture output not modeled.\n\
             #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]\n\
             pub struct {name} {{\n    {field}: {ty},\n}}\n\
             impl {name} {{\n\
                 pub fn new({param}: {ty}) -> Self {{ Self {{ {field}: {param} }} }}\n\
                 pub fn equals_boxed(&self, obj: &dyn std::any::Any) -> bool {{\n\
                     obj.downcast_ref::<Self>().is_some_and(|other| self.{field} == other.{field})\n\
                 }}\n\
                 pub fn get_hash_code(&self) -> i32 {{ {hash} }}\n\
                 pub fn to_string(&self) -> String {{ self.{field}.to_string() }}\n\
             }}\n",
            name = self.name,
            field = self.field,
            ty = self.rust_primitive,
            param = self.parameter,
        )
    }
}
