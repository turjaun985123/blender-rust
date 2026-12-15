//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_tool_set_face_set.cc` (upstream 7d892b4e).
//! Set Face Set (tool): write sculpt face set values on selected faces.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_tool_set_face_set.cc";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Face Set"];
pub const UI_DESCRIPTION: &str = "Set sculpt face set values for faces";
pub const IDNAMES: &[&str] = &["GeometryNodeToolSetFaceSet"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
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
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Face Set", identifier: "Face Set", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "align_with_previous", description: "Mesh to override the face set attribute on" },
];

pub const FACE_SET_ATTRIBUTE: &str = ".sculpt_face_set";
/// Selected faces take the field value; a constant-zero field with no
/// existing attribute is a no-op upstream (is_constant_zero shortcut),
/// and an all-zero result removes the attribute.
pub fn execute(existing: Option<Vec<i32>>, selection: &[bool],
               face_set: &[i32], face_count: usize) -> Option<Vec<i32>> {
    if existing.is_none() && face_set.iter().all(|&v| v == 0) { return None; }
    let mut values = existing.unwrap_or_else(|| vec![0; face_count]);
    values.resize(face_count, 0);
    for (i, slot) in values.iter_mut().enumerate() {
        if selection.get(i).copied().unwrap_or(true) {
            if let Some(&v) = face_set.get(i) { *slot = v; }
        }
    }
    if values.iter().all(|&v| v == 0) { None } else { Some(values) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn write_and_remove() {
        assert_eq!(execute(None, &[true, false], &[3, 4], 2), Some(vec![3, 0]));
        assert_eq!(execute(None, &[true], &[0], 1), None);
        assert_eq!(execute(Some(vec![3]), &[true], &[0], 1), None);
    }
}
