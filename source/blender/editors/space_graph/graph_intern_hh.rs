//! Rust equivalent of Blender's graph editor internal declarations.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_graph/graph_intern.hh";
pub const ORIGINAL_LINES: u32 = 267;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum GraphKeysLeftRightSelectMode { Test = 0, Left = 1, Right = 2 }
impl GraphKeysLeftRightSelectMode {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v { 0 => Some(Self::Test), 1 => Some(Self::Left), 2 => Some(Self::Right), _ => None }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum GraphKeySelectKeyHandlesAction { Select = 0, Deselect = 1, Keep = 2 }
impl GraphKeySelectKeyHandlesAction {
    pub fn apply(self, cur: bool) -> bool {
        match self { Self::Select => true, Self::Deselect => false, Self::Keep => cur }
    }
    pub fn from_i32(v: i32) -> Option<Self> {
        match v { 0 => Some(Self::Select), 1 => Some(Self::Deselect), 2 => Some(Self::Keep), _ => None }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum GraphKeysColumnSelectMode { Keys = 0, CurrentFrame = 1, MarkersColumn = 2, MarkersBetween = 3 }
impl GraphKeysColumnSelectMode {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v { 0 => Some(Self::Keys), 1 => Some(Self::CurrentFrame),
                  2 => Some(Self::MarkersColumn), 3 => Some(Self::MarkersBetween), _ => None }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum GraphKeysSnapMode {
    CurrentFrame = 1, NearestFrame = 2, NearestSecond = 3,
    NearestMarker = 4, Horizontal = 5, Value = 6,
}
impl GraphKeysSnapMode {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v { 1 => Some(Self::CurrentFrame), 2 => Some(Self::NearestFrame),
                  3 => Some(Self::NearestSecond), 4 => Some(Self::NearestMarker),
                  5 => Some(Self::Horizontal), 6 => Some(Self::Value), _ => None }
    }
    pub fn affects_time(self) -> bool { !matches!(self, Self::Horizontal | Self::Value) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum GraphKeysEqualizeMode { Left = 1, Right = 2, Both = 3 }
impl GraphKeysEqualizeMode {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v { 1 => Some(Self::Left), 2 => Some(Self::Right), 3 => Some(Self::Both), _ => None }
    }
    pub fn left(self) -> bool { matches!(self, Self::Left | Self::Both) }
    pub fn right(self) -> bool { matches!(self, Self::Right | Self::Both) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum GraphKeysMirrorMode { CurrentFrame = 1, YAxis = 2, XAxis = 3, Marker = 4, Value = 5 }
impl GraphKeysMirrorMode {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v { 1 => Some(Self::CurrentFrame), 2 => Some(Self::YAxis), 3 => Some(Self::XAxis),
                  4 => Some(Self::Marker), 5 => Some(Self::Value), _ => None }
    }
    pub fn flips_time(self) -> bool {
        matches!(self, Self::CurrentFrame | Self::YAxis | Self::Marker)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum EditKeyframesSelect { Deselect = 0, Select = 1, Invert = 2 }
impl EditKeyframesSelect {
    pub fn apply(self, cur: bool) -> bool {
        match self { Self::Deselect => false, Self::Select => true, Self::Invert => !cur }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorUnit { Select, Edit, Slider, View }
#[derive(Clone, Copy, Debug)]
pub struct OperatorDecl { pub idname: &'static str, pub unit: OperatorUnit }
const fn d(idname: &'static str, unit: OperatorUnit) -> OperatorDecl {
    OperatorDecl { idname, unit }
}
use OperatorUnit::{Edit, Select, Slider, View};
pub const OPERATOR_DECLS: &[OperatorDecl] = &[
    d("GRAPH_OT_select_all", Select), d("GRAPH_OT_select_box", Select),
    d("GRAPH_OT_select_lasso", Select), d("GRAPH_OT_select_circle", Select),
    d("GRAPH_OT_select_column", Select), d("GRAPH_OT_select_linked", Select),
    d("GRAPH_OT_select_more", Select), d("GRAPH_OT_select_less", Select),
    d("GRAPH_OT_select_leftright", Select), d("GRAPH_OT_select_key_handles", Select),
    d("GRAPH_OT_clickselect", Select),
    d("GRAPH_OT_previewrange_set", View), d("GRAPH_OT_view_all", View),
    d("GRAPH_OT_view_selected", View), d("GRAPH_OT_view_frame", View),
    d("GRAPH_OT_local_view", View), d("GRAPH_OT_ghost_curves_create", View),
    d("GRAPH_OT_ghost_curves_clear", View),
    d("GRAPH_OT_click_insert", Edit), d("GRAPH_OT_keyframe_insert", Edit),
    d("GRAPH_OT_copy", Edit), d("GRAPH_OT_paste", Edit),
    d("GRAPH_OT_duplicate", Edit), d("GRAPH_OT_delete", Edit),
    d("GRAPH_OT_clean", Edit), d("GRAPH_OT_bake_keys", Edit),
    d("GRAPH_OT_keys_to_samples", Edit), d("GRAPH_OT_samples_to_keys", Edit),
    d("GRAPH_OT_sound_to_samples", Edit), d("GRAPH_OT_smooth", Edit),
    d("GRAPH_OT_euler_filter", Edit), d("GRAPH_OT_handle_type", Edit),
    d("GRAPH_OT_interpolation_type", Edit), d("GRAPH_OT_extrapolation_type", Edit),
    d("GRAPH_OT_easing_type", Edit), d("GRAPH_OT_frame_jump", Edit),
    d("GRAPH_OT_keyframe_jump", Edit), d("GRAPH_OT_snap_cursor_value", Edit),
    d("GRAPH_OT_snap", Edit), d("GRAPH_OT_equalize_handles", Edit),
    d("GRAPH_OT_mirror", Edit), d("GRAPH_OT_fmodifier_add", Edit),
    d("GRAPH_OT_fmodifier_delete", Edit), d("GRAPH_OT_fmodifier_copy", Edit),
    d("GRAPH_OT_fmodifier_paste", Edit), d("GRAPH_OT_driver_variables_copy", Edit),
    d("GRAPH_OT_driver_variables_paste", Edit), d("GRAPH_OT_driver_delete_invalid", Edit),
    d("GRAPH_OT_blend_to_neighbor", Slider), d("GRAPH_OT_breakdown", Slider),
    d("GRAPH_OT_ease", Slider), d("GRAPH_OT_blend_offset", Slider),
    d("GRAPH_OT_blend_to_ease", Slider), d("GRAPH_OT_match_slope", Slider),
    d("GRAPH_OT_shear", Slider), d("GRAPH_OT_scale_average", Slider),
    d("GRAPH_OT_push_pull", Slider), d("GRAPH_OT_time_offset", Slider),
    d("GRAPH_OT_scale_from_neighbor", Slider), d("GRAPH_OT_decimate", Slider),
    d("GRAPH_OT_blend_to_default", Slider), d("GRAPH_OT_butterworth_smooth", Slider),
    d("GRAPH_OT_gaussian_smooth", Slider),
];
pub const HELPER_DECLS: &[&str] = &[
    "graph_draw_channel_names", "graph_draw_curves", "graph_draw_fcurves",
    "graph_draw_ghost_curves", "deselect_graph_keys", "get_graph_keyframe_extents",
    "graph_buttons_register", "get_active_fcurve_channel",
    "graphop_visible_keyframes_poll", "graphop_editable_keyframes_poll",
    "graphop_active_fcurve_poll", "graphop_active_editable_fcurve_ctx_poll",
    "graphop_selected_fcurve_poll", "graphedit_keymap", "graphedit_operatortypes",
];
pub fn find_operator(idname: &str) -> Option<&'static OperatorDecl> {
    OPERATOR_DECLS.iter().find(|x| x.idname == idname)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn values() {
        assert_eq!(GraphKeysSnapMode::CurrentFrame as i32, 1);
        assert_eq!(GraphKeysMirrorMode::Value as i32, 5);
        assert_eq!(GraphKeysColumnSelectMode::from_i32(3),
                   Some(GraphKeysColumnSelectMode::MarkersBetween));
        assert_eq!(GraphKeysLeftRightSelectMode::from_i32(9), None);
    }
    #[test] fn decls_unique() {
        for (i, a) in OPERATOR_DECLS.iter().enumerate() {
            assert!(OPERATOR_DECLS[..i].iter().all(|b| b.idname != a.idname));
        }
        assert_eq!(find_operator("GRAPH_OT_decimate").unwrap().unit, OperatorUnit::Slider);
        assert!(GraphKeySelectKeyHandlesAction::Keep.apply(true));
        assert!(!EditKeyframesSelect::Invert.apply(true));
    }
}
