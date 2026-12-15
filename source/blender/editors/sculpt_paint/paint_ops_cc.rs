//! Paint operators: brush size scaling, stencil control, operator/macro
//! registration tables and paint keymaps.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/paint_ops.cc";
pub const ORIGINAL_LINES: u32 = 744;
pub const STATUS: &str = "written-partial: DNA Brush/MTex access, RNA property registration, WM keymap/operator registry";
pub const PIXEL_MARGIN: i32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, RunningModal }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StencilControlMode { #[default] Translate = 0, Scale = 1, Rotate = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StencilTextureMode { #[default] Primary = 0, Secondary = 1 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StencilConstraint { #[default] None = 0, X = 1, Y = 2 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub register: bool, pub undo: bool }
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "BRUSH_OT_scale_size", name: "Scale Sculpt/Paint Brush Size", description: "Change brush size by a scalar", register: false, undo: false },
    OperatorDef { idname: "BRUSH_OT_stencil_control", name: "Stencil Brush Control", description: "Control the stencil brush", register: false, undo: false },
    OperatorDef { idname: "BRUSH_OT_stencil_fit_image_aspect", name: "Image Aspect", description: "Fit stencil to image aspect", register: true, undo: true },
    OperatorDef { idname: "BRUSH_OT_stencil_reset_transform", name: "Reset Transform", description: "Reset the stencil transformation to the default", register: true, undo: true },
];
/// Full registration order from ED_operatortypes_paint (names only).
pub const REGISTERED_OPERATORS: &[&str] = &[
    "PALETTE_OT_new", "PALETTE_OT_color_add", "PALETTE_OT_color_delete",
    "PALETTE_OT_extract_from_image", "PALETTE_OT_sort", "PALETTE_OT_color_move",
    "PALETTE_OT_join", "PAINTCURVE_OT_new", "PAINTCURVE_OT_add_point",
    "PAINTCURVE_OT_delete_point", "PAINTCURVE_OT_select", "PAINTCURVE_OT_slide",
    "PAINTCURVE_OT_draw", "PAINTCURVE_OT_cursor", "BRUSH_OT_scale_size",
    "BRUSH_OT_stencil_control", "BRUSH_OT_stencil_fit_image_aspect",
    "BRUSH_OT_stencil_reset_transform", "BRUSH_OT_asset_activate",
    "BRUSH_OT_asset_save_as", "BRUSH_OT_asset_edit_metadata",
    "BRUSH_OT_asset_load_preview", "BRUSH_OT_asset_delete", "BRUSH_OT_asset_save",
    "BRUSH_OT_asset_revert", "PAINT_OT_texture_paint_toggle", "PAINT_OT_image_paint",
    "PAINT_OT_sample_color", "PAINT_OT_grab_clone", "PAINT_OT_project_image",
    "PAINT_OT_image_from_view", "PAINT_OT_brush_colors_flip",
    "PAINT_OT_add_texture_paint_slot", "PAINT_OT_add_simple_uvs",
    "PAINT_OT_weight_paint_toggle", "PAINT_OT_weight_paint", "PAINT_OT_weight_set",
    "PAINT_OT_weight_from_bones", "PAINT_OT_weight_gradient", "PAINT_OT_weight_sample",
    "PAINT_OT_weight_sample_group", "SCULPT_OT_uv_sculpt_grab",
    "SCULPT_OT_uv_sculpt_relax", "SCULPT_OT_uv_sculpt_pinch",
    "PAINT_OT_vert_select_all", "PAINT_OT_vert_select_ungrouped",
    "PAINT_OT_vert_select_hide", "PAINT_OT_vert_select_linked",
    "PAINT_OT_vert_select_linked_pick", "PAINT_OT_vert_select_more",
    "PAINT_OT_vert_select_less", "PAINT_OT_vert_select_loop",
    "PAINT_OT_vertex_paint_toggle", "PAINT_OT_vertex_paint",
    "PAINT_OT_vertex_color_set", "PAINT_OT_vertex_color_smooth",
    "PAINT_OT_vertex_color_brightness_contrast", "PAINT_OT_vertex_color_hsv",
    "PAINT_OT_vertex_color_invert", "PAINT_OT_vertex_color_levels",
    "PAINT_OT_vertex_color_from_weight", "PAINT_OT_face_select_linked",
    "PAINT_OT_face_select_linked_pick", "PAINT_OT_face_select_all",
    "PAINT_OT_face_select_more", "PAINT_OT_face_select_less",
    "PAINT_OT_face_select_hide", "PAINT_OT_face_select_loop",
    "PAINT_OT_face_vert_reveal", "PAINT_OT_hide_show_all",
    "PAINT_OT_hide_show_masked", "PAINT_OT_hide_show",
    "PAINT_OT_hide_show_lasso_gesture", "PAINT_OT_hide_show_line_gesture",
    "PAINT_OT_hide_show_polyline_gesture", "PAINT_OT_visibility_invert",
    "PAINT_OT_visibility_filter", "PAINT_OT_mask_flood_fill",
    "PAINT_OT_mask_lasso_gesture", "PAINT_OT_mask_box_gesture",
    "PAINT_OT_mask_line_gesture", "PAINT_OT_mask_polyline_gesture",
];
pub const KEYMAPS: &[&str] = &["Paint Curve", "Sculpt", "Vertex Paint", "Weight Paint",
    "Image Paint", "Sculpt Curves"];
