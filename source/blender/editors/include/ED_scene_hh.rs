//! Scene editor API: scene add/delete, playback range, FPS averaging and compositor menus.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_scene.hh";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str = "written-partial: playback/FPS logic over stand-ins; scene datablock creation/deletion recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ReportList"),
    ("struct", "bContext"),
    ("struct", "wmWindow"),
    ("struct", "Strip"),
    ("struct", "SceneFPS_State"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_scene_add", signature: "Scene * ED_scene_add(Main *bmain, bContext *C, wmWindow *win, eSceneCopyMethod method)", category: "editor" },
    FunctionSpec { name: "ED_scene_sequencer_add", signature: "Scene * ED_scene_sequencer_add(Main *bmain, bContext *C, eSceneCopyMethod method)", category: "editor" },
    FunctionSpec { name: "ED_scene_delete", signature: "bool ED_scene_delete(bContext *C, Main *bmain, Scene *scene)", category: "editor" },
    FunctionSpec { name: "ED_scene_replace_active_for_deletion", signature: "bool ED_scene_replace_active_for_deletion(bContext &C, Main &bmain, Scene &scene, Scene *scene_new = nullptr)", category: "editor" },
    FunctionSpec { name: "ED_scene_change_update", signature: "void ED_scene_change_update(Main *bmain, Scene *scene, ViewLayer *layer)", category: "editor" },
    FunctionSpec { name: "ED_scene_view_layer_delete", signature: "bool ED_scene_view_layer_delete(Main *bmain, Scene *scene, ViewLayer *layer, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "ED_operatortypes_scene", signature: "void ED_operatortypes_scene()", category: "operator-registration" },
    FunctionSpec { name: "ED_scene_get_effective_playback_range", signature: "ScenePlaybackRange ED_scene_get_effective_playback_range(const bContext &C, const Scene *scene)", category: "editor" },
    FunctionSpec { name: "ED_scene_frame_clamp_for_playback", signature: "void ED_scene_frame_clamp_for_playback(const bContext &C, Scene *scene, bool is_playing_forward)", category: "editor" },
    FunctionSpec { name: "ED_scene_fps_average_accumulate", signature: "void ED_scene_fps_average_accumulate(Scene *scene, short fps_samples, double ltime)", category: "editor" },
    FunctionSpec { name: "ED_scene_fps_average_calc", signature: "bool ED_scene_fps_average_calc(const Scene *scene, SceneFPS_State *r_state)", category: "editor" },
    FunctionSpec { name: "ED_scene_fps_average_clear", signature: "void ED_scene_fps_average_clear(Scene *scene)", category: "editor" },
    FunctionSpec { name: "ED_operatortypes_scene_compositor", signature: "void ED_operatortypes_scene_compositor()", category: "operator-registration" },
    FunctionSpec { name: "ED_menutypes_scene_compositor", signature: "void ED_menutypes_scene_compositor()", category: "menu" },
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
pub struct SceneState { pub name: String, pub frame_current: i32, pub frame_start: i32,
    pub frame_end: i32, pub preview_start: i32, pub preview_end: i32,
    pub use_preview_range: bool, pub fps: f32, pub view_layers: Vec<String> }
impl SceneState {
    pub fn effective_playback_range(&self) -> (i32, i32) {
        if self.use_preview_range { (self.preview_start, self.preview_end) }
        else { (self.frame_start, self.frame_end) }
    }
    pub fn frame_clamp_for_playback(&mut self, playing_forward: bool) {
        let (start, end) = self.effective_playback_range();
        if playing_forward && self.frame_current > end { self.frame_current = start; }
        if !playing_forward && self.frame_current < start { self.frame_current = end; }
        self.frame_current = self.frame_current.clamp(start.min(end), start.max(end));
    }
    pub fn view_layer_delete(&mut self, name: &str) -> bool {
        if self.view_layers.len() <= 1 { return false; }
        if let Some(pos) = self.view_layers.iter().position(|v| v == name) {
            self.view_layers.remove(pos); true
        } else { false }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SceneFpsState { pub samples: usize, pub total_seconds: f64 }
impl SceneFpsState {
    pub fn accumulate(&mut self, frame_seconds: f64) {
        if frame_seconds > 0.0 { self.samples += 1; self.total_seconds += frame_seconds; }
    }
    pub fn average_calc(&self) -> Option<f64> {
        if self.samples == 0 || self.total_seconds == 0.0 { None }
        else { Some(self.samples as f64 / self.total_seconds) }
    }
    pub fn clear(&mut self) { *self = SceneFpsState::default(); }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneCopyMethod { New, FullCopy, LinkedCopy }
pub fn scene_add_plan(method: SceneCopyMethod, source: Option<&str>) -> Vec<HostAction> {
    match method {
        SceneCopyMethod::New => vec![HostAction::Notify("scene_add_new")],
        SceneCopyMethod::FullCopy => vec![HostAction::Notify("scene_add_full_copy")],
        SceneCopyMethod::LinkedCopy => vec![HostAction::Notify("scene_add_linked_copy")],
    }.into_iter().chain(source.map(|_| HostAction::TagUpdate("scene"))).collect()
}
pub fn scene_delete_allowed(scene_count: usize, is_active: bool) -> bool {
    scene_count > 1 && is_active
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_scene_add").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
