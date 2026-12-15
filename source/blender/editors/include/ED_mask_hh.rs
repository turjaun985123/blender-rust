//! Mask editor: splines, points, shapes, autokey and mask operators.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_mask.hh";
pub const ORIGINAL_LINES: u32 = 217;
pub const STATUS: &str = "written-partial: mask point/shape logic over stand-ins; spline storage and drawing recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ARegion"),
    ("struct", "Main"),
    ("struct", "CfraElem"),
    ("struct", "Depsgraph"),
    ("struct", "KeyframeEditData"),
    ("struct", "MaskLayer"),
    ("struct", "MaskLayerShape"),
    ("struct", "Scene"),
    ("struct", "ScrArea"),
    ("struct", "bContext"),
    ("struct", "wmKeyConfig"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_maskedit_poll", signature: "bool ED_maskedit_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_maskedit_visible_splines_poll", signature: "bool ED_maskedit_visible_splines_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_maskedit_mask_poll", signature: "bool ED_maskedit_mask_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_maskedit_mask_visible_splines_poll", signature: "bool ED_maskedit_mask_visible_splines_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "ED_mask_deselect_all", signature: "void ED_mask_deselect_all(const bContext *C)", category: "selection" },
    FunctionSpec { name: "ED_operatortypes_mask", signature: "void ED_operatortypes_mask()", category: "operator-registration" },
    FunctionSpec { name: "ED_keymap_mask", signature: "void ED_keymap_mask(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "ED_operatormacros_mask", signature: "void ED_operatormacros_mask()", category: "operator-registration" },
    FunctionSpec { name: "ED_mask_get_size", signature: "void ED_mask_get_size(ScrArea *area, int *r_width, int *r_height)", category: "editor" },
    FunctionSpec { name: "ED_mask_zoom", signature: "void ED_mask_zoom(ScrArea *area, ARegion *region, float *r_zoomx, float *r_zoomy)", category: "editor" },
    FunctionSpec { name: "ED_mask_get_aspect", signature: "void ED_mask_get_aspect(ScrArea *area, ARegion *region, float *r_aspx, float *r_aspy)", category: "editor" },
    FunctionSpec { name: "ED_mask_pixelspace_factor", signature: "void ED_mask_pixelspace_factor(ScrArea *area, ARegion *region, float *r_scalex, float *r_scaley)", category: "editor" },
    FunctionSpec { name: "ED_mask_mouse_pos", signature: "void ED_mask_mouse_pos(ScrArea *area, ARegion *region, const int mval[2], float r_co[2])", category: "editor" },
    FunctionSpec { name: "ED_mask_point_pos", signature: "void ED_mask_point_pos(ScrArea *area, ARegion *region, float x, float y, float *r_x, float *r_y)", category: "editor" },
    FunctionSpec { name: "ED_mask_point_pos__reverse", signature: "void ED_mask_point_pos__reverse(ScrArea *area, ARegion *region, float x, float y, float *r_x, float *r_y)", category: "editor" },
    FunctionSpec { name: "ED_mask_cursor_location_get", signature: "void ED_mask_cursor_location_get(ScrArea *area, float cursor[2])", category: "editor" },
    FunctionSpec { name: "ED_mask_selected_minmax", signature: "bool ED_mask_selected_minmax(const bContext *C, float min[2], float max[2], bool handles_as_knot, bool handles_as_knot_selected_only)", category: "selection" },
    FunctionSpec { name: "ED_mask_center_from_pivot_ex", signature: "void ED_mask_center_from_pivot_ex(const bContext *C, ScrArea *area, char mode, bool handles_as_knot_selected_only, float r_center[2], bool *r_has_select)", category: "editor" },
    FunctionSpec { name: "ED_mask_draw_region", signature: "void ED_mask_draw_region(Depsgraph *depsgraph, Mask *mask, ARegion *region, bool show_overlays, MaskDrawFlag draw_flag, MaskDrawType draw_type, MaskOverlayMode overlay_mode, float blend_factor, int width_i, int height_i, float aspx, float aspy, bool do_scale_applied, bool do_draw_cb, float stabmat[4][4], const bContext *C)", category: "draw" },
    FunctionSpec { name: "ED_mask_draw_frames", signature: "void ED_mask_draw_frames(Mask *mask, ARegion *region, int cfra, int sfra, int efra)", category: "draw" },
    FunctionSpec { name: "ED_mask_layer_shape_auto_key", signature: "void ED_mask_layer_shape_auto_key(const bContext *C, MaskLayer *mask_layer, int frame)", category: "editor" },
    FunctionSpec { name: "ED_mask_layer_shape_auto_key_all", signature: "bool ED_mask_layer_shape_auto_key_all(const bContext *C, Mask *mask, int frame)", category: "editor" },
    FunctionSpec { name: "ED_mask_layer_shape_auto_key_select", signature: "bool ED_mask_layer_shape_auto_key_select(const bContext *C, Mask *mask, int frame)", category: "selection" },
    FunctionSpec { name: "ED_masklayer_frames_looper", signature: "bool ED_masklayer_frames_looper(MaskLayer *mask_layer, Scene *scene, bool (*mask_layer_shape_cb)(MaskLayerShape *, Scene *))", category: "editor" },
    FunctionSpec { name: "ED_masklayer_make_cfra_list", signature: "void ED_masklayer_make_cfra_list(MaskLayer *mask_layer, ListBaseT<CfraElem> *elems, bool onlysel)", category: "editor" },
    FunctionSpec { name: "ED_masklayer_frame_select_check", signature: "bool ED_masklayer_frame_select_check(const MaskLayer *mask_layer)", category: "selection" },
    FunctionSpec { name: "ED_masklayer_frame_select_set", signature: "void ED_masklayer_frame_select_set(MaskLayer *mask_layer, eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "ED_masklayer_frames_select_box", signature: "void ED_masklayer_frames_select_box(MaskLayer *mask_layer, float min, float max, eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "ED_masklayer_frames_select_region", signature: "void ED_masklayer_frames_select_region(KeyframeEditData *ked, MaskLayer *mask_layer, eEditKeyframes_Validate tool, eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "ED_mask_select_frames", signature: "void ED_mask_select_frames(MaskLayer *mask_layer, eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "ED_mask_select_frame", signature: "void ED_mask_select_frame(MaskLayer *mask_layer, int selx, eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "ED_masklayer_frames_delete", signature: "bool ED_masklayer_frames_delete(Main *main, MaskLayer *mask_layer)", category: "editor" },
    FunctionSpec { name: "ED_masklayer_frames_duplicate", signature: "bool ED_masklayer_frames_duplicate(Main *main, MaskLayer *mask_layer)", category: "editor" },
    FunctionSpec { name: "ED_masklayer_snap_frames", signature: "void ED_masklayer_snap_frames(MaskLayer *mask_layer, Scene *scene, short mode)", category: "editor" },
    FunctionSpec { name: "free_gpcopybuf", signature: "void free_gpcopybuf()", category: "editor" },
    FunctionSpec { name: "copy_gpdata", signature: "void copy_gpdata()", category: "editor" },
    FunctionSpec { name: "paste_gpdata", signature: "void paste_gpdata()", category: "editor" },
    FunctionSpec { name: "mirror_masklayer_frames", signature: "void mirror_masklayer_frames(MaskLayer *mask_layer, short mode)", category: "editor" },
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
pub struct MaskPoint { pub co: [f32; 2], pub handle_left: [f32; 2], pub handle_right: [f32; 2],
    pub selected: bool, pub weight: f32 }
#[derive(Clone, Debug)]
pub struct MaskSpline { pub points: Vec<MaskPoint>, pub cyclic: bool, pub offset: f32 }
impl MaskSpline {
    pub fn selected_minmax(&self) -> Option<([f32; 2], [f32; 2])> {
        let sel: Vec<&MaskPoint> = self.points.iter().filter(|p| p.selected).collect();
        if sel.is_empty() { return None; }
        let mut min = sel[0].co; let mut max = sel[0].co;
        for p in sel { for i in 0..2 { min[i] = min[i].min(p.co[i]); max[i] = max[i].max(p.co[i]); } }
        Some((min, max))
    }
    pub fn center(&self) -> Option<[f32; 2]> {
        let (min, max) = self.selected_minmax()?;
        Some([(min[0] + max[0]) / 2.0, (min[1] + max[1]) / 2.0])
    }
    pub fn deselect_all(&mut self) { for p in &mut self.points { p.selected = false; } }
}
#[derive(Clone, Debug)]
pub struct MaskLayerState { pub name: String, pub splines: Vec<MaskSpline>, pub hidden: bool,
    pub alpha: f32, pub blend: i32, pub shapes: Vec<(i32, Vec<[f32; 2]>)> }
impl MaskLayerState {
    pub fn shape_auto_key(&mut self, frame: i32) {
        let points: Vec<[f32; 2]> = self.splines.iter()
            .flat_map(|s| s.points.iter().map(|p| p.co)).collect();
        if let Some(existing) = self.shapes.iter_mut().find(|(f, _)| *f == frame) {
            existing.1 = points;
        } else {
            self.shapes.push((frame, points));
            self.shapes.sort_by_key(|(f, _)| *f);
        }
    }
    pub fn shape_at(&self, frame: i32) -> Option<&Vec<[f32; 2]>> {
        self.shapes.iter().filter(|(f, _)| *f <= frame).max_by_key(|(f, _)| *f)
            .map(|(_, pts)| pts)
    }
}
pub fn mask_pixelspace_factor(width: i32, height: i32, aspect: f32) -> f32 {
    if width <= 0 || height <= 0 { return 1.0; }
    (width as f32 / height as f32) * aspect
}
pub fn mask_point_pos(co: [f32; 2], width: i32, height: i32) -> [f32; 2] {
    [co[0] * width as f32, co[1] * height as f32]
}
pub fn mask_point_pos_reverse(px: [f32; 2], width: i32, height: i32) -> [f32; 2] {
    [px[0] / width.max(1) as f32, px[1] / height.max(1) as f32]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_maskedit_poll").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
