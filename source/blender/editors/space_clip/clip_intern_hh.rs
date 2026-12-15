//! Internal declarations shared by clip-editor translation units.
//! Original: `source/blender/editors/space_clip/clip_intern.hh` (288 lines).
//! STATUS: written-partial — omitted: C++ forward declarations / callback
//! signatures as FFI; modelled as operator/panel tables, channel geometry
//! constants (verified formulas) and visibility logic over stand-ins.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/clip_intern.hh";
pub const ORIGINAL_LINES: u32 = 288;
pub const STATUS: &str = "written-partial";

// Channel geometry: formulas verified in clip_intern.hh, parameterised by
// widget unit (U.widget_unit) / UI_UNIT_Y instead of globals.
pub const CHANNEL_PAD: i32 = 4;
pub const EXTRA_SCROLL_PAD: f32 = 100.0;
pub fn channel_height(widget_unit: f32) -> f32 { 0.8 * widget_unit }
pub fn channel_height_half(widget_unit: f32) -> f32 { 0.4 * widget_unit }
pub fn channel_skip(widget_unit: f32) -> f32 { 0.1 * widget_unit }
pub fn channel_step(widget_unit: f32) -> f32 { channel_height(widget_unit) + channel_skip(widget_unit) }
pub fn channel_first(widget_unit: f32, time_scrub_margin_y: f32) -> f32 {
    -time_scrub_margin_y - channel_height_half(widget_unit) - channel_skip(widget_unit)
}
pub fn strip_height_half(ui_unit_y: f32) -> f32 { 0.25 * ui_unit_y }
/// Y centre of channel `index` (0 = first/top track channel).
pub fn channel_y(index: usize, widget_unit: f32, time_scrub_margin_y: f32) -> f32 {
    channel_first(widget_unit, time_scrub_margin_y) - index as f32 * channel_step(widget_unit)
}
pub fn channel_index_at_y(y: f32, widget_unit: f32, time_scrub_margin_y: f32) -> Option<usize> {
    let rel = channel_first(widget_unit, time_scrub_margin_y) - y;
    if rel < -channel_height_half(widget_unit) { return None; }
    let idx = (rel / channel_step(widget_unit)).round();
    if idx < 0.0 { None } else { Some(idx as usize) }
}

// DNA verified: DNA_space_enums.h SC flags; DNA_tracking_types.h marker/track.
pub const SC_HIDE_DISABLED: i32 = 1 << 7;
pub const SC_SHOW_OVERLAYS_FLAG: i32 = 0; // overlays are a separate DNA field
pub const MARKER_DISABLED: i32 = 1 << 0;
pub const TRACK_HIDDEN: i32 = 1 << 5;

/// `ED_space_clip_marker_is_visible`
pub fn ed_space_clip_marker_is_visible(
    space_flag: i32, track_flag: i32, marker_flag: i32, show_overlays: bool,
) -> bool {
    if !show_overlays { return false; }
    if track_flag & TRACK_HIDDEN != 0 { return false; }
    if space_flag & SC_HIDE_DISABLED != 0 && marker_flag & MARKER_DISABLED != 0 { return false; }
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipCurveValueSource { SpeedX = 0, SpeedY = 1, ReprojectionError = 2 }
impl ClipCurveValueSource {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v { 0 => Some(Self::SpeedX), 1 => Some(Self::SpeedY), 2 => Some(Self::ReprojectionError), _ => None }
    }
}

