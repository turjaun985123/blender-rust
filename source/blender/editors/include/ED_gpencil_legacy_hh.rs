//! Legacy Grease Pencil / annotation editor API: layers, frames, strokes and drawing.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_gpencil_legacy.hh";
pub const ORIGINAL_LINES: u32 = 248;
pub const STATUS: &str = "written-partial: layer/frame selection logic over stand-ins; stroke storage and drawing recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "Depsgraph"),
    ("struct", "SnapObjectContext"),
    ("struct", "ID"),
    ("struct", "PointerRNA"),
    ("struct", "Brush"),
    ("struct", "CfraElem"),
    ("struct", "GP_SpaceConversion"),
    ("struct", "bGPDframe"),
    ("struct", "bGPDlayer"),
    ("struct", "bGPDspoint"),
    ("struct", "bGPDstroke"),
    ("struct", "bGPdata"),
    ("struct", "tGPspoint"),
    ("struct", "ARegion"),
    ("struct", "Main"),
    ("struct", "RegionView3D"),
    ("struct", "ReportList"),
    ("struct", "Scene"),
    ("struct", "ScrArea"),
    ("struct", "ToolSettings"),
    ("struct", "View3D"),
    ("struct", "bContext"),
    ("struct", "Material"),
    ("struct", "Object"),
    ("struct", "KeyframeEditData"),
    ("struct", "bAnimContext"),
    ("struct", "wmKeyConfig"),
    ("struct", "wmOperator"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_annotation_data_get_active", signature: "bGPdata * ED_annotation_data_get_active(const bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_annotation_data_get_pointers", signature: "bGPdata ** ED_annotation_data_get_pointers(const bContext *C, PointerRNA *r_ptr)", category: "editor" },
    FunctionSpec { name: "ED_annotation_data_get_pointers_direct", signature: "bGPdata ** ED_annotation_data_get_pointers_direct(ID *screen_id, ScrArea *area, Scene *scene, PointerRNA *r_ptr)", category: "editor" },
    FunctionSpec { name: "ED_annotation_data_get_active_direct", signature: "bGPdata * ED_annotation_data_get_active_direct(ID *screen_id, ScrArea *area, Scene *scene)", category: "editor" },
    FunctionSpec { name: "ED_gpencil_stroke_can_use_direct", signature: "bool ED_gpencil_stroke_can_use_direct(const ScrArea *area, const bGPDstroke *gps)", category: "editor" },
    FunctionSpec { name: "ED_keymap_gpencil_legacy", signature: "void ED_keymap_gpencil_legacy(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "ED_operatortypes_gpencil_legacy", signature: "void ED_operatortypes_gpencil_legacy()", category: "operator-registration" },
    FunctionSpec { name: "ED_annotation_draw_2dimage", signature: "void ED_annotation_draw_2dimage(const bContext *C)", category: "draw" },
    FunctionSpec { name: "ED_annotation_draw_view2d", signature: "void ED_annotation_draw_view2d(const bContext *C, bool onlyv2d)", category: "draw" },
    FunctionSpec { name: "ED_annotation_draw_view3d", signature: "void ED_annotation_draw_view3d(Scene *scene, Depsgraph *depsgraph, View3D *v3d, ARegion *region, bool only3d)", category: "draw" },
    FunctionSpec { name: "ED_annotation_draw_ex", signature: "void ED_annotation_draw_ex(Scene *scene, bGPdata *gpd, int winx, int winy, int cfra, char spacetype)", category: "draw" },
    FunctionSpec { name: "ED_gpencil_layer_frames_looper", signature: "bool ED_gpencil_layer_frames_looper(bGPDlayer *gpl, Scene *scene, bool (*gpf_cb)(bGPDframe *, Scene *))", category: "editor" },
    FunctionSpec { name: "ED_gpencil_layer_make_cfra_list", signature: "void ED_gpencil_layer_make_cfra_list(bGPDlayer *gpl, ListBaseT<CfraElem> *elems, bool onlysel)", category: "editor" },
    FunctionSpec { name: "ED_gpencil_layer_frame_select_check", signature: "bool ED_gpencil_layer_frame_select_check(const bGPDlayer *gpl)", category: "selection" },
    FunctionSpec { name: "ED_gpencil_layer_frame_select_set", signature: "void ED_gpencil_layer_frame_select_set(bGPDlayer *gpl, eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "ED_gpencil_layer_frames_select_box", signature: "void ED_gpencil_layer_frames_select_box(bGPDlayer *gpl, float min, float max, eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "ED_gpencil_layer_frames_select_region", signature: "void ED_gpencil_layer_frames_select_region(KeyframeEditData *ked, bGPDlayer *gpl, eEditKeyframes_Validate tool, eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "ED_gpencil_select_frames", signature: "void ED_gpencil_select_frames(bGPDlayer *gpl, eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "ED_gpencil_select_frame", signature: "void ED_gpencil_select_frame(bGPDlayer *gpl, int selx, eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "ED_gpencil_set_active_channel", signature: "void ED_gpencil_set_active_channel(bGPdata *gpd, bGPDlayer *gpl)", category: "editor" },
    FunctionSpec { name: "ED_gpencil_layer_frames_delete", signature: "bool ED_gpencil_layer_frames_delete(bGPDlayer *gpl)", category: "editor" },
    FunctionSpec { name: "ED_gpencil_layer_frames_duplicate", signature: "void ED_gpencil_layer_frames_duplicate(bGPDlayer *gpl)", category: "editor" },
    FunctionSpec { name: "ED_gpencil_layer_frames_keytype_set", signature: "void ED_gpencil_layer_frames_keytype_set(bGPDlayer *gpl, short type)", category: "editor" },
    FunctionSpec { name: "ED_gpencil_layer_snap_frames", signature: "void ED_gpencil_layer_snap_frames(bGPDlayer *gpl, Scene *scene, short mode)", category: "editor" },
    FunctionSpec { name: "ED_gpencil_layer_mirror_frames", signature: "void ED_gpencil_layer_mirror_frames(bGPDlayer *gpl, Scene *scene, short mode)", category: "editor" },
    FunctionSpec { name: "ED_gpencil_anim_copybuf_free", signature: "void ED_gpencil_anim_copybuf_free()", category: "editor" },
    FunctionSpec { name: "ED_gpencil_anim_copybuf_copy", signature: "bool ED_gpencil_anim_copybuf_copy(bAnimContext *ac)", category: "editor" },
    FunctionSpec { name: "ED_gpencil_anim_copybuf_paste", signature: "bool ED_gpencil_anim_copybuf_paste(bAnimContext *ac, short offset_mode)", category: "editor" },
    FunctionSpec { name: "ED_gpencil_sbuffer_ensure", signature: "tGPspoint * ED_gpencil_sbuffer_ensure(tGPspoint *buffer_array, int *buffer_size, int *buffer_used, bool clear)", category: "editor" },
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
pub struct GpFrame { pub frame: i32, pub selected: bool, pub stroke_count: usize }
#[derive(Clone, Debug)]
pub struct GpLayer { pub name: String, pub frames: Vec<GpFrame>, pub hidden: bool,
    pub locked: bool, pub opacity: f32 }
impl GpLayer {
    pub fn frame_at(&self, frame: i32) -> Option<&GpFrame> {
        self.frames.iter().filter(|f| f.frame <= frame).max_by_key(|f| f.frame)
    }
    pub fn make_cfra_list(&self, selected_only: bool) -> Vec<i32> {
        let mut frames: Vec<i32> = self.frames.iter()
            .filter(|f| !selected_only || f.selected).map(|f| f.frame).collect();
        frames.sort_unstable(); frames.dedup(); frames
    }
    pub fn select_box(&mut self, min: i32, max: i32, action: i32) -> usize {
        let mut changed = 0;
        for f in &mut self.frames {
            if f.frame >= min && f.frame <= max {
                let new = match action { 0 => false, 1 => true, _ => !f.selected };
                if new != f.selected { f.selected = new; changed += 1; }
            }
        }
        changed
    }
    pub fn editable(&self) -> bool { !self.hidden && !self.locked }
}
#[derive(Clone, Debug, Default)]
pub struct AnnotationData { pub layers: Vec<GpLayer>, pub active: usize }
impl AnnotationData {
    pub fn active_layer(&self) -> Option<&GpLayer> { self.layers.get(self.active) }
    pub fn stroke_can_use_direct(&self) -> bool {
        self.active_layer().map(|l| l.editable()).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_annotation_data_get_active").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
