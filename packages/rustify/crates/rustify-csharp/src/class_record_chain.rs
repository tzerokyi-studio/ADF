use serde::Serialize;
use tree_sitter::{Node, Parser};

pub const RECORD_CHAIN_PREVIEW_SCHEMA: &str = "rustify/csharp-record-chain-preview@1";
const MAX_SOURCE_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct RecordChainPreview {
    pub schema: &'static str,
    pub base_path: String,
    pub derived_path: String,
    pub base_class: String,
    pub derived_class: String,
    pub utf16_string_units_preserved: bool,
    pub float32_values_preserved: bool,
    pub local_base_field_aliasing_modeled: bool,
    pub base_constructor_chaining_modeled: bool,
    pub clr_polymorphic_object_identity_supported: bool,
    pub clr_virtual_dispatch_supported: bool,
    pub clr_gc_supported: bool,
    pub original_clr_executed: bool,
    pub verified_against_original_clr: bool,
    pub native_ready: bool,
}

fn compact(source: &str) -> String {
    source.chars().filter(|ch| !ch.is_whitespace()).collect()
}

fn node_text<'a>(node: Node<'_>, source: &'a str) -> Result<&'a str, String> {
    source
        .get(node.byte_range())
        .ok_or_else(|| "C# AST span exceeded source".into())
}

fn safe_ident(raw: &str) -> bool {
    let mut chars = raw.chars();
    !raw.is_empty()
        && raw.len() <= 128
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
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

fn collect_types<'tree>(node: Node<'tree>, out: &mut Vec<Node<'tree>>) {
    for i in 0..node.named_child_count() {
        if let Some(child) = node.named_child(i as u32) {
            match child.kind() {
                "class_declaration"
                | "struct_declaration"
                | "enum_declaration"
                | "interface_declaration"
                | "record_declaration"
                | "delegate_declaration" => {
                    out.push(child);
                }
                _ => collect_types(child, out),
            }
        }
    }
}

fn source_members(
    path: &str,
    source: &str,
    name: &str,
    base: Option<&str>,
) -> Result<Vec<(String, String)>, String> {
    if !path.ends_with(".cs") || source.len() > MAX_SOURCE_BYTES {
        return Err("record class preview expects one .cs source <= 1 MiB".into());
    }
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|e| format!("C# parser unavailable: {e}"))?;
    let tree = parser
        .parse(source, None)
        .ok_or("C# parse returned no tree")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err("C# syntax error: record-chain preview denied".into());
    }
    if !source.contains("namespace Assets.OVR.Scripts;") {
        return Err("Record hierarchy requires original source namespace".into());
    }
    let mut types = Vec::new();
    collect_types(root, &mut types);
    if types.len() != 1 || types[0].kind() != "class_declaration" {
        return Err("one top-level C# class per file required".into());
    }
    let declaration = types[0];
    let body_src = node_text(declaration, source)?;
    let opening = body_src.find('{').ok_or("class declaration body missing")?;
    let header = compact(&body_src[..opening]);
    let expected_header = match base {
        Some(b) => format!("publicclass{name}:{b}"),
        None => format!("publicclass{name}"),
    };
    if header != expected_header {
        return Err("unexpected class modifiers, generic constraints or base class".into());
    }
    let prefix = source
        .get(..declaration.start_byte())
        .ok_or("class prefix invalid")?
        .trim_end();
    if prefix.ends_with(']') {
        return Err("class attributes require explicit semantic mapping".into());
    }
    let body = declaration
        .child_by_field_name("body")
        .ok_or("C# class body field missing")?;
    let mut members = Vec::new();
    for i in 0..body.named_child_count() {
        let m = body
            .named_child(i as u32)
            .ok_or("C# class member missing")?;
        match m.kind() {
            "field_declaration" | "constructor_declaration" => {
                members.push((m.kind().to_string(), compact(node_text(m, source)?)));
            }
            other => return Err(format!("unsupported class member {other}")),
        }
    }
    Ok(members)
}

fn require_members(actual: &[(String, String)], expected: &[(&str, String)]) -> Result<(), String> {
    if actual.len() != expected.len() {
        return Err("class has unexpected fields/constructors; preview denied".into());
    }
    for (kind, text) in expected {
        if actual
            .iter()
            .filter(|(k, t)| k == kind && t == text)
            .count()
            != 1
        {
            return Err(format!("C# member shape changed: {kind} {text}"));
        }
    }
    Ok(())
}

