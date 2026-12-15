//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_tool_active_element.cc` (upstream 7d892b4e).
//! Active Element (tool): active point/edge/face/layer index and existence, mode-gated.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_tool_active_element.cc";
pub const ORIGINAL_LINES: u32 = 125;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Active Element"];
pub const UI_DESCRIPTION: &str = "Active element indices of the edited geometry, for tool execution";
pub const IDNAMES: &[&str] = &["GeometryNodeToolActiveElement"];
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
    PropertyDef { name: "domain", kind: "enum", default_value: "POINT", items: "POINT,EDGE,FACE,LAYER" },
];

pub const INPUTS: &[SocketDef] = &[
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Index", identifier: "Index", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Index of the active element in the specified domain" },
    SocketDef { name: "Exists", identifier: "Exists", socket_type: "Bool", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "True if an active element exists in the mesh, false otherwise" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain { Point, Edge, Face, Layer }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectMode { Object, Edit, Sculpt, Paint }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OperatorData {
    pub mode: Option<ObjectMode>,
    pub active_point_index: i32,
    pub active_edge_index: i32,
    pub active_face_index: i32,
    pub active_layer_index: i32,
}
/// Edge domain requires edit mode; point/face require edit or sculpt;
/// otherwise default outputs (Index 0, Exists false). Index is clamped
/// to >= 0, Exists is index >= 0 before clamping.
pub fn execute(domain: Domain, data: OperatorData) -> (i32, bool) {
    let mode = data.mode.unwrap_or(ObjectMode::Object);
    let raw = match domain {
        Domain::Edge => { if mode != ObjectMode::Edit { return (0, false); }
                          data.active_edge_index }
        Domain::Point => { if !matches!(mode, ObjectMode::Edit | ObjectMode::Sculpt) {
                               return (0, false); }
                           data.active_point_index }
        Domain::Face => { if !matches!(mode, ObjectMode::Edit | ObjectMode::Sculpt) {
                              return (0, false); }
                          data.active_face_index }
        Domain::Layer => data.active_layer_index,
    };
    (raw.max(0), raw >= 0)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn gating() {
        let mut d = OperatorData { active_edge_index: 4, active_point_index: -1,
                                   ..Default::default() };
        assert_eq!(execute(Domain::Edge, d), (0, false));
        d.mode = Some(ObjectMode::Edit);
        assert_eq!(execute(Domain::Edge, d), (4, true));
        assert_eq!(execute(Domain::Point, d), (0, false));
    }
}
