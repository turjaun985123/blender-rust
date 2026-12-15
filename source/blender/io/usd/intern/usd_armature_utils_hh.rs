//! Armature USD utilities interface: bone-length primvar token, fcurve helpers, bone visiting/naming, joint paths, deform map.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_armature_utils.hh";
pub const ORIGINAL_LINES: u32 = 146;
pub const STATUS: &str = "written-partial: Bone/Object/depsgraph modeled as stand-in records";

use std::collections::HashMap;

pub const BLENDER_BONE_LENGTHS: &str = "blender:bone_lengths";
pub const BONE_NO_DEFORM: u32 = 1 << 0;

#[derive(Debug, Clone, Default)]
pub struct Bone {
    pub name: String,
    pub flag: u32,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub length: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Armature {
    pub bones: Vec<Bone>,
    pub roots: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectType { Armature, Mesh, Other }

#[derive(Debug, Clone, Default)]
pub struct Modifier {
    pub is_armature: bool,
    pub enabled_viewport: bool,
    pub enabled_render: bool,
    pub armature_object: Option<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct SceneObject {
    pub id: usize,
    pub object_type: ObjectType,
    pub armature: Option<Armature>,
    pub pose_bone_names: Vec<String>,
    pub modifiers: Vec<Modifier>,
}
impl Default for ObjectType { fn default() -> Self { Self::Other } }

pub fn make_safe_name(name: &str, allow_unicode: bool) -> String {
    name.chars().map(|c| {
        if c.is_ascii_alphanumeric() || c == '_' || (allow_unicode && !c.is_ascii()) {
            c
        } else {
            '_'
        }
    }).collect()
}
