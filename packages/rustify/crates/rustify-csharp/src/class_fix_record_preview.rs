use crate::class_record_chain::verify_base_record_source;
use serde::Serialize;
use tree_sitter::{Node, Parser};

pub const FIX_RECORD_PREVIEW_SCHEMA: &str = "rustify/csharp-fix-record-mock-bridge@1";
const MAX_SOURCE_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct FixRecordBridgePreview {
    pub schema: &'static str,
    pub base_path: String,
    pub delegate_path: String,
    pub fix_path: String,
    pub class_name: String,
    pub dependency: String,
    pub mock_callback_signature: String,
    pub constructor_base_chain_verified: bool,
    pub nullable_utf16_array_aliasing_modeled: bool,
    pub local_mock_object_aliasing_modeled: bool,
    pub local_callback_storage_modeled: bool,
    pub real_unity_object_supported: bool,
    pub clr_multicast_delegate_supported: bool,
    pub clr_delegate_equality_supported: bool,
    pub clr_polymorphic_object_identity_supported: bool,
    pub clr_gc_supported: bool,
    pub original_clr_executed: bool,
    pub verified_against_original_clr: bool,
    pub native_ready: bool,
}

fn compact(input: &str) -> String {
    input.chars().filter(|c| !c.is_whitespace()).collect()
}

fn source_text<'a>(node: Node<'_>, source: &'a str) -> Result<&'a str, String> {
    source
        .get(node.byte_range())
        .ok_or_else(|| "invalid C# AST UTF-8 node range".to_string())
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
                | "delegate_declaration" => out.push(child),
                _ => collect_types(child, out),
            }
        }
    }
}

fn parse_source_type(
    path: &str,
    source: &str,
    expected: &str,
) -> Result<(String, Vec<(String, String)>), String> {
    if !path.ends_with(".cs") || source.len() > MAX_SOURCE_BYTES {
        return Err("expected .cs input <=1MiB".into());
    }
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|e| format!("C# parser unavailable: {e}"))?;
    let tree = parser.parse(source, None).ok_or("C# parser failed")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err("invalid C# syntax; no native preview".into());
    }
    if !source.contains("namespace Assets.OVR.Scripts;") {
        return Err("FixRecord family requires original Assets.OVR.Scripts namespace".into());
    }
    let mut types = Vec::new();
    collect_types(root, &mut types);
    if types.len() != 1 || types[0].kind() != expected {
        return Err(format!("one {expected} required, with no nested types"));
    }
    let node = types[0];
    let prefix = source
        .get(..node.start_byte())
        .ok_or("C# prefix invalid")?
        .trim_end();
    if prefix.ends_with(']') {
        return Err("C# attributes unsupported for FixRecord mock preview".into());
    }
    let whole = compact(source_text(node, source)?);
    let mut members = Vec::new();
    if expected == "class_declaration" {
        let body = node
            .child_by_field_name("body")
            .ok_or("C# class body missing")?;
        for i in 0..body.named_child_count() {
            let member = body.named_child(i as u32).ok_or("class member missing")?;
            match member.kind() {
                "field_declaration" | "constructor_declaration" => members.push((
                    member.kind().to_string(),
                    compact(source_text(member, source)?),
                )),
                other => return Err(format!("unexpected FixRecord class member {other}")),
            }
        }
    }
    Ok((whole, members))
}

fn validate_members(actual: &[(String, String)], expected: &[(&str, &str)]) -> Result<(), String> {
    if actual.len() != expected.len() {
        return Err("FixRecord constructor/field count changed".into());
    }
    for (kind, member) in expected {
        if actual
            .iter()
            .filter(|(actual_kind, actual_member)| {
                actual_kind.as_str() == *kind && actual_member.as_str() == *member
            })
            .count()
            != 1
        {
            return Err(format!(
                "unverified FixRecord source semantics: {kind} {member}"
            ));
        }
    }
    Ok(())
}

