use serde::{Deserialize, Serialize};
use tree_sitter::{Node, Parser};

pub const UNITY_POSE_FOLLOW_SCHEMA: &str = "rustify/unity-pose-follow@1";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UnityPoseFollowIr {
    pub schema: String,
    pub source_path: String,
    pub source_fingerprint: String,
    pub class_name: String,
    pub behavior: String,
    pub lifecycle: String,
    pub source_transform_field: String,
    pub delay_toggle_field: String,
    pub previous_position_field: String,
    pub previous_rotation_field: String,
    pub generated_bevy_compiled: bool,
    pub verified_against_original_clr: bool,
    pub complete_unity_runtime_parity: bool,
}

fn safe_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    name.len() <= 128
        && chars
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

fn field(compact: &str, declaration: &str) -> Result<String, String> {
    let rest = compact
        .split_once(declaration)
        .ok_or_else(|| format!("missing supported field {declaration}"))?
        .1;
    let name = rest.split_once(';').ok_or("unterminated Unity field")?.0;
    if !safe_identifier(name) {
        return Err(format!("unsupported Unity field identifier: {name}"));
    }
    Ok(name.to_owned())
}

fn fingerprint(bytes: &[u8]) -> String {
    let mut hash = 0xcbf29ce484222325_u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn find_types<'tree>(node: Node<'tree>, types: &mut Vec<Node<'tree>>) {
    for i in 0..node.named_child_count() {
        if let Some(child) = node.named_child(i as u32) {
            if matches!(
                child.kind(),
                "class_declaration"
                    | "struct_declaration"
                    | "interface_declaration"
                    | "record_declaration"
                    | "enum_declaration"
                    | "delegate_declaration"
            ) {
                types.push(child);
            } else {
                find_types(child, types);
            }
        }
    }
}

pub fn lower_unity_pose_follow(path: &str, source: &str) -> Result<UnityPoseFollowIr, String> {
    if !path.ends_with(".cs") || source.len() > 1024 * 1024 {
        return Err("Unity behavior input must be a .cs file <= 1 MiB".into());
    }
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .map_err(|e| format!("C# parser unavailable: {e}"))?;
    let tree = parser
        .parse(source, None)
        .ok_or("C# parser produced no tree")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err("C# syntax errors prevent Unity behavior lowering".into());
    }
    let mut types = Vec::new();
    find_types(root, &mut types);
    if types.len() != 1 || types[0].kind() != "class_declaration" {
        return Err("Unity behavior requires exactly one complete class".into());
    }
    let class_node = types[0];
    let name_node = class_node
        .child_by_field_name("name")
        .ok_or("class name missing in C# AST")?;
    let name = name_node
        .utf8_text(source.as_bytes())
        .map_err(|_| "invalid UTF-8 class name")?;
    if !safe_identifier(name) {
        return Err("unsafe C# class name".into());
    }
    let raw_class = class_node
        .utf8_text(source.as_bytes())
        .map_err(|_| "invalid C# source span")?;
    let compact: String = raw_class.chars().filter(|c| !c.is_whitespace()).collect();
    let source_field = field(&compact, "publicTransform")?;
    let delay_field = field(&compact, "publicbool")?;
    let previous_position = field(&compact, "protectedVector3")?;
    let previous_rotation = field(&compact, "protectedQuaternion")?;
    let expected = format!(
        "publicclass{name}:MonoBehaviour{{\
         publicTransform{source_field};\
         publicbool{delay_field};\
         protectedVector3{previous_position};\
         protectedQuaternion{previous_rotation};\
         privatevoidUpdate(){{\
         if(!((Object)this.{source_field}!=(Object)null))return;\
         if(this.{delay_field}){{\
         this.transform.position=this.{previous_position};\
         this.transform.rotation=this.{previous_rotation};\
         this.{previous_position}=this.{source_field}.position;\
         this.{previous_rotation}=this.{source_field}.rotation;\
         }}else{{\
         this.transform.position=this.{source_field}.position;\
         this.transform.rotation=this.{source_field}.rotation;\
         }}\
         }}\
         }}"
    );
    if compact != expected {
        return Err(
            "Unity world-pose-follow body outside verified guard/branch/assignment grammar".into(),
        );
    }
    Ok(UnityPoseFollowIr {
        schema: UNITY_POSE_FOLLOW_SCHEMA.into(),
        source_path: path.into(),
        source_fingerprint: fingerprint(source.as_bytes()),
        class_name: name.into(),
        behavior: "copy_world_position_and_rotation".into(),
        lifecycle: "Update".into(),
        source_transform_field: source_field,
        delay_toggle_field: delay_field,
        previous_position_field: previous_position,
        previous_rotation_field: previous_rotation,
        generated_bevy_compiled: false,
        verified_against_original_clr: false,
        complete_unity_runtime_parity: false,
    })
}
