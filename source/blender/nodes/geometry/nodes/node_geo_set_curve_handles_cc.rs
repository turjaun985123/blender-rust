//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_curve_handles.cc` (upstream 7d892b4e).
//! Set Handle Positions: move left/right Bezier handles by position+offset on selected points.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_curve_handles.cc";
pub const ORIGINAL_LINES: u32 = 243;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Handle Positions"];
pub const UI_DESCRIPTION: &str = "Set the positions for the handles of Bézier curves";
pub const IDNAMES: &[&str] = &["GeometryNodeSetCurveHandlePositions", "GeometryNodeSetCurveHandlePositions"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 160;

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
    PropertyDef { name: "mode", kind: "enum", default_value: "LEFT", items: "LEFT,RIGHT" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Curve", identifier: "Curve", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Curves to change the handles on" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Position", identifier: "Position", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
    SocketDef { name: "Offset", identifier: "Offset", socket_type: "Vector", structure_type: "Field", default_value: "float3(0.0f, 0.0f, 0.0f", min: "", max: "", flags: "evaluated_geometry_field,subtype=PROP_TRANSLATION", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Curve", identifier: "Curve", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleMode { Left = 1, Right = 2 }
impl HandleMode {
    pub fn from_storage(v: i32) -> Self { if v == 2 { Self::Right } else { Self::Left } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BezierPoint {
    pub position: [f32; 3],
    pub handle_left: [f32; 3],
    pub handle_right: [f32; 3],
    /// 0 Free, 1 Auto, 2 Vector, 3 Align (GEO_NODE_CURVE_HANDLE_*).
    pub handle_type_left: u8,
    pub handle_type_right: u8,
    pub is_bezier: bool,
}
/// Moving a handle promotes Auto/Vector handles to Align (upstream
/// update_handle_types_for_movement): aligned handles stay opposite.
pub fn update_handle_type_for_movement(t: u8) -> u8 { if t == 1 || t == 2 { 3 } else { t } }

pub struct ExecResult { pub points: Vec<BezierPoint>, pub warning: Option<&'static str> }

/// Position field defaults to the current handle position of the chosen
/// side; final handle = position + offset, only where selected.
pub fn execute(mode: HandleMode, mut points: Vec<BezierPoint>, selection: &[bool],
               position: Option<&[[f32; 3]]>, offset: &[[f32; 3]]) -> ExecResult {
    if !points.iter().any(|p| p.is_bezier) {
        return ExecResult { points, warning: Some("Input curves do not have Bézier type") };
    }
    for (i, p) in points.iter_mut().enumerate() {
        if !p.is_bezier || !selection.get(i).copied().unwrap_or(true) { continue; }
        let cur = match mode { HandleMode::Left => p.handle_left, HandleMode::Right => p.handle_right };
        let base = position.and_then(|v| v.get(i).copied()).unwrap_or(cur);
        let off = offset.get(i).copied().unwrap_or([0.0; 3]);
        let new = [base[0] + off[0], base[1] + off[1], base[2] + off[2]];
        match mode {
            HandleMode::Left => { p.handle_left = new; p.handle_type_left = update_handle_type_for_movement(p.handle_type_left); }
            HandleMode::Right => { p.handle_right = new; p.handle_type_right = update_handle_type_for_movement(p.handle_type_right); }
        }
    }
    ExecResult { points, warning: None }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn pt() -> BezierPoint { BezierPoint { position: [0.0; 3], handle_left: [-1.0, 0.0, 0.0],
        handle_right: [1.0, 0.0, 0.0], handle_type_left: 1, handle_type_right: 0, is_bezier: true } }
    #[test] fn left_moves_and_promotes() {
        let r = execute(HandleMode::Left, vec![pt()], &[true], None, &[[0.0, 2.0, 0.0]]);
        assert_eq!(r.points[0].handle_left, [-1.0, 2.0, 0.0]);
        assert_eq!(r.points[0].handle_type_left, 3);
        assert!(r.warning.is_none());
    }
    #[test] fn non_bezier_warns() {
        let mut p = pt(); p.is_bezier = false;
        assert!(execute(HandleMode::Right, vec![p], &[true], None, &[]).warning.is_some());
    }
    #[test] fn tables() { assert_eq!(INPUTS.len(), 4); assert_eq!(OUTPUTS[0].name, "Curve"); }
}
