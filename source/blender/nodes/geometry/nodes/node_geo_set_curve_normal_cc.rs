//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_curve_normal.cc` (upstream 7d892b4e).
//! Set Curve Normal: per-curve normal mode (Minimum Twist/Z Up/Free) plus free normal field.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_curve_normal.cc";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Curve Normal"];
pub const UI_DESCRIPTION: &str = "Set the evaluation mode for curve normals";
pub const IDNAMES: &[&str] = &["GeometryNodeSetCurveNormal"];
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
    SocketDef { name: "Curve", identifier: "Curve", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Curves to change the normals on" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Mode", identifier: "Mode", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label,items=rna_enum_curve_normal_mode_items", description: "Mode for curve normal evaluation" },
    SocketDef { name: "Normal", identifier: "Normal", socket_type: "Vector", structure_type: "Field", default_value: "{0.0f, 0.0f, 1.0f}", min: "", max: "", flags: "evaluated_geometry_field,subtype=PROP_XYZ,usage_by_menu=NORMAL_MODE_FREE", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Curve", identifier: "Curve", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormalMode { MinimumTwist, ZUp, Free }
impl NormalMode {
    pub fn from_menu(v: i32) -> Self { match v { 1 => Self::ZUp, 2 => Self::Free, _ => Self::MinimumTwist } }
    /// Only Free uses the Normal input socket (usage_by_single_menu).
    pub fn uses_normal_input(self) -> bool { self == Self::Free }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurveStandIn {
    pub mode: NormalMode,
    pub custom_normal: [f32; 3],
    pub is_grease_pencil: bool,
}
impl Default for NormalMode { fn default() -> Self { Self::MinimumTwist } }

/// Selected curves get the mode; in Free mode the (normalized, Z-fallback)
/// custom normal is stored per selected curve point upstream, here per curve.
pub fn execute(mut curves: Vec<CurveStandIn>, selection: &[bool], mode: NormalMode,
               normal: &[[f32; 3]]) -> Vec<CurveStandIn> {
    for (i, c) in curves.iter_mut().enumerate() {
        if !selection.get(i).copied().unwrap_or(true) { continue; }
        c.mode = mode;
        if mode.uses_normal_input() {
            let n = normal.get(i).copied().unwrap_or([0.0, 0.0, 1.0]);
            let len = (n[0]*n[0] + n[1]*n[1] + n[2]*n[2]).sqrt();
            c.custom_normal = if len > 1e-8 { [n[0]/len, n[1]/len, n[2]/len] } else { [0.0, 0.0, 1.0] };
        }
    }
    curves
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn free_normal_normalized() {
        let out = execute(vec![CurveStandIn::default()], &[true], NormalMode::Free, &[[0.0, 0.0, 5.0]]);
        assert_eq!(out[0].custom_normal, [0.0, 0.0, 1.0]);
    }
    #[test] fn unselected_untouched() {
        let out = execute(vec![CurveStandIn::default()], &[false], NormalMode::ZUp, &[]);
        assert_eq!(out[0].mode, NormalMode::MinimumTwist);
    }
}