pub const MODAL_KEYMAP_ASSIGNMENTS: &[&str] = &["SCULPT_OT_brush_stroke",
    "PAINT_OT_vertex_paint", "PAINT_OT_weight_paint", "PAINT_OT_image_paint"];
/// Macro: add-point (align=true, select=false) then slide.
pub const MACRO_ADD_POINT_SLIDE: (&str, &[&str]) =
    ("PAINTCURVE_OT_add_point_slide", &["PAINTCURVE_OT_add_point", "PAINTCURVE_OT_slide"]);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BrushSize { pub size: i32, pub unprojected_size: f32, pub use_unprojected: bool }
pub fn brush_scale_size_exec(brush: &mut BrushSize, scalar: f32) -> OpStatus {
    if scalar <= 0.0 { return OpStatus::Cancelled; }
    if brush.use_unprojected {
        brush.unprojected_size *= scalar;
    } else {
        let old = brush.size;
        let mut size = (scalar * old as f32) as i32;
        if size == old { size += if scalar > 1.0 { 1 } else if scalar < 1.0 { -1 } else { 0 }; }
        brush.size = size.max(1);
    }
    OpStatus::Finished
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StencilTransform { pub pos: [f32; 2], pub dim: [f32; 2], pub angle: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StencilControlData {
    pub mode: StencilControlMode, pub texmode: StencilTextureMode,
    pub constrain_mode: StencilConstraint, pub transform: StencilTransform,
    pub initial: StencilTransform, pub start_mouse: [i32; 2],
    pub area_size: [i32; 2], pub dim_target: [f32; 2],
}
pub fn stencil_set_target(data: &mut StencilControlData, transform: StencilTransform) {
    data.transform = transform; data.initial = transform;
    data.dim_target = transform.dim;
}
pub fn stencil_control_poll(supports_texture: bool, primary_stencil: bool, mask_stencil: bool) -> bool {
    supports_texture && (primary_stencil || mask_stencil)
}
pub fn stencil_control_invoke(data: &mut StencilControlData, mode: StencilControlMode,
                              texmode: StencilTextureMode, mouse: [i32; 2],
                              transform: StencilTransform) -> OpStatus {
    data.mode = mode; data.texmode = texmode; data.start_mouse = mouse;
    data.constrain_mode = StencilConstraint::None;
    stencil_set_target(data, transform);
    OpStatus::RunningModal
}
pub fn stencil_restore(data: &mut StencilControlData) { data.transform = data.initial; }
pub fn stencil_control_cancel(data: &mut StencilControlData) { stencil_restore(data); }
fn clampf(v: f32, lo: f32, hi: f32) -> f32 { v.max(lo).min(hi) }
pub fn stencil_control_calculate(data: &mut StencilControlData, mval: [i32; 2]) {
    let delta = [(mval[0] - data.start_mouse[0]) as f32, (mval[1] - data.start_mouse[1]) as f32];
    match data.mode {
        StencilControlMode::Translate => {
            let mut pos = [data.initial.pos[0] + delta[0], data.initial.pos[1] + delta[1]];
            if data.constrain_mode == StencilConstraint::X { pos[1] = data.initial.pos[1]; }
            if data.constrain_mode == StencilConstraint::Y { pos[0] = data.initial.pos[0]; }
            pos[0] = clampf(pos[0], -data.dim_target[0] + PIXEL_MARGIN as f32,
                            data.area_size[0] as f32 + data.dim_target[0] - PIXEL_MARGIN as f32);
            pos[1] = clampf(pos[1], -data.dim_target[1] + PIXEL_MARGIN as f32,
                            data.area_size[1] as f32 + data.dim_target[1] - PIXEL_MARGIN as f32);
            data.transform.pos = pos;
        }
        StencilControlMode::Scale => {
            let factor = 1.0 + delta[0] / 200.0;
            data.transform.dim = [ (data.initial.dim[0] * factor).max(1.0),
                                   (data.initial.dim[1] * factor).max(1.0) ];
        }
        StencilControlMode::Rotate => {
            data.transform.angle = data.initial.angle + delta[0] / 200.0;
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StencilEvent { MouseMove, Confirm, Cancel, ToggleConstraintX, ToggleConstraintY }
pub fn stencil_control_modal(data: &mut StencilControlData, event: StencilEvent, mval: [i32; 2]) -> OpStatus {
    match event {
        StencilEvent::MouseMove => { stencil_control_calculate(data, mval); OpStatus::RunningModal }
        StencilEvent::Confirm => OpStatus::Finished,
        StencilEvent::Cancel => { stencil_control_cancel(data); OpStatus::Cancelled }
        StencilEvent::ToggleConstraintX => {
            data.constrain_mode = if data.constrain_mode == StencilConstraint::X {
                StencilConstraint::None } else { StencilConstraint::X };
            stencil_control_calculate(data, mval); OpStatus::RunningModal
        }
        StencilEvent::ToggleConstraintY => {
            data.constrain_mode = if data.constrain_mode == StencilConstraint::Y {
                StencilConstraint::None } else { StencilConstraint::Y };
            stencil_control_calculate(data, mval); OpStatus::RunningModal
        }
    }
}
pub fn stencil_fit_image_aspect_exec(t: &mut StencilTransform, image_w: f32, image_h: f32,
                                     use_scale: bool, _use_repeat: bool) -> OpStatus {
    if image_w <= 0.0 || image_h <= 0.0 { return OpStatus::Cancelled; }
    let aspect = image_w / image_h;
    if use_scale { t.dim[0] = t.dim[1] * aspect; } else { t.dim = [image_w, image_h]; }
    OpStatus::Finished
}
pub fn stencil_reset_transform_exec(t: &mut StencilTransform, area: [f32; 2]) -> OpStatus {
    *t = StencilTransform { pos: [area[0] / 2.0, area[1] / 2.0], dim: area, angle: 0.0 };
    OpStatus::Finished
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn scale_size_steps() {
        let mut b = BrushSize { size: 10, unprojected_size: 0.0, use_unprojected: false };
        brush_scale_size_exec(&mut b, 1.01); assert_eq!(b.size, 11);
        brush_scale_size_exec(&mut b, 0.5); assert_eq!(b.size, 5);
        assert_eq!(brush_scale_size_exec(&mut b, 0.0), OpStatus::Cancelled);
    }
    #[test] fn stencil_translate_clamp_and_cancel() {
        let mut d = StencilControlData { area_size: [100, 100], ..Default::default() };
        let t = StencilTransform { pos: [50.0, 50.0], dim: [20.0, 20.0], angle: 0.0 };
        stencil_control_invoke(&mut d, StencilControlMode::Translate,
            StencilTextureMode::Primary, [0, 0], t);
        stencil_control_modal(&mut d, StencilEvent::MouseMove, [1000, 0]);
        assert_eq!(d.transform.pos[0], 115.0);
        assert_eq!(stencil_control_modal(&mut d, StencilEvent::Cancel, [0, 0]), OpStatus::Cancelled);
        assert_eq!(d.transform.pos, [50.0, 50.0]);
    }
    #[test] fn tables() {
        assert_eq!(OPERATORS.len(), 4); assert!(REGISTERED_OPERATORS.len() >= 70);
        assert!(stencil_control_poll(true, false, true));
        assert!(!stencil_control_poll(false, true, true));
    }
}
