//! Blend-shape USD utilities interface: temp weights primvar, shape-key queries, blend-shape creation, skeleton ensuring and animation remapping.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_blend_shape_utils.hh";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written-partial: Key/Mesh/Object and pxr stage modeled as stand-in records";

use std::collections::HashSet;

pub const TEMP_BLEND_SHAPE_WEIGHTS_PRIMVAR: &str = "temp:weights";
pub const ANIM_TOKEN: &str = "Anim";
pub const JOINT1_TOKEN: &str = "joint1";
pub const SKEL_TOKEN: &str = "Skel";

#[derive(Debug, Clone, Default)]
pub struct KeyBlock {
    pub name: String,
    pub curval: f32,
    pub positions: Vec<[f32; 3]>,
}

#[derive(Debug, Clone, Default)]
pub struct ShapeKey {
    pub blocks: Vec<KeyBlock>,
    pub relative: bool,
}

#[derive(Debug, Clone, Default)]
pub struct MeshObject {
    pub id: usize,
    pub name: String,
    pub is_mesh: bool,
    pub verts_num: usize,
    pub positions: Vec<[f32; 3]>,
    pub shape_key: Option<ShapeKey>,
}

pub fn make_safe_name(name: &str, allow_unicode: bool) -> String {
    name.chars().map(|c| {
        if c.is_ascii_alphanumeric() || c == '_' || (allow_unicode && !c.is_ascii()) {
            c
        } else {
            '_'
        }
    }).collect()
}

pub fn add_unique_name(names: &mut HashSet<String>, name: &str) -> String {
    let mut unique_name = name.to_string();
    let mut suffix = 2;
    while names.contains(&unique_name) {
        unique_name = format!("{name}{suffix}");
        suffix += 1;
    }
    names.insert(unique_name.clone());
    unique_name
}
