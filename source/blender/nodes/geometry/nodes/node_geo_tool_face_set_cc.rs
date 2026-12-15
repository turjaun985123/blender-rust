//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_tool_face_set.cc` (upstream 7d892b4e).
//! Face Set (tool): per-face sculpt face set field plus existence field.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_tool_face_set.cc";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Face Set"];
pub const UI_DESCRIPTION: &str = "Each face's sculpt face set value";
pub const IDNAMES: &[&str] = &["GeometryNodeToolFaceSet"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_INPUT"];
pub const DEFAULT_WIDTH: u32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[

];

pub const INPUTS: &[SocketDef] = &[
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Face Set", identifier: "Face Set", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Exists", identifier: "Exists", socket_type: "Bool", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "" },
];

pub const FACE_SET_ATTRIBUTE: &str = ".sculpt_face_set";
/// Outputs are fields: Face Set reads the .sculpt_face_set attribute
/// (default 0 where absent), Exists reports attribute presence per face.
pub fn execute(face_sets: Option<&[i32]>, face_count: usize) -> (Vec<i32>, Vec<bool>) {
    match face_sets {
        Some(values) => ((0..face_count).map(|i| values.get(i).copied().unwrap_or(0)).collect(),
                         vec![true; face_count]),
        None => (vec![0; face_count], vec![false; face_count]),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn present_and_absent() {
        assert_eq!(execute(Some(&[1, 2]), 2), (vec![1, 2], vec![true, true]));
        assert_eq!(execute(None, 2), (vec![0, 0], vec![false, false]));
    }
}
