use serde::Serialize;
use tree_sitter::{Node, Parser};

pub const CLASS_AUTO_PROPERTY_PREVIEW_SCHEMA: &str = "rustify/csharp-auto-property-class-preview@1";
const MAX_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct ClassAutoPropertyPreview {
    pub schema: &'static str,
    pub source_path: String,
    pub class_name: String,
    pub constructor_name: String,
    pub source_methods: Vec<String>,
    pub utf16_string_units_preserved: bool,
    pub local_reference_aliasing_modeled: bool,
    pub protected_subclass_setter_supported: bool,
    pub inheritance_and_virtual_dispatch_supported: bool,
    pub clr_gc_supported: bool,
    pub native_compiler_checked: bool,
    pub verified_against_original_clr: bool,
    pub native_ready: bool,
}

fn compact(source: &str) -> String {
    source.chars().filter(|ch| !ch.is_whitespace()).collect()
}

fn text<'a>(node: Node<'_>, source: &'a str) -> Result<&'a str, String> {
    source
        .get(node.byte_range())
        .ok_or_else(|| "C# AST node has invalid UTF-8 range".into())
}

fn ident(raw: &str) -> bool {
    let mut chars = raw.chars();
    !raw.is_empty()
        && raw.len() <= 128
        && chars
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_')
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

fn collect_types<'tree>(node: Node<'tree>, result: &mut Vec<Node<'tree>>) {
    for index in 0..node.named_child_count() {
        if let Some(child) = node.named_child(index as u32) {
            match child.kind() {
                "class_declaration"
                | "struct_declaration"
                | "enum_declaration"
                | "interface_declaration"
                | "record_declaration"
                | "delegate_declaration" => {
                    result.push(child);
                }
                _ => collect_types(child, result),
            }
        }
    }
}

pub fn lower_auto_property_class_preview(
    path: &str,
    raw_source: &str,
) -> Result<ClassAutoPropertyPreview, String> {
    if !path.ends_with(".cs") || raw_source.len() > MAX_BYTES {
        return Err("expected one .cs source <= 1 MiB".into());
    }
    let source = raw_source.strip_prefix('\u{feff}').unwrap_or(raw_source);
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|err| format!("C# grammar unavailable: {err}"))?;
    let tree = parser
        .parse(source, None)
        .ok_or("C# parser returned no source tree")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err("C# parser found invalid syntax; no class preview".into());
    }
    let mut declarations = Vec::new();
    collect_types(root, &mut declarations);
    if declarations.len() != 1 || declarations[0].kind() != "class_declaration" {
        return Err("one source-local non-nested class required".into());
    }
    let class_node = declarations[0];
    let class_source = text(class_node, source)?;
    let open = class_source.find('{').ok_or("C# class body missing")?;
    let header = compact(&class_source[..open]);
    let name = header
        .strip_prefix("publicclass")
        .ok_or("only an unmodified public open class is supported")?;
    if !ident(name) {
        return Err("unsafe class identifier or unsupported bases/generic modifiers".into());
    }
    let prefix = source
        .get(..class_node.start_byte())
        .ok_or("C# class prefix span failed")?
        .trim_end();
    if prefix.ends_with(']') {
        return Err("C# class attributes require explicit CLR policy".into());
    }
    let body = class_node
        .child_by_field_name("body")
        .ok_or("C# class declaration body AST missing")?;
    let mut members = Vec::new();
    for index in 0..body.named_child_count() {
        let member = body
            .named_child(index as u32)
            .ok_or("C# class member AST missing")?;
        match member.kind() {
            "constructor_declaration" | "property_declaration" | "method_declaration" => {
                members.push((member.kind(), compact(text(member, source)?)));
            }
            other => return Err(format!("unsupported class member {other}: preview denied")),
        }
    }
    if members.len() != 5 {
        return Err("expected precisely constructor, two auto-properties, Raise and Lower".into());
    }
    let required = [
        (
            "constructor_declaration",
            format!("public{name}(stringname)=>this.Name=name;"),
        ),
        ("property_declaration", "publicstringName{get;set;}".into()),
        (
            "property_declaration",
            "publicboolRaised{get;protectedset;}".into(),
        ),
        (
            "method_declaration",
            "publicvoidRaise()=>this.Raised=true;".into(),
        ),
        (
            "method_declaration",
            "publicvoidLower()=>this.Raised=false;".into(),
        ),
    ];
    for (kind, member_text) in required {
        let count = members
            .iter()
            .filter(|(actual_kind, actual_text)| {
                *actual_kind == kind && *actual_text == member_text
            })
            .count();
        if count != 1 {
            return Err(format!(
                "unverified C# auto-property class semantics: expected {kind} {member_text}"
            ));
        }
    }
    Ok(ClassAutoPropertyPreview {
        schema: CLASS_AUTO_PROPERTY_PREVIEW_SCHEMA,
        source_path: path.into(),
        class_name: name.into(),
        constructor_name: name.into(),
        source_methods: vec!["Raise".into(), "Lower".into()],
        utf16_string_units_preserved: true,
        local_reference_aliasing_modeled: true,
        protected_subclass_setter_supported: false,
        inheritance_and_virtual_dispatch_supported: false,
        clr_gc_supported: false,
        native_compiler_checked: false,
        verified_against_original_clr: false,
        native_ready: false,
    })
}

impl ClassAutoPropertyPreview {
    pub fn emit_rust(&self) -> String {
        format!(
            "// C6 source-driven class preview: CLR parity/inheritance/GC UNVERIFIED.\n\
             // String Name stores exact UTF-16 code units; None models C# null.\n\
             #[derive(Debug)]\n\
             struct {name}State {{ name: Option<Vec<u16>>, raised: bool }}\n\
             #[derive(Debug, Clone)]\n\
             pub struct {name} {{ state: std::rc::Rc<std::cell::RefCell<{name}State>> }}\n\
             impl {name} {{\n\
                 pub fn new(name: Option<Vec<u16>>) -> Self {{\n\
                     Self {{ state: std::rc::Rc::new(std::cell::RefCell::new({name}State {{ name, raised: false }})) }}\n\
                 }}\n\
                 pub fn name(&self) -> Option<Vec<u16>> {{ self.state.borrow().name.clone() }}\n\
                 pub fn set_name(&self, name: Option<Vec<u16>>) {{ self.state.borrow_mut().name = name; }}\n\
                 pub fn raised(&self) -> bool {{ self.state.borrow().raised }}\n\
                 pub fn raise(&self) {{ self.state.borrow_mut().raised = true; }}\n\
                 pub fn lower(&self) {{ self.state.borrow_mut().raised = false; }}\n\
                 pub fn is_same_local_instance(&self, other: &Self) -> bool {{\n\
                     std::rc::Rc::ptr_eq(&self.state, &other.state)\n\
                 }}\n\
             }}\n",
            name = self.class_name
        )
    }
}