/// Callback shapes declared in the header, as trait-object-free fn types.
pub type ClipTrackValueCallback = fn(userdata: &mut dyn FnMut(i32, f32), frame: i32, value: f32);
pub type ClipTrackValueSegmentStartCallback = fn(is_point: bool);
pub type ClipTrackValueSegmentEndCallback = fn();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDecl { pub idname: &'static str, pub register_fn: &'static str, pub source_file: &'static str }
const fn op(idname: &'static str, register_fn: &'static str, source_file: &'static str) -> OperatorDecl {
    OperatorDecl { idname, register_fn, source_file }
}

/// Operators declared in clip_intern.hh (clip_ops / graph / dopesheet /
/// tracking units), grouped by defining file.
pub const OPERATORS: &[OperatorDecl] = &[
    op("CLIP_OT_dopesheet_select_channel", "CLIP_OT_dopesheet_select_channel", "clip_dopesheet_ops.cc"),
    op("CLIP_OT_dopesheet_view_all", "CLIP_OT_dopesheet_view_all", "clip_dopesheet_ops.cc"),
    op("CLIP_OT_graph_select", "CLIP_OT_graph_select", "clip_graph_ops.cc"),
    op("CLIP_OT_graph_select_box", "CLIP_OT_graph_select_box", "clip_graph_ops.cc"),
    op("CLIP_OT_graph_select_all_markers", "CLIP_OT_graph_select_all_markers", "clip_graph_ops.cc"),
    op("CLIP_OT_graph_delete_curve", "CLIP_OT_graph_delete_curve", "clip_graph_ops.cc"),
    op("CLIP_OT_graph_delete_knot", "CLIP_OT_graph_delete_knot", "clip_graph_ops.cc"),
    op("CLIP_OT_graph_view_all", "CLIP_OT_graph_view_all", "clip_graph_ops.cc"),
    op("CLIP_OT_graph_center_current_frame", "CLIP_OT_graph_center_current_frame", "clip_graph_ops.cc"),
    op("CLIP_OT_graph_disable_markers", "CLIP_OT_graph_disable_markers", "clip_graph_ops.cc"),
    op("CLIP_OT_open", "CLIP_OT_open", "clip_ops.cc"),
    op("CLIP_OT_reload", "CLIP_OT_reload", "clip_ops.cc"),
    op("CLIP_OT_view_pan", "CLIP_OT_view_pan", "clip_ops.cc"),
    op("CLIP_OT_view_zoom", "CLIP_OT_view_zoom", "clip_ops.cc"),
    op("CLIP_OT_view_zoom_in", "CLIP_OT_view_zoom_in", "clip_ops.cc"),
    op("CLIP_OT_view_zoom_out", "CLIP_OT_view_zoom_out", "clip_ops.cc"),
    op("CLIP_OT_view_zoom_ratio", "CLIP_OT_view_zoom_ratio", "clip_ops.cc"),
    op("CLIP_OT_view_all", "CLIP_OT_view_all", "clip_ops.cc"),
    op("CLIP_OT_view_selected", "CLIP_OT_view_selected", "clip_ops.cc"),
    op("CLIP_OT_view_center_cursor", "CLIP_OT_view_center_cursor", "clip_ops.cc"),
    op("CLIP_OT_change_frame", "CLIP_OT_change_frame", "clip_ops.cc"),
    op("CLIP_OT_rebuild_proxy", "CLIP_OT_rebuild_proxy", "clip_ops.cc"),
    op("CLIP_OT_mode_set", "CLIP_OT_mode_set", "clip_ops.cc"),
    op("CLIP_OT_view_ndof", "CLIP_OT_view_ndof", "clip_ops.cc"),
    op("CLIP_OT_prefetch", "CLIP_OT_prefetch", "clip_ops.cc"),
    op("CLIP_OT_set_scene_frames", "CLIP_OT_set_scene_frames", "clip_ops.cc"),
    op("CLIP_OT_cursor_set", "CLIP_OT_cursor_set", "clip_ops.cc"),
    op("CLIP_OT_lock_selection_toggle", "CLIP_OT_lock_selection_toggle", "clip_ops.cc"),
    op("CLIP_OT_add_marker", "CLIP_OT_add_marker", "tracking_ops.cc"),
    op("CLIP_OT_add_marker_at_click", "CLIP_OT_add_marker_at_click", "tracking_ops.cc"),
    op("CLIP_OT_delete_track", "CLIP_OT_delete_track", "tracking_ops.cc"),
    op("CLIP_OT_delete_marker", "CLIP_OT_delete_marker", "tracking_ops.cc"),
    op("CLIP_OT_track_markers", "CLIP_OT_track_markers", "tracking_ops.cc"),
    op("CLIP_OT_refine_markers", "CLIP_OT_refine_markers", "tracking_ops.cc"),
    op("CLIP_OT_solve_camera", "CLIP_OT_solve_camera", "tracking_ops_solve.cc"),
    op("CLIP_OT_clear_solution", "CLIP_OT_clear_solution", "tracking_ops_solve.cc"),
    op("CLIP_OT_clear_track_path", "CLIP_OT_clear_track_path", "tracking_ops.cc"),
    op("CLIP_OT_join_tracks", "CLIP_OT_join_tracks", "tracking_ops.cc"),
    op("CLIP_OT_average_tracks", "CLIP_OT_average_tracks", "tracking_ops.cc"),
    op("CLIP_OT_disable_markers", "CLIP_OT_disable_markers", "tracking_ops.cc"),
    op("CLIP_OT_hide_tracks", "CLIP_OT_hide_tracks", "tracking_ops.cc"),
    op("CLIP_OT_hide_tracks_clear", "CLIP_OT_hide_tracks_clear", "tracking_ops.cc"),
    op("CLIP_OT_lock_tracks", "CLIP_OT_lock_tracks", "tracking_ops.cc"),
    op("CLIP_OT_set_solver_keyframe", "CLIP_OT_set_solver_keyframe", "tracking_ops_solve.cc"),
    op("CLIP_OT_set_origin", "CLIP_OT_set_origin", "tracking_ops_orient.cc"),
    op("CLIP_OT_set_plane", "CLIP_OT_set_plane", "tracking_ops_orient.cc"),
    op("CLIP_OT_set_axis", "CLIP_OT_set_axis", "tracking_ops_orient.cc"),
    op("CLIP_OT_set_scale", "CLIP_OT_set_scale", "tracking_ops_orient.cc"),
    op("CLIP_OT_set_solution_scale", "CLIP_OT_set_solution_scale", "tracking_ops_orient.cc"),
    op("CLIP_OT_apply_solution_scale", "CLIP_OT_apply_solution_scale", "tracking_ops_orient.cc"),
    op("CLIP_OT_slide_marker", "CLIP_OT_slide_marker", "tracking_ops.cc"),
];

pub fn operators_from(source_file: &str) -> Vec<&'static OperatorDecl> {
    OPERATORS.iter().filter(|o| o.source_file == source_file).collect()
}
pub fn find_operator(idname: &str) -> Option<&'static OperatorDecl> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