pub(crate) fn verify_base_record_source(path: &str, source: &str) -> Result<(), String> {
    let base_members = source_members(path, source, "Record", None)?;
    let expected = [
        ("field_declaration", "publicstringcategory;".into()),
        ("field_declaration", "publicstringmessage;".into()),
        (
            "constructor_declaration",
            "publicRecord(stringcat,stringmsg){this.category=cat;this.message=msg;}".into(),
        ),
    ];
    require_members(&base_members, &expected)
}

pub fn lower_record_chain_preview(
    base_path: &str,
    base_source: &str,
    derived_path: &str,
    derived_source: &str,
) -> Result<RecordChainPreview, String> {
    let base_name = "Record";
    let derived_name = "RangedRecord";
    if !safe_ident(base_name) || !safe_ident(derived_name) {
        return Err("unsafe class name".into());
    }
    verify_base_record_source(base_path, base_source)?;
    let derived_members =
        source_members(derived_path, derived_source, derived_name, Some(base_name))?;
    let derived_expected = [
        ("field_declaration", "publicfloatvalue;".into()),
        ("field_declaration", "publicfloatmin;".into()),
        ("field_declaration", "publicfloatmax;".into()),
        (
            "constructor_declaration",
            format!(
                "public{derived_name}(stringcat,stringmsg,floatval,floatminVal,floatmaxVal):base(cat,msg){{this.value=val;this.min=minVal;this.max=maxVal;}}"
            ),
        ),
    ];
    require_members(&derived_members, &derived_expected)?;
    Ok(RecordChainPreview {
        schema: RECORD_CHAIN_PREVIEW_SCHEMA,
        base_path: base_path.into(),
        derived_path: derived_path.into(),
        base_class: base_name.into(),
        derived_class: derived_name.into(),
        utf16_string_units_preserved: true,
        float32_values_preserved: true,
        local_base_field_aliasing_modeled: true,
        base_constructor_chaining_modeled: true,
        clr_polymorphic_object_identity_supported: false,
        clr_virtual_dispatch_supported: false,
        clr_gc_supported: false,
        original_clr_executed: false,
        verified_against_original_clr: false,
        native_ready: false,
    })
}

impl RecordChainPreview {
    pub fn emit_rust(&self) -> String {
        r#"// C6 preview of Record + RangedRecord. CLR inheritance/GC/identity unverified.
use std::{cell::RefCell, rc::Rc};

#[derive(Debug)]
struct RecordState {
    category: Option<Vec<u16>>,
    message: Option<Vec<u16>>,
}
#[derive(Debug, Clone)]
pub struct Record {
    state: Rc<RefCell<RecordState>>,
}
impl Record {
    pub fn new(category: Option<Vec<u16>>, message: Option<Vec<u16>>) -> Self {
        Self { state: Rc::new(RefCell::new(RecordState { category, message })) }
    }
    pub fn category(&self) -> Option<Vec<u16>> { self.state.borrow().category.clone() }
    pub fn message(&self) -> Option<Vec<u16>> { self.state.borrow().message.clone() }
    pub fn set_category(&self, v: Option<Vec<u16>>) { self.state.borrow_mut().category = v; }
    pub fn set_message(&self, v: Option<Vec<u16>>) { self.state.borrow_mut().message = v; }
    pub fn same_local_record(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.state, &other.state)
    }
}

#[derive(Debug)]
struct RangedRecordState {
    base: Record,
    value: f32,
    min: f32,
    max: f32,
}
#[derive(Debug, Clone)]
pub struct RangedRecord {
    state: Rc<RefCell<RangedRecordState>>,
}
impl RangedRecord {
    pub fn new(
        category: Option<Vec<u16>>,
        message: Option<Vec<u16>>,
        value: f32,
        min: f32,
        max: f32,
    ) -> Self {
        let base = Record::new(category, message);
        Self {
            state: Rc::new(RefCell::new(RangedRecordState { base, value, min, max })),
        }
    }
    // Only the shared base fields are modeled, not CLR polymorphic identity.
    pub fn as_record(&self) -> Record { self.state.borrow().base.clone() }
    pub fn value(&self) -> f32 { self.state.borrow().value }
    pub fn min(&self) -> f32 { self.state.borrow().min }
    pub fn max(&self) -> f32 { self.state.borrow().max }
    pub fn set_value(&self, v: f32) { self.state.borrow_mut().value = v; }
    pub fn set_min(&self, v: f32) { self.state.borrow_mut().min = v; }
    pub fn set_max(&self, v: f32) { self.state.borrow_mut().max = v; }
    pub fn same_local_ranged(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.state, &other.state)
    }
}
"#
        .to_string()
    }
}
