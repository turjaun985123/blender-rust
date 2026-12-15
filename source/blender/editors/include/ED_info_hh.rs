//! Info/status-bar statistics strings and viewport stats drawing.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_info.hh";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written-partial: statistics string logic over stand-ins; font drawing recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "BLFDrawParams"),
    ("struct", "BLFStyle"),
    ("struct", "Main"),
    ("struct", "Scene"),
    ("struct", "View3D"),
    ("struct", "ViewLayer"),
    ("struct", "wmWindowManager"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_info_stats_clear", signature: "void ED_info_stats_clear(wmWindowManager *wm, ViewLayer *view_layer)", category: "editor" },
    FunctionSpec { name: "ED_info_statusbar_string_ex", signature: "const char * ED_info_statusbar_string_ex(Main *bmain, Scene *scene, ViewLayer *view_layer, const char statusbar_flag)", category: "editor" },
    FunctionSpec { name: "ED_info_statusbar_string", signature: "const char * ED_info_statusbar_string(Main *bmain, Scene *scene, ViewLayer *view_layer)", category: "editor" },
    FunctionSpec { name: "ED_info_statistics_string", signature: "const char * ED_info_statistics_string(Main *bmain, Scene *scene, ViewLayer *view_layer)", category: "editor" },
    FunctionSpec { name: "ED_view3d_local_stats_free", signature: "void ED_view3d_local_stats_free(View3D *v3d)", category: "editor" },
    FunctionSpec { name: "ED_info_draw_stats", signature: "void ED_info_draw_stats(Main *bmain, Scene *scene, ViewLayer *view_layer, View3D *v3d_local, const BLFStyle &font_style, const BLFDrawParams &params, int x, int *y, int height)", category: "draw" },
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

#[derive(Clone, Copy, Debug, Default)]
pub struct SceneStats { pub objects: usize, pub selected_objects: usize, pub vertices: usize,
    pub faces: usize, pub triangles: usize, pub bones: usize }
impl SceneStats {
    pub fn statistics_string(&self) -> String {
        format!("Objects {}/{} | Verts {} | Faces {} | Tris {}",
            self.selected_objects, self.objects, self.vertices, self.faces, self.triangles)
    }
    pub fn statusbar_string(&self, scene_name: &str, frame: i32, show_stats: bool) -> String {
        if show_stats {
            format!("{scene_name} | Frame {frame} | {}", self.statistics_string())
        } else { format!("{scene_name} | Frame {frame}") }
    }
    pub fn add(&mut self, other: &SceneStats) {
        self.objects += other.objects; self.selected_objects += other.selected_objects;
        self.vertices += other.vertices; self.faces += other.faces;
        self.triangles += other.triangles; self.bones += other.bones;
    }
    pub fn clear(&mut self) { *self = SceneStats::default(); }
}
pub fn format_count(n: usize) -> String {
    if n >= 1_000_000 { format!("{:.1}M", n as f64 / 1e6) }
    else if n >= 10_000 { format!("{:.1}K", n as f64 / 1e3) }
    else { n.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_info_stats_clear").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
