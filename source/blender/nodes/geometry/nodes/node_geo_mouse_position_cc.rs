//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mouse_position.cc` (upstream 7d892b4e).
//! Mouse Position: tool cursor position and region size.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mouse_position.cc";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Mouse Position"];
pub const UI_DESCRIPTION: &str = "Retrieve the position of the mouse cursor";
pub const IDNAMES: &[&str] = &["GeometryNodeToolMousePosition", "GeometryNodeToolMousePosition"];
pub const ENUM_NAME_LEGACY: &[&str] = &["TOOL_MOUSE_POSITION"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_INPUT"];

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
    SocketDef { name: "Mouse X", identifier: "Mouse X", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "The region-space mouse X location, in pixels, increasing from 0 at the left" },
    SocketDef { name: "Mouse Y", identifier: "Mouse Y", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "The region-space mouse Y location, in pixels, increasing from 0 at the bottom" },
    SocketDef { name: "Region Width", identifier: "Region Width", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "The total X size of the region in pixels" },
    SocketDef { name: "Region Height", identifier: "Region Height", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "The total Y size of the region in pixels" },
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MouseState { pub mouse_x: i32, pub mouse_y: i32,
                        pub region_width: i32, pub region_height: i32 }
/// Outside a tool context (no mouse state) all outputs are zero upstream.
pub fn execute(state: Option<MouseState>) -> MouseState { state.unwrap_or_default() }
/// Normalized 0..1 cursor position, clamped; zero-size region gives 0.
pub fn normalized(s: MouseState) -> [f32; 2] {
    let f = |v: i32, n: i32| if n > 0 { (v as f32 / n as f32).clamp(0.0, 1.0) } else { 0.0 };
    [f(s.mouse_x, s.region_width), f(s.mouse_y, s.region_height)]
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn defaults_and_norm() { assert_eq!(execute(None), MouseState::default());
        let s=execute(Some(MouseState{mouse_x:50,mouse_y:25,region_width:100,region_height:100}));
        assert_eq!(normalized(s),[0.5,0.25]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 0);
        assert_eq!(OUTPUTS.len(), 4);
        assert!(!UI_NAMES.is_empty());
    }
}
