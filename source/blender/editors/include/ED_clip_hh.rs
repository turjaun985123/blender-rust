//! Movie-clip editor space: polls, zoom/aspect, tracking/mask selection and view lock state.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_clip.hh";
pub const ORIGINAL_LINES: u32 = 181;
pub const STATUS: &str = "written-partial: clip space geometry/poll logic over stand-ins; image buffer and tracking execution recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ARegion"),
    ("struct", "ImBuf"),
    ("struct", "Main"),
    ("struct", "Mask"),
    ("struct", "MovieClip"),
    ("struct", "SpaceClip"),
    ("struct", "bContext"),
    ("struct", "bScreen"),
    ("struct", "ClipViewLockState"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_space_clip_poll", signature: "bool ED_space_clip_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_space_clip_view_clip_poll", signature: "bool ED_space_clip_view_clip_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_space_clip_view_clip_with_region_poll", signature: "bool ED_space_clip_view_clip_with_region_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_space_clip_tracking_poll", signature: "bool ED_space_clip_tracking_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_space_clip_maskedit_poll", signature: "bool ED_space_clip_maskedit_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_space_clip_maskedit_visible_splines_poll", signature: "bool ED_space_clip_maskedit_visible_splines_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_space_clip_maskedit_mask_poll", signature: "bool ED_space_clip_maskedit_mask_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_space_clip_maskedit_mask_visible_splines_poll", signature: "bool ED_space_clip_maskedit_mask_visible_splines_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_space_clip_get_size", signature: "void ED_space_clip_get_size(const SpaceClip *sc, int *r_width, int *r_height)", category: "editor" },
    FunctionSpec { name: "ED_space_clip_get_size_fl", signature: "void ED_space_clip_get_size_fl(const SpaceClip *sc, float r_size[2])", category: "editor" },
    FunctionSpec { name: "ED_space_clip_get_zoom", signature: "void ED_space_clip_get_zoom(const SpaceClip *sc, const ARegion *region, float *r_zoomx, float *r_zoomy)", category: "editor" },
    FunctionSpec { name: "ED_space_clip_get_aspect", signature: "void ED_space_clip_get_aspect(const SpaceClip *sc, float *r_aspx, float *r_aspy)", category: "editor" },
    FunctionSpec { name: "ED_space_clip_get_aspect_dimension_aware", signature: "void ED_space_clip_get_aspect_dimension_aware(const SpaceClip *sc, float *r_aspx, float *r_aspy)", category: "editor" },
    FunctionSpec { name: "ED_space_clip_get_clip_frame_number", signature: "int ED_space_clip_get_clip_frame_number(const SpaceClip *sc)", category: "editor" },
    FunctionSpec { name: "ED_space_clip_get_buffer", signature: "ImBuf * ED_space_clip_get_buffer(const SpaceClip *sc)", category: "editor" },
    FunctionSpec { name: "ED_space_clip_get_stable_buffer", signature: "ImBuf * ED_space_clip_get_stable_buffer(const SpaceClip *sc, float loc[2], float *scale, float *angle)", category: "editor" },
    FunctionSpec { name: "ED_space_clip_get_position", signature: "bool ED_space_clip_get_position(const SpaceClip *sc, const ARegion *region, const int mval[2], float r_fpos[2])", category: "editor" },
    FunctionSpec { name: "ED_space_clip_color_sample", signature: "bool ED_space_clip_color_sample(const SpaceClip *sc, const ARegion *region, const int mval[2], float r_col[3])", category: "editor" },
    FunctionSpec { name: "ED_clip_update_frame", signature: "void ED_clip_update_frame(const Main *mainp, int cfra)", category: "editor" },
    FunctionSpec { name: "ED_clip_view_selection", signature: "bool ED_clip_view_selection(const bContext *C, const ARegion *region, bool fit)", category: "selection" },
    FunctionSpec { name: "ED_clip_select_all", signature: "void ED_clip_select_all(const SpaceClip *sc, int action, bool *r_has_selection)", category: "selection" },
    FunctionSpec { name: "ED_clip_can_select", signature: "bool ED_clip_can_select(bContext *C)", category: "selection" },
    FunctionSpec { name: "ED_clip_point_undistorted_pos", signature: "void ED_clip_point_undistorted_pos(const SpaceClip *sc, const float co[2], float r_co[2])", category: "editor" },
    FunctionSpec { name: "ED_clip_point_stable_pos", signature: "void ED_clip_point_stable_pos(const SpaceClip *sc, const ARegion *region, float x, float y, float *xr, float *yr)", category: "editor" },
    FunctionSpec { name: "ED_clip_point_stable_pos__reverse", signature: "void ED_clip_point_stable_pos__reverse(const SpaceClip *sc, const ARegion *region, const float co[2], float r_co[2])", category: "editor" },
    FunctionSpec { name: "ED_clip_mouse_pos", signature: "void ED_clip_mouse_pos(const SpaceClip *sc, const ARegion *region, const int mval[2], float r_co[2])", category: "editor" },
    FunctionSpec { name: "ED_space_clip_check_show_trackedit", signature: "bool ED_space_clip_check_show_trackedit(const SpaceClip *sc)", category: "editor" },
    FunctionSpec { name: "ED_space_clip_check_show_maskedit", signature: "bool ED_space_clip_check_show_maskedit(const SpaceClip *sc)", category: "editor" },
    FunctionSpec { name: "ED_space_clip_get_clip", signature: "MovieClip * ED_space_clip_get_clip(const SpaceClip *sc)", category: "editor" },
    FunctionSpec { name: "ED_space_clip_set_clip", signature: "void ED_space_clip_set_clip(bContext *C, bScreen *screen, SpaceClip *sc, MovieClip *clip)", category: "editor" },
    FunctionSpec { name: "ED_space_clip_get_mask", signature: "Mask * ED_space_clip_get_mask(const SpaceClip *sc)", category: "editor" },
    FunctionSpec { name: "ED_space_clip_set_mask", signature: "void ED_space_clip_set_mask(bContext *C, SpaceClip *sc, Mask *mask)", category: "editor" },
    FunctionSpec { name: "ED_clip_view_lock_state_store", signature: "void ED_clip_view_lock_state_store(const bContext *C, ClipViewLockState *state)", category: "editor" },
    FunctionSpec { name: "ED_clip_view_lock_state_restore_no_jump", signature: "void ED_clip_view_lock_state_restore_no_jump(const bContext *C, const ClipViewLockState *state)", category: "editor" },
    FunctionSpec { name: "ED_operatormacros_clip", signature: "void ED_operatormacros_clip()", category: "operator-registration" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipMode { Tracking, Mask }
#[derive(Clone, Debug)]
pub struct SpaceClipState { pub clip: Option<String>, pub mask: Option<String>,
    pub mode: ClipMode, pub zoom: f32, pub offset: [f32; 2], pub frame: i32,
    pub width: i32, pub height: i32, pub visible_splines: bool }
impl SpaceClipState {
    pub fn poll(&self) -> bool { self.clip.is_some() }
    pub fn tracking_poll(&self) -> bool { self.poll() && self.mode == ClipMode::Tracking }
    pub fn maskedit_poll(&self) -> bool { self.mode == ClipMode::Mask && self.mask.is_some() }
    pub fn maskedit_visible_splines_poll(&self) -> bool {
        self.maskedit_poll() && self.visible_splines
    }
    pub fn aspect(&self) -> f32 {
        if self.height == 0 { 1.0 } else { self.width as f32 / self.height as f32 }
    }
    /// Region pixel -> clip-normalised position.
    pub fn mouse_pos(&self, region: [f32; 2], region_size: [f32; 2]) -> [f32; 2] {
        [ (region[0] / region_size[0].max(1.0) - 0.5) / self.zoom.max(0.001) + 0.5 + self.offset[0],
          (region[1] / region_size[1].max(1.0) - 0.5) / self.zoom.max(0.001) + 0.5 + self.offset[1] ]
    }
    pub fn view_all(&mut self) { self.zoom = 1.0; self.offset = [0.0, 0.0]; }
    pub fn frame_number(&self, scene_frame: i32, offset: i32) -> i32 {
        (scene_frame + offset).max(1)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipViewLockState { pub zoom: f32, pub offset: [f32; 2], pub frame: i32 }
impl ClipViewLockState {
    pub fn store(state: &SpaceClipState) -> Self {
        Self { zoom: state.zoom, offset: state.offset, frame: state.frame }
    }
    pub fn restore_no_jump(&self, state: &mut SpaceClipState) {
        state.zoom = self.zoom; state.offset = self.offset;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_space_clip_poll").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
