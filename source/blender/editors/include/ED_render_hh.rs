//! Render/preview editor API: preview jobs, engine changes and preview database.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_render.hh";
pub const ORIGINAL_LINES: u32 = 167;
pub const STATUS: &str = "written-partial: preview job/database logic over stand-ins; render engine execution recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ePreviewRenderMethod {
    PR_BUTS_RENDER = 0,
    PR_ICON_RENDER = 1,
    PR_ICON_DEFERRED = 2,
}
impl ePreviewRenderMethod {
    pub const ALL: &[ePreviewRenderMethod] = &[
        ePreviewRenderMethod::PR_BUTS_RENDER,
        ePreviewRenderMethod::PR_ICON_RENDER,
        ePreviewRenderMethod::PR_ICON_DEFERRED,
    ];
    pub fn name(self) -> &'static str { match self {
        ePreviewRenderMethod::PR_BUTS_RENDER => "PR_BUTS_RENDER",
        ePreviewRenderMethod::PR_ICON_RENDER => "PR_ICON_RENDER",
        ePreviewRenderMethod::PR_ICON_DEFERRED => "PR_ICON_DEFERRED",
    } }
    pub fn from_name(name: &str) -> Option<ePreviewRenderMethod> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "DEGEditorUpdateContext"),
    ("struct", "Depsgraph"),
    ("struct", "ID"),
    ("struct", "MTex"),
    ("struct", "Main"),
    ("struct", "Render"),
    ("struct", "Scene"),
    ("struct", "ScrArea"),
    ("struct", "bContext"),
    ("struct", "bScreen"),
    ("struct", "PreviewImage"),
    ("struct", "uiPreview"),
    ("struct", "ViewLayer"),
    ("struct", "World"),
    ("struct", "wmWindow"),
    ("struct", "wmWindowManager"),
    ("class", "StringRef"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_operatortypes_render", signature: "void ED_operatortypes_render()", category: "operator-registration" },
    FunctionSpec { name: "ED_render_engine_changed", signature: "void ED_render_engine_changed(Main *bmain, bool update_scene_data)", category: "editor" },
    FunctionSpec { name: "ED_render_engine_area_exit", signature: "void ED_render_engine_area_exit(Main *bmain, ScrArea *area)", category: "editor" },
    FunctionSpec { name: "ED_render_view_layer_changed", signature: "void ED_render_view_layer_changed(Main *bmain, bScreen *screen)", category: "editor" },
    FunctionSpec { name: "ED_render_id_flush_update", signature: "void ED_render_id_flush_update(const DEGEditorUpdateContext *update_ctx, ID *id)", category: "editor" },
    FunctionSpec { name: "ED_render_scene_update", signature: "void ED_render_scene_update(const DEGEditorUpdateContext *update_ctx, bool updated)", category: "editor" },
    FunctionSpec { name: "ED_render_view3d_update", signature: "void ED_render_view3d_update(Depsgraph *depsgraph, wmWindow *window, ScrArea *area, bool updated)", category: "editor" },
    FunctionSpec { name: "ED_render_view3d_auto_pause", signature: "void ED_render_view3d_auto_pause(Main *bmain, bool pause)", category: "editor" },
    FunctionSpec { name: "ED_render_view3d_pause_notify", signature: "void ED_render_view3d_pause_notify(Main *bmain)", category: "editor" },
    FunctionSpec { name: "ED_render_job_get_scene", signature: "Scene * ED_render_job_get_scene(const bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_render_job_get_current_scene", signature: "Scene * ED_render_job_get_current_scene(const bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_check_engine_supports_preview", signature: "bool ED_check_engine_supports_preview(const Scene *scene)", category: "editor" },
    FunctionSpec { name: "ED_preview_collection_name", signature: "const char * ED_preview_collection_name(ePreviewType pr_type)", category: "editor" },
    FunctionSpec { name: "ED_preview_ensure_dbase", signature: "void ED_preview_ensure_dbase(bool with_gpencil)", category: "editor" },
    FunctionSpec { name: "ED_preview_free_dbase", signature: "void ED_preview_free_dbase()", category: "editor" },
    FunctionSpec { name: "ED_preview_use_image_size", signature: "bool ED_preview_use_image_size(const PreviewImage *preview, eIconSizes size)", category: "editor" },
    FunctionSpec { name: "ED_preview_id_render_is_supported", signature: "bool ED_preview_id_render_is_supported(const ID *id, const char **r_disabled_hint = nullptr)", category: "editor" },
    FunctionSpec { name: "ED_preview_set_visibility", signature: "void ED_preview_set_visibility(Main *pr_main, Scene *scene, ViewLayer *view_layer, ePreviewType pr_type, ePreviewRenderMethod pr_method)", category: "editor" },
    FunctionSpec { name: "ED_preview_prepare_world", signature: "World * ED_preview_prepare_world(Main *pr_main, const Scene *scene, const World *world, ID_Type id_type, ePreviewRenderMethod pr_method)", category: "editor" },
    FunctionSpec { name: "ED_preview_prepare_world_simple", signature: "World * ED_preview_prepare_world_simple(Main *bmain)", category: "editor" },
    FunctionSpec { name: "ED_preview_world_simple_set_rgb", signature: "void ED_preview_world_simple_set_rgb(World *world, const float color[4])", category: "editor" },
    FunctionSpec { name: "ED_preview_shader_job", signature: "void ED_preview_shader_job(const bContext *C, const void *owner, ID *id, ID *parent, MTex *slot, int sizex, int sizey, ePreviewRenderMethod method)", category: "editor" },
    FunctionSpec { name: "ED_preview_icon_render", signature: "void ED_preview_icon_render(const bContext *C, Scene *scene, PreviewImage *prv_img, ID *id, enum eIconSizes icon_size)", category: "editor" },
    FunctionSpec { name: "ED_preview_icon_job", signature: "void ED_preview_icon_job(const bContext *C, PreviewImage *prv_img, ID *id, enum eIconSizes icon_size, bool delay)", category: "editor" },
    FunctionSpec { name: "ED_preview_restart_work", signature: "void ED_preview_restart_work(const bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_preview_kill_jobs", signature: "void ED_preview_kill_jobs(wmWindowManager *wm, Main *bmain)", category: "editor" },
    FunctionSpec { name: "ED_preview_kill_jobs_for_undo", signature: "void ED_preview_kill_jobs_for_undo(wmWindowManager *wm, Main *bmain)", category: "undo" },
    FunctionSpec { name: "ED_preview_kill_jobs_for_id", signature: "void ED_preview_kill_jobs_for_id(wmWindowManager *wm, const ID *id)", category: "editor" },
    FunctionSpec { name: "ED_preview_online_download_requested", signature: "void ED_preview_online_download_requested(StringRef preview_full_filepath)", category: "editor" },
    FunctionSpec { name: "ED_preview_online_download_finished", signature: "void ED_preview_online_download_finished(wmWindowManager *wm, StringRef preview_full_filepath)", category: "editor" },
    FunctionSpec { name: "ED_preview_draw", signature: "void ED_preview_draw(const bContext *C, void *idp, void *parentp, void *slotp, uiPreview *ui_preview, rcti *rect)", category: "draw" },
    FunctionSpec { name: "ED_previews_tag_dirty_by_id", signature: "void ED_previews_tag_dirty_by_id(const Main &bmain, const ID &id)", category: "editor" },
    FunctionSpec { name: "ED_render_clear_mtex_copybuf", signature: "void ED_render_clear_mtex_copybuf()", category: "editor" },
    FunctionSpec { name: "ED_render_internal_init", signature: "void ED_render_internal_init()", category: "editor" },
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
pub struct PreviewEntry { pub id_name: String, pub id_type: String, pub dirty: bool,
    pub method: ePreviewRenderMethod, pub width: i32, pub height: i32 }
#[derive(Clone, Debug, Default)]
pub struct PreviewDatabase { pub entries: Vec<PreviewEntry>, pub with_gpencil: bool }
impl PreviewDatabase {
    pub fn ensure(&mut self, with_gpencil: bool) { self.with_gpencil = with_gpencil; }
    pub fn free(&mut self) { self.entries.clear(); }
    pub fn tag_dirty(&mut self, id_name: &str) -> bool {
        if let Some(e) = self.entries.iter_mut().find(|e| e.id_name == id_name) {
            e.dirty = true; true
        } else { false }
    }
    pub fn kill_jobs_for_id(&mut self, id_name: &str) -> usize {
        let before = self.entries.len();
        self.entries.retain(|e| e.id_name != id_name || !e.dirty);
        before - self.entries.len()
    }
    pub fn restart_work(&mut self) -> Vec<String> {
        self.entries.iter().filter(|e| e.dirty).map(|e| e.id_name.clone()).collect()
    }
}
pub fn preview_collection_name(pr_type: i32) -> &'static str {
    match pr_type { 0 => "preview_scenes", 1 => "preview_objects", 2 => "preview_materials",
        3 => "preview_textures", 4 => "preview_worlds", 5 => "preview_lights",
        _ => "preview_misc" }
}
pub fn preview_use_image_size(width: i32, height: i32, requested: i32) -> bool {
    width >= requested && height >= requested
}
pub fn preview_id_render_supported(id_type: &str) -> (bool, Option<&'static str>) {
    match id_type {
        "MA" | "TE" | "WO" | "LA" | "OB" | "SC" => (true, None),
        _ => (false, Some("Preview rendering not supported for this datablock type")),
    }
}
pub fn check_engine_supports_preview(engine: &str) -> bool {
    matches!(engine, "CYCLES" | "BLENDER_EEVEE_NEXT" | "BLENDER_WORKBENCH")
}
#[derive(Clone, Copy, Debug, Default)]
pub struct RenderPauseState { pub paused: bool, pub auto_pause: bool }
impl RenderPauseState {
    pub fn view3d_auto_pause(&mut self, rendering: bool) {
        if self.auto_pause { self.paused = rendering; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_operatortypes_render").is_some());
        assert!(find_function("__missing__").is_none());
        assert_eq!(ePreviewRenderMethod::ALL.len(), 3);
        for v in ePreviewRenderMethod::ALL { assert_eq!(ePreviewRenderMethod::from_name(v.name()), Some(*v)); }
        let _ = registration_actions();
    }
}
