//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_grease_pencil_color.cc` (upstream 7d892b4e).
//! Set Grease Pencil Color: stroke/fill/both color + opacity fields.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_grease_pencil_color.cc";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Grease Pencil Color"];
pub const UI_DESCRIPTION: &str = "Set color and opacity attributes on Grease Pencil geometry";
pub const IDNAMES: &[&str] = &["GeometryNodeSetGreasePencilColor"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 180;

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
    SocketDef { name: "Grease Pencil", identifier: "Grease Pencil", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Grease Pencil to change the color of" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Mode", identifier: "Mode", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label,items=rna_enum_node_grease_pencil_stroke_type_items", description: "" },
    SocketDef { name: "Color", identifier: "Color", socket_type: "Color", structure_type: "Field", default_value: "ColorGeometry4f(1.0f, 1.0f, 1.0f, 1.0f", min: "", max: "", flags: "optional_label,evaluated_geometry_field", description: "" },
    SocketDef { name: "Opacity", identifier: "Opacity", socket_type: "Float", structure_type: "Field", default_value: "1.0f", min: "0.0f", max: "1.0f", flags: "evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Grease Pencil", identifier: "Grease Pencil", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Stroke = 0, Fill = 1, Both = 2 }
impl Mode {
    pub fn from_menu(v: i32) -> Self { match v { 1 => Self::Fill, 2 => Self::Both, _ => Self::Stroke } }
    pub fn writes_stroke(self) -> bool { matches!(self, Self::Stroke | Self::Both) }
    pub fn writes_fill(self) -> bool { matches!(self, Self::Fill | Self::Both) }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpPoint { pub stroke_color: [f32; 4], pub fill_color: [f32; 4] }

/// Color alpha is replaced by the Opacity field (clamped 0..1) before
/// writing to the attribute(s) chosen by Mode, where selected.
pub fn execute(mut points: Vec<GpPoint>, selection: &[bool], mode: Mode,
               color: &[[f32; 4]], opacity: &[f32]) -> Vec<GpPoint> {
    for (i, p) in points.iter_mut().enumerate() {
        if !selection.get(i).copied().unwrap_or(true) { continue; }
        let mut c = color.get(i).copied().unwrap_or([1.0; 4]);
        c[3] = opacity.get(i).copied().unwrap_or(1.0).clamp(0.0, 1.0);
        if mode.writes_stroke() { p.stroke_color = c; }
        if mode.writes_fill() { p.fill_color = c; }
    }
    points
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn both_with_opacity() {
        let p = GpPoint { stroke_color: [0.0; 4], fill_color: [0.0; 4] };
        let out = execute(vec![p], &[true], Mode::Both, &[[1.0, 0.0, 0.0, 0.5]], &[2.0]);
        assert_eq!(out[0].stroke_color, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(out[0].fill_color, out[0].stroke_color);
    }
    #[test] fn stroke_only() {
        let p = GpPoint { stroke_color: [0.0; 4], fill_color: [0.25; 4] };
        let out = execute(vec![p], &[true], Mode::Stroke, &[[1.0; 4]], &[1.0]);
        assert_eq!(out[0].fill_color, [0.25; 4]);
    }
}
