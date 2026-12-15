//! Internal paint declarations: stroke/sample state, mode capability
//! predicates, operator declaration tables and poll stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/paint_intern.hh";
pub const ORIGINAL_LINES: u32 = 670;
pub const STATUS: &str = "written-partial: DNA/RNA types, PaintModeData subclass implementations, image/projection paint internals";
pub const PAINT_STROKE_MODAL_CANCEL: i32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i8)]
pub enum BrushStrokeMode { #[default] Normal = 0, Invert = 1 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i8)]
pub enum BrushSwitchMode { #[default] None = 0, Smooth = 1, Erase = 2, Mask = 3 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaintMode { #[default] Invalid, Sculpt, Vertex, Weight, Texture, CurvesSculpt, GreasePencil }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PaintSample { pub mouse: [f32; 2], pub pressure: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StrokeStep {
    pub size: f32, pub location: [f32; 3], pub mouse: [f32; 2],
    pub mouse_event: [f32; 2], pub pressure: f32, pub tilt: [f32; 2],
}
/// Cached stroke state (callback vtable replaced by mode-data kind tag).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaintStrokeState {
    pub object: Option<u64>, pub paint: Option<u64>, pub brush: Option<u64>,
    pub paint_mode: PaintMode, pub last_mouse_position: [f32; 2],
    pub constrain_line: bool, pub constrained_pos: [f32; 2],
    pub samples: Vec<PaintSample>, pub tot_samples: usize,
    pub stroke_distance: f32, pub stroke_started: bool, pub stroke_init: bool,
    pub input_init: bool, pub initial_mouse: [f32; 2], pub last_pressure: f32,
    pub stroke_mode: BrushStrokeMode, pub brush_switch_mode: BrushSwitchMode,
    pub zoom_2d: f32, pub pen_flip: bool, pub tilt: [f32; 2], pub original: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BrushCaps {
    pub space_stroke: bool, pub dynamic_size: bool, pub dynamic_tex_coords: bool,
    pub smooth_stroke: bool, pub texture: bool, pub anchored: bool, pub rake: bool,
}
pub fn paint_space_stroke_enabled(caps: &BrushCaps, _mode: PaintMode) -> bool { caps.space_stroke }
pub fn paint_supports_dynamic_size(caps: &BrushCaps, _mode: PaintMode) -> bool { caps.dynamic_size }
pub fn paint_supports_dynamic_tex_coords(caps: &BrushCaps, _mode: PaintMode) -> bool { caps.dynamic_tex_coords }
pub fn paint_supports_smooth_stroke(caps: &BrushCaps, _mode: PaintMode) -> bool { caps.smooth_stroke }
pub fn paint_supports_texture(mode: PaintMode) -> bool {
    matches!(mode, PaintMode::Sculpt | PaintMode::Texture | PaintMode::Vertex | PaintMode::Weight)
}
pub fn paint_stroke_jitter_pos(mouse: [f32; 2], jitter: f32, rand: [f32; 2]) -> [f32; 2] {
    [mouse[0] + (rand[0] - 0.5) * 2.0 * jitter, mouse[1] + (rand[1] - 0.5) * 2.0 * jitter]
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PollContext {
    pub has_object: bool, pub mode: PaintMode, pub has_brush_tool: bool,
    pub in_region_view3d: bool, pub has_image: bool,
}
pub fn paint_brush_tool_poll(c: &PollContext) -> bool { c.has_object && c.has_brush_tool && c.mode != PaintMode::Invalid }
pub fn paint_brush_cursor_poll(c: &PollContext) -> bool { paint_brush_tool_poll(c) }
pub fn weight_paint_poll(c: &PollContext) -> bool { c.has_object && c.mode == PaintMode::Weight && c.has_brush_tool }
pub fn weight_paint_poll_ignore_tool(c: &PollContext) -> bool { c.has_object && c.mode == PaintMode::Weight }
pub fn weight_paint_mode_poll(c: &PollContext) -> bool { weight_paint_poll_ignore_tool(c) }
pub fn weight_paint_mode_region_view3d_poll(c: &PollContext) -> bool { weight_paint_mode_poll(c) && c.in_region_view3d }
pub fn vertex_paint_poll(c: &PollContext) -> bool { c.has_object && c.mode == PaintMode::Vertex && c.has_brush_tool }
pub fn vertex_paint_poll_ignore_tool(c: &PollContext) -> bool { c.has_object && c.mode == PaintMode::Vertex }
pub fn vertex_paint_mode_poll(c: &PollContext) -> bool { vertex_paint_poll_ignore_tool(c) }
pub fn image_texture_paint_poll(c: &PollContext) -> bool { c.mode == PaintMode::Texture && c.has_image && c.has_brush_tool }
pub fn image_paint_poll_ignore_tool(c: &PollContext) -> bool { c.mode == PaintMode::Texture && c.has_image }

/// Operator declaration names grouped as in the header.
pub const BRUSH_ASSET_OPERATORS: &[&str] = &[
    "BRUSH_OT_asset_activate", "BRUSH_OT_asset_save_as", "BRUSH_OT_asset_edit_metadata",
    "BRUSH_OT_asset_load_preview", "BRUSH_OT_asset_delete", "BRUSH_OT_asset_save",
    "BRUSH_OT_asset_revert",
];
pub const PAINT_OPERATORS: &[&str] = &[
    "PAINT_OT_weight_paint_toggle", "PAINT_OT_weight_paint", "PAINT_OT_weight_set",
    "PAINT_OT_weight_gradient", "PAINT_OT_vertex_paint_toggle", "PAINT_OT_vertex_paint",
    "PAINT_OT_vertex_color_set", "PAINT_OT_vertex_color_from_weight",
    "PAINT_OT_vertex_color_smooth", "PAINT_OT_vertex_color_brightness_contrast",
    "PAINT_OT_vertex_color_hsv", "PAINT_OT_vertex_color_invert",
    "PAINT_OT_vertex_color_levels", "PAINT_OT_weight_from_bones",
    "PAINT_OT_weight_sample", "PAINT_OT_weight_sample_group", "PAINT_OT_grab_clone",
    "PAINT_OT_sample_color", "PAINT_OT_brush_colors_flip",
    "PAINT_OT_texture_paint_toggle", "PAINT_OT_project_image",
];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WPaintFlag { #[default] None = 0, MirrorX = 1, MirrorY = 2, MirrorZ = 4, AutoNormalize = 8 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WPaintVGroupIndex { pub active: i32, pub mirror: i32 }
pub fn ed_wpaint_mirror_vgroup_ensure(groups: &[&str], active: i32) -> i32 {
    // Mirrored names swap .L/.R (and _L/_R) suffixes; -1 when absent.
    let name = match groups.get(active as usize) { Some(n) => *n, None => return -1 };
    let mirrored = if let Some(s) = name.strip_suffix(".L") { format!("{s}.R") }
        else if let Some(s) = name.strip_suffix(".R") { format!("{s}.L") }
        else if let Some(s) = name.strip_suffix("_L") { format!("{s}_R") }
        else if let Some(s) = name.strip_suffix("_R") { format!("{s}_L") }
        else { return -1 };
    groups.iter().position(|g| *g == mirrored).map_or(-1, |i| i as i32)
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImagePaintPartialRedraw { pub x: i32, pub y: i32, pub w: i32, pub h: i32, pub enabled: bool }
pub fn set_imapaintpartial(r: &mut ImagePaintPartialRedraw, x: i32, y: i32, w: i32, h: i32) {
    *r = ImagePaintPartialRedraw { x, y, w: w.max(0), h: h.max(0), enabled: true };
}
pub fn paint_use_opacity_masking(brush_alpha: f32, masking_enabled: bool) -> bool {
    masking_enabled && brush_alpha < 1.0
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_values() {
        assert_eq!(BrushStrokeMode::Invert as i8, 1);
        assert_eq!(BrushSwitchMode::Mask as i8, 3);
        assert_eq!(PAINT_STROKE_MODAL_CANCEL, 1);
    }
    #[test] fn polls_and_mirror() {
        let c = PollContext { has_object: true, mode: PaintMode::Weight, has_brush_tool: true,
            in_region_view3d: true, has_image: false };
        assert!(weight_paint_mode_region_view3d_poll(&c));
        assert!(!vertex_paint_poll(&c));
        assert_eq!(ed_wpaint_mirror_vgroup_ensure(&["Arm.L", "Arm.R"], 0), 1);
        assert_eq!(ed_wpaint_mirror_vgroup_ensure(&["Spine"], 0), -1);
    }
    #[test] fn tables() { assert_eq!(BRUSH_ASSET_OPERATORS.len(), 7); assert_eq!(PAINT_OPERATORS.len(), 21); }
}
