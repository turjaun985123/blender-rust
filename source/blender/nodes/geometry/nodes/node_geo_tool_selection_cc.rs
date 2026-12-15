//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_tool_selection.cc` (upstream 7d892b4e).
//! Selection (tool): user selection as boolean and float fields, per object mode/domain.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_tool_selection.cc";
pub const ORIGINAL_LINES: u32 = 198;
pub const STATUS: &str = "written-partial: per-mode selection attribute name resolution on real geometry omitted";

pub const UI_NAMES: &[&str] = &["Selection"];
pub const UI_DESCRIPTION: &str = "User selection of the edited geometry, for tool execution";
pub const IDNAMES: &[&str] = &["GeometryNodeToolSelection"];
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
    SocketDef { name: "Boolean", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The selection of each element as a true or false value" },
    SocketDef { name: "Float", identifier: "Float", socket_type: "Float", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The selection of each element as a floating point value" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectMode { Edit, Sculpt, WeightPaint, VertexPaint, TexturePaint, Object }
/// Attribute backing the selection depends on mode: edit uses the mesh
/// selection attributes, sculpt uses .sculpt_mask inverted semantics
/// upstream, paint modes use their paint masks. Stand-in mapping:
pub fn selection_attribute(mode: ObjectMode) -> Option<&'static str> {
    match mode {
        ObjectMode::Edit => Some(".select_vert"),
        ObjectMode::Sculpt => Some(".sculpt_mask"),
        ObjectMode::WeightPaint => Some(".weight_paint_mask"),
        ObjectMode::VertexPaint | ObjectMode::TexturePaint => Some(".paint_mask"),
        ObjectMode::Object => None,
    }
}
/// Boolean output is the selection field; Float output is the same field
/// as 0.0/1.0 (or the raw mask value in sculpt/paint modes).
pub fn execute(selection: &[bool]) -> (Vec<bool>, Vec<f32>) {
    (selection.to_vec(), selection.iter().map(|&b| if b { 1.0 } else { 0.0 }).collect())
}
pub fn execute_mask(mask: &[f32]) -> (Vec<bool>, Vec<f32>) {
    (mask.iter().map(|&v| v > 0.0).collect(), mask.to_vec())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bool_and_float() {
        assert_eq!(execute(&[true, false]), (vec![true, false], vec![1.0, 0.0]));
        assert_eq!(execute_mask(&[0.5, 0.0]).0, vec![true, false]);
        assert!(selection_attribute(ObjectMode::Object).is_none());
    }
}
