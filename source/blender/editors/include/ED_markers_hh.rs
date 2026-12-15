//! Timeline markers: lookup, selection, min/max and marker operators.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_markers.hh";
pub const ORIGINAL_LINES: u32 = 146;
pub const STATUS: &str = "written-partial: marker lookup/selection logic over stand-ins; region drawing recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ID"),
    ("struct", "Main"),
    ("struct", "Scene"),
    ("struct", "ScrArea"),
    ("struct", "TimeMarker"),
    ("struct", "bAnimContext"),
    ("struct", "bContext"),
    ("struct", "wmKeyConfig"),
    ("struct", "ARegion"),
    ("struct", "ViewLayer"),
    ("struct", "CfraElem"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_markers_draw", signature: "void ED_markers_draw(const bContext *C, int flag)", category: "draw" },
    FunctionSpec { name: "ED_scene_markers_get", signature: "ListBaseT<TimeMarker> * ED_scene_markers_get(const bContext *C, Scene *scene)", category: "editor" },
    FunctionSpec { name: "ED_markers_get_owner_id", signature: "ID * ED_markers_get_owner_id(const bContext *C, Scene *scene)", category: "editor" },
    FunctionSpec { name: "ED_context_get_markers", signature: "ListBaseT<TimeMarker> * ED_context_get_markers(const bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_sequencer_context_get_markers", signature: "ListBaseT<TimeMarker> * ED_sequencer_context_get_markers(const bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_scene_markers_get_from_area", signature: "ListBaseT<TimeMarker> * ED_scene_markers_get_from_area(const Main &bmain, Scene *scene, ViewLayer *view_layer, const ScrArea *area)", category: "editor" },
    FunctionSpec { name: "ED_markers_post_apply_transform", signature: "int ED_markers_post_apply_transform(ListBaseT<TimeMarker> *markers, Scene *scene, int mode, float value, char side)", category: "editor" },
    FunctionSpec { name: "ED_markers_find_nearest_marker", signature: "TimeMarker * ED_markers_find_nearest_marker(ListBaseT<TimeMarker> *markers, float frame)", category: "editor" },
    FunctionSpec { name: "ED_markers_find_nearest_marker_time", signature: "int ED_markers_find_nearest_marker_time(ListBaseT<TimeMarker> *markers, float x)", category: "editor" },
    FunctionSpec { name: "ED_markers_get_minmax", signature: "void ED_markers_get_minmax(ListBaseT<TimeMarker> *markers, short sel, float *r_first, float *r_last)", category: "editor" },
    FunctionSpec { name: "ED_markers_make_cfra_list", signature: "void ED_markers_make_cfra_list(ListBaseT<TimeMarker> *markers, ListBaseT<CfraElem> *lb, bool only_selected)", category: "editor" },
    FunctionSpec { name: "ED_markers_select_all", signature: "void ED_markers_select_all(ListBaseT<TimeMarker> *markers, int action)", category: "selection" },
    FunctionSpec { name: "ED_markers_get_first_selected", signature: "TimeMarker * ED_markers_get_first_selected(ListBaseT<TimeMarker> *markers)", category: "selection" },
    FunctionSpec { name: "ED_markers_region_visible", signature: "bool ED_markers_region_visible(const ScrArea *area, const ARegion *region)", category: "editor" },
    FunctionSpec { name: "ED_operatortypes_marker", signature: "void ED_operatortypes_marker()", category: "operator-registration" },
    FunctionSpec { name: "ED_keymap_marker", signature: "void ED_keymap_marker(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "debug_markers_print_list", signature: "void debug_markers_print_list(ListBaseT<TimeMarker> *markers)", category: "editor" },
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
pub struct TimeMarker { pub name: String, pub frame: i32, pub selected: bool,
    pub camera: Option<String> }
#[derive(Clone, Debug, Default)]
pub struct MarkerList { pub markers: Vec<TimeMarker> }
impl MarkerList {
    pub fn sorted(&self) -> Vec<&TimeMarker> {
        let mut out: Vec<&TimeMarker> = self.markers.iter().collect();
        out.sort_by_key(|m| m.frame); out
    }
    pub fn find_nearest(&self, frame: i32) -> Option<&TimeMarker> {
        self.markers.iter().min_by_key(|m| (m.frame - frame).abs())
    }
    pub fn minmax(&self, selected_only: bool) -> Option<(i32, i32)> {
        let frames: Vec<i32> = self.markers.iter()
            .filter(|m| !selected_only || m.selected).map(|m| m.frame).collect();
        Some((*frames.iter().min()?, *frames.iter().max()?))
    }
    pub fn select_all(&mut self, action: i32) {
        for m in &mut self.markers {
            m.selected = match action { 0 => false, 1 => true, _ => !m.selected };
        }
    }
    pub fn first_selected(&self) -> Option<&TimeMarker> {
        self.markers.iter().filter(|m| m.selected).min_by_key(|m| m.frame)
    }
    pub fn make_cfra_list(&self, selected_only: bool) -> Vec<i32> {
        let mut frames: Vec<i32> = self.markers.iter()
            .filter(|m| !selected_only || m.selected).map(|m| m.frame).collect();
        frames.sort_unstable(); frames.dedup(); frames
    }
    /// Shift selected markers after a transform, keeping order stable.
    pub fn post_apply_transform(&mut self, delta: i32) {
        for m in &mut self.markers { if m.selected { m.frame += delta; } }
        self.markers.sort_by_key(|m| m.frame);
    }
    pub fn camera_at(&self, frame: i32) -> Option<&str> {
        self.markers.iter().filter(|m| m.frame <= frame && m.camera.is_some())
            .max_by_key(|m| m.frame).and_then(|m| m.camera.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_markers_draw").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