pub fn lower_fix_record_mock_preview(
    base_path: &str,
    base_source: &str,
    delegate_path: &str,
    delegate_source: &str,
    fix_path: &str,
    fix_source: &str,
) -> Result<FixRecordBridgePreview, String> {
    verify_base_record_source(base_path, base_source)?;
    if !delegate_source.contains("using UnityEngine;") {
        return Err("UnityEngine Object type binding required for delegate".into());
    }
    let (delegate_signature, delegate_members) =
        parse_source_type(delegate_path, delegate_source, "delegate_declaration")?;
    if !delegate_members.is_empty()
        || delegate_signature
            != "publicdelegatevoidFixMethodDelegate(Objectobj,boolisLastInSet,intselectedIndex);"
    {
        return Err("unsupported CLR FixMethodDelegate signature".into());
    }
    if !fix_source.contains("using UnityEngine;") {
        return Err("UnityEngine Object type binding required for FixRecord".into());
    }
    let (class_text, members) = parse_source_type(fix_path, fix_source, "class_declaration")?;
    if !class_text.starts_with("publicclassFixRecord:Record{") {
        return Err("FixRecord must be unmodified public class derived from Record".into());
    }
    validate_members(
        &members,
        &[
            ("field_declaration", "publicFixMethodDelegatefixMethod;"),
            ("field_declaration", "publicObjecttargetObject;"),
            ("field_declaration", "publicstring[]buttonNames;"),
            ("field_declaration", "publicboolcomplete;"),
            (
                "constructor_declaration",
                "publicFixRecord(stringcat,stringmsg,FixMethodDelegatefix,Objecttarget,string[]buttons):base(cat,msg){this.buttonNames=buttons;this.fixMethod=fix;this.targetObject=target;this.complete=false;}",
            ),
        ],
    )?;
    Ok(FixRecordBridgePreview {
        schema: FIX_RECORD_PREVIEW_SCHEMA,
        base_path: base_path.into(),
        delegate_path: delegate_path.into(),
        fix_path: fix_path.into(),
        class_name: "FixRecord".into(),
        dependency: "UnityEngine.Object + FixMethodDelegate".into(),
        mock_callback_signature: "fn(Option<MockUnityObject>, bool, i32)".into(),
        constructor_base_chain_verified: true,
        nullable_utf16_array_aliasing_modeled: true,
        local_mock_object_aliasing_modeled: true,
        local_callback_storage_modeled: true,
        real_unity_object_supported: false,
        clr_multicast_delegate_supported: false,
        clr_delegate_equality_supported: false,
        clr_polymorphic_object_identity_supported: false,
        clr_gc_supported: false,
        original_clr_executed: false,
        verified_against_original_clr: false,
        native_ready: false,
    })
}

impl FixRecordBridgePreview {
    pub fn emit_rust(&self) -> String {
        r#"// Rust-only MockUnityObject/FixMethod callback adapter. CLR/Unity UNVERIFIED.
use std::{cell::RefCell, rc::Rc};
use crate::record_chain::Record;

#[derive(Clone, Debug)]
pub struct MockUnityObject { identity: Rc<()> }
impl MockUnityObject {
    pub fn new_mock() -> Self { Self { identity: Rc::new(()) } }
    pub fn same_mock_object(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.identity, &other.identity)
    }
}

pub type FixMethodMock = Rc<dyn Fn(Option<MockUnityObject>, bool, i32)>;
pub type SharedButtonNames = Rc<RefCell<Vec<Option<Vec<u16>>>>>;

struct FixRecordState {
    base: Record,
    fix_method: Option<FixMethodMock>,
    target_object: Option<MockUnityObject>,
    button_names: Option<SharedButtonNames>,
    complete: bool,
}

#[derive(Clone)]
pub struct FixRecord { state: Rc<RefCell<FixRecordState>> }
impl FixRecord {
    pub fn new(
        category: Option<Vec<u16>>,
        message: Option<Vec<u16>>,
        fix_method: Option<FixMethodMock>,
        target_object: Option<MockUnityObject>,
        button_names: Option<SharedButtonNames>,
    ) -> Self {
        let base = Record::new(category, message);
        Self {
            state: Rc::new(RefCell::new(FixRecordState {
                base, fix_method, target_object, button_names, complete: false,
            })),
        }
    }

    pub fn as_record_fields(&self) -> Record { self.state.borrow().base.clone() }
    pub fn fix_method(&self) -> Option<FixMethodMock> {
        self.state.borrow().fix_method.clone()
    }
    pub fn set_fix_method(&self, method: Option<FixMethodMock>) {
        self.state.borrow_mut().fix_method = method;
    }
    pub fn target_object(&self) -> Option<MockUnityObject> {
        self.state.borrow().target_object.clone()
    }
    pub fn set_target_object(&self, object: Option<MockUnityObject>) {
        self.state.borrow_mut().target_object = object;
    }
    pub fn button_names(&self) -> Option<SharedButtonNames> {
        self.state.borrow().button_names.clone()
    }
    pub fn set_button_names(&self, names: Option<SharedButtonNames>) {
        self.state.borrow_mut().button_names = names;
    }
    pub fn complete(&self) -> bool { self.state.borrow().complete }
    pub fn set_complete(&self, value: bool) { self.state.borrow_mut().complete = value; }
    pub fn same_local_fix_record(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.state, &other.state)
    }
}
"#
        .to_string()
    }
}