/// Draw/entry functions declared in the header.
pub const DRAW_FUNCTIONS: &[(&str, &str)] = &[
    ("clip_draw_dopesheet_main", "clip_dopesheet_draw.cc"),
    ("clip_draw_dopesheet_channels", "clip_dopesheet_draw.cc"),
    ("clip_draw_main", "clip_draw.cc"),
    ("clip_draw_grease_pencil", "clip_draw.cc"),
    ("clip_draw_cache_and_notes", "clip_draw.cc"),
    ("clip_draw_graph", "clip_graph_draw.cc"),
    ("clip_start_prefetch_job", "clip_editor.cc"),
    ("ED_clip_buttons_register", "clip_buttons.cc"),
    ("ED_clip_graph_center_current_frame", "clip_graph_ops.cc"),
    ("tracking_find_slidable_track_in_proximity", "tracking_ops.cc"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn channel_geometry() {
        let w = 20.0;
        assert!((channel_height(w) - 16.0).abs() < 1e-6);
        assert!((channel_step(w) - 18.0).abs() < 1e-6);
        assert_eq!(channel_index_at_y(channel_y(3, w, 10.0), w, 10.0), Some(3));
    }
    #[test] fn visibility_and_ops() {
        assert!(ed_space_clip_marker_is_visible(0, 0, 0, true));
        assert!(!ed_space_clip_marker_is_visible(SC_HIDE_DISABLED, 0, MARKER_DISABLED, true));
        assert!(!ed_space_clip_marker_is_visible(0, TRACK_HIDDEN, 0, true));
        assert!(find_operator("CLIP_OT_open").is_some());
        assert_eq!(operators_from("clip_graph_ops.cc").len(), 8);
    }
}
