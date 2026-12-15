//! Image editor space: buffers, zoom/aspect, colour sampling and UV aspect.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_image.hh";
pub const ORIGINAL_LINES: u32 = 251;
pub const STATUS: &str = "written-partial: image space geometry logic over stand-ins; image buffer acquisition recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ARegion"),
    ("struct", "ImBuf"),
    ("struct", "Image"),
    ("struct", "ImageUser"),
    ("struct", "Main"),
    ("struct", "ReportList"),
    ("struct", "Scene"),
    ("struct", "SpaceImage"),
    ("struct", "View2D"),
    ("struct", "bContext"),
    ("struct", "Paint"),
    ("struct", "wmOperator"),
    ("struct", "wmWindowManager"),
    ("struct", "ImageFrame"),
    ("struct", "ImageFrameRange"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_space_image_zoom_level", signature: "float ED_space_image_zoom_level(const View2D *v2d, int grid_dimension)", category: "editor" },
    FunctionSpec { name: "ED_space_image_grid_steps", signature: "void ED_space_image_grid_steps(SpaceImage *sima, float grid_steps_x[SI_GRID_STEPS_LEN], float grid_steps_y[SI_GRID_STEPS_LEN], int grid_dimension)", category: "editor" },
    FunctionSpec { name: "ED_space_image_increment_snap_value", signature: "float ED_space_image_increment_snap_value(int grid_dimensions, const float grid_steps[SI_GRID_STEPS_LEN], float zoom_factor)", category: "editor" },
    FunctionSpec { name: "ED_space_image", signature: "Image * ED_space_image(const SpaceImage *sima)", category: "editor" },
    FunctionSpec { name: "ED_space_image_set", signature: "void ED_space_image_set(Main *bmain, SpaceImage *sima, Image *ima, bool automatic)", category: "editor" },
    FunctionSpec { name: "ED_space_image_sync", signature: "void ED_space_image_sync(Main *bmain, Image *image, bool ignore_render_viewer)", category: "editor" },
    FunctionSpec { name: "ED_space_image_auto_set", signature: "void ED_space_image_auto_set(const bContext *C, SpaceImage *sima)", category: "editor" },
    FunctionSpec { name: "ED_space_image_get_mask", signature: "Mask * ED_space_image_get_mask(const SpaceImage *sima)", category: "editor" },
    FunctionSpec { name: "ED_space_image_set_mask", signature: "void ED_space_image_set_mask(bContext *C, SpaceImage *sima, Mask *mask)", category: "editor" },
    FunctionSpec { name: "ED_space_image_get_position", signature: "bool ED_space_image_get_position(SpaceImage *sima, ARegion *region, const int mval[2], float r_fpos[2])", category: "editor" },
    FunctionSpec { name: "ED_space_image_color_sample", signature: "bool ED_space_image_color_sample(SpaceImage *sima, ARegion *region, const int mval[2], float r_col[3], bool *r_is_data)", category: "editor" },
    FunctionSpec { name: "ED_space_image_acquire_buffer", signature: "ImBuf * ED_space_image_acquire_buffer(SpaceImage *sima, void **r_lock, int tile, const bool ensure_host_buffer)", category: "editor" },
    FunctionSpec { name: "ED_space_image_get_display_channel_mask", signature: "int ED_space_image_get_display_channel_mask(ImBuf *ibuf)", category: "editor" },
    FunctionSpec { name: "ED_space_image_release_buffer", signature: "void ED_space_image_release_buffer(SpaceImage *sima, ImBuf *ibuf, void *lock)", category: "editor" },
    FunctionSpec { name: "ED_space_image_has_buffer", signature: "bool ED_space_image_has_buffer(SpaceImage *sima)", category: "editor" },
    FunctionSpec { name: "ED_space_image_get_size", signature: "void ED_space_image_get_size(SpaceImage *sima, int *r_width, int *r_height)", category: "editor" },
    FunctionSpec { name: "ED_space_image_get_size_fl", signature: "void ED_space_image_get_size_fl(SpaceImage *sima, float r_size[2])", category: "editor" },
    FunctionSpec { name: "ED_space_image_get_aspect", signature: "void ED_space_image_get_aspect(SpaceImage *sima, float *r_aspx, float *r_aspy)", category: "editor" },
    FunctionSpec { name: "ED_space_image_get_zoom", signature: "void ED_space_image_get_zoom(SpaceImage *sima, const ARegion *region, float *r_zoomx, float *r_zoomy)", category: "editor" },
    FunctionSpec { name: "ED_space_image_get_uv_aspect", signature: "void ED_space_image_get_uv_aspect(SpaceImage *sima, float *r_aspx, float *r_aspy)", category: "editor" },
    FunctionSpec { name: "ED_space_image_scopes_update", signature: "void ED_space_image_scopes_update(const bContext *C, SpaceImage *sima, ImBuf *ibuf, bool use_view_settings)", category: "editor" },
    FunctionSpec { name: "ED_space_image_paint_update", signature: "void ED_space_image_paint_update(Main *bmain, wmWindowManager *wm, Scene *scene)", category: "editor" },
    FunctionSpec { name: "ED_image_get_uv_aspect", signature: "void ED_image_get_uv_aspect(Image *ima, ImageUser *iuser, float *r_aspx, float *r_aspy)", category: "editor" },
    FunctionSpec { name: "ED_image_mouse_pos", signature: "void ED_image_mouse_pos(SpaceImage *sima, const ARegion *region, const int mval[2], float co[2])", category: "editor" },
    FunctionSpec { name: "ED_image_view_center_to_point", signature: "void ED_image_view_center_to_point(SpaceImage *sima, float x, float y)", category: "editor" },
    FunctionSpec { name: "ED_image_point_pos", signature: "void ED_image_point_pos(SpaceImage *sima, const ARegion *region, float x, float y, float *r_x, float *r_y)", category: "editor" },
    FunctionSpec { name: "ED_image_point_pos__reverse", signature: "void ED_image_point_pos__reverse(SpaceImage *sima, const ARegion *region, const float co[2], float r_co[2])", category: "editor" },
    FunctionSpec { name: "ED_image_slot_cycle", signature: "bool ED_image_slot_cycle(Image *image, int direction)", category: "editor" },
    FunctionSpec { name: "ED_space_image_show_render", signature: "bool ED_space_image_show_render(const SpaceImage *sima)", category: "editor" },
    FunctionSpec { name: "ED_space_image_show_paint", signature: "bool ED_space_image_show_paint(const SpaceImage *sima)", category: "editor" },
    FunctionSpec { name: "ED_space_image_show_mask", signature: "bool ED_space_image_show_mask(const SpaceImage *sima)", category: "editor" },
    FunctionSpec { name: "ED_space_image_show_uvedit", signature: "bool ED_space_image_show_uvedit(const SpaceImage *sima, Object *obedit)", category: "editor" },
    FunctionSpec { name: "ED_space_image_paint_curve", signature: "bool ED_space_image_paint_curve(const bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_space_image_check_show_maskedit", signature: "bool ED_space_image_check_show_maskedit(SpaceImage *sima, Object *obedit)", category: "editor" },
    FunctionSpec { name: "ED_space_image_maskedit_poll", signature: "bool ED_space_image_maskedit_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_space_image_maskedit_visible_splines_poll", signature: "bool ED_space_image_maskedit_visible_splines_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_space_image_maskedit_mask_poll", signature: "bool ED_space_image_maskedit_mask_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_space_image_maskedit_mask_visible_splines_poll", signature: "bool ED_space_image_maskedit_mask_visible_splines_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_space_image_cursor_poll", signature: "bool ED_space_image_cursor_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_space_image_region_cursor_poll", signature: "bool ED_space_image_region_cursor_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_image_draw_info", signature: "void ED_image_draw_info(Scene *scene, ARegion *region, bool color_manage, bool use_default_view, int channels, int x, int y, const unsigned char cp[4], const float fp[4], const float linearcol[4])", category: "draw" },
    FunctionSpec { name: "ED_space_image_show_cache", signature: "bool ED_space_image_show_cache(const SpaceImage *sima)", category: "editor" },
    FunctionSpec { name: "ED_space_image_show_cache_and_mval_over", signature: "bool ED_space_image_show_cache_and_mval_over(const SpaceImage *sima, ARegion *region, const int mval[2])", category: "editor" },
    FunctionSpec { name: "ED_image_should_save_modified", signature: "bool ED_image_should_save_modified(const Main *bmain)", category: "editor" },
    FunctionSpec { name: "ED_image_save_all_modified_info", signature: "int ED_image_save_all_modified_info(const Main *bmain, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "ED_image_save_all_modified", signature: "bool ED_image_save_all_modified(const bContext *C, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "ED_image_internal_autosave_flush", signature: "void ED_image_internal_autosave_flush(const Main *bmain)", category: "editor" },
    FunctionSpec { name: "ED_image_filesel_detect_sequences", signature: "ListBaseT<ImageFrameRange> ED_image_filesel_detect_sequences(StringRefNull blendfile_path, StringRefNull root_path, wmOperator *op, bool detect_udim)", category: "editor" },
    FunctionSpec { name: "ED_image_tools_paint_poll", signature: "bool ED_image_tools_paint_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_image_buttons_contexts", signature: "std::array<const char *, 4> ED_image_buttons_contexts(const bContext *C)", category: "editor" },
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

#[derive(Clone, Debug)]
pub struct SpaceImageState { pub image: Option<String>, pub mask: Option<String>,
    pub zoom: f32, pub offset: [f32; 2], pub width: i32, pub height: i32,
    pub display_channels: u8, pub uv_aspect: [f32; 2] }
impl SpaceImageState {
    pub fn aspect(&self) -> f32 {
        if self.height == 0 { 1.0 } else { self.width as f32 / self.height as f32 }
    }
    pub fn zoom_level(&self) -> i32 { self.zoom.log2().round() as i32 }
    pub fn grid_steps(&self) -> f32 {
        let mut step = 1.0f32;
        while step * self.zoom < 8.0 { step *= 2.0; }
        while step * self.zoom > 64.0 { step /= 2.0; }
        step
    }
    pub fn increment_snap_value(&self, value: f32, increment: f32) -> f32 {
        if increment == 0.0 { value } else { (value / increment).round() * increment }
    }
    pub fn mouse_pos(&self, region: [f32; 2], region_size: [f32; 2]) -> [f32; 2] {
        [ (region[0] / region_size[0].max(1.0) - 0.5) / self.zoom.max(0.001) + 0.5 + self.offset[0],
          (region[1] / region_size[1].max(1.0) - 0.5) / self.zoom.max(0.001) + 0.5 + self.offset[1] ]
    }
    pub fn display_channel_mask(&self) -> [bool; 4] {
        [self.display_channels & 1 != 0, self.display_channels & 2 != 0,
         self.display_channels & 4 != 0, self.display_channels & 8 != 0]
    }
    pub fn has_buffer(&self) -> bool { self.image.is_some() && self.width > 0 }
}
pub fn color_sample(pixels: &[[f32; 4]], width: i32, pos: [f32; 2]) -> Option<[f32; 4]> {
    if width <= 0 { return None; }
    let x = (pos[0] * width as f32) as i32;
    let height = pixels.len() as i32 / width;
    let y = (pos[1] * height as f32) as i32;
    if x < 0 || y < 0 || x >= width || y >= height { return None; }
    pixels.get((y * width + x) as usize).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_space_image_zoom_level").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
