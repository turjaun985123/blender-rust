//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/space_outliner.cc`.
//!
//! Space type registration and lifecycle: init, regions, listeners, blend read/write state.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/space_outliner.cc";
pub const ORIGINAL_LINES: u32 = 737;
pub const STATUS: &str = "written-partial: region callbacks, message bus and blend-file IO modelled as state transitions";

/// DNA outliner filter flags (`eSpaceOutliner_Filter`).
pub const SO_FILTER_SEARCH: i32 = 1 << 0;
pub const SO_FILTER_NO_OBJECT: i32 = 1 << 2;
pub const SO_FILTER_NO_OB_CONTENT: i32 = 1 << 3;
pub const SO_FILTER_NO_CHILDREN: i32 = 1 << 4;
pub const SO_FILTER_NO_OB_MESH: i32 = 1 << 6;
pub const SO_FILTER_NO_OB_ARMATURE: i32 = 1 << 7;
pub const SO_FILTER_NO_OB_EMPTY: i32 = 1 << 8;
pub const SO_FILTER_NO_OB_LAMP: i32 = 1 << 9;
pub const SO_FILTER_NO_OB_CAMERA: i32 = 1 << 10;
pub const SO_FILTER_NO_OB_OTHERS: i32 = 1 << 11;
pub const SO_FILTER_NO_COLLECTION: i32 = 1 << 17;
pub const SO_FILTER_NO_VIEW_LAYERS: i32 = 1 << 18;
pub const SO_FILTER_ID_TYPE: i32 = 1 << 19;
pub const SO_FILTER_NO_OB_GREASE_PENCIL: i32 = 1 << 20;
pub const SO_FILTER_NO_OB_DATA: i32 = 1 << 21;
pub const SO_FILTER_NO_OB_ANIMATION: i32 = 1 << 22;
pub const SO_FILTER_NO_OB_CONSTRAINTS: i32 = 1 << 23;
pub const SO_FILTER_NO_OB_SHAPE_KEYS: i32 = 1 << 24;
pub const SO_FILTER_NO_OB_MATERIAL: i32 = 1 << 25;
pub const SO_FILTER_NO_OB_DEFGROUP: i32 = 1 << 26;
pub const SO_FILTER_NO_OB_MODIFIERS: i32 = 1 << 27;
pub const SO_FILTER_NO_ARMATURE_BONE_COLLECTION: i32 = 1 << 28;
pub const SO_FILTER_NO_GREASE_PENCIL_EFFECTS: i32 = 1 << 29;
pub const SO_FILTER_NO_POSE_BONES: i32 = 1 << 30;
/// DNA sort methods.
pub const SO_SORT_NONE: i16 = 0;
pub const SO_SORT_ALPHA: i16 = 1;
pub const SO_SORT_CUSTOM: i16 = 2;

/// Stand-in for a legacy outliner tree element: display name, tree-store
/// type, optional icon name, open/selected state and owned children.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeNode {
    pub name: String,
    pub element_type: i16,
    pub icon: Option<&'static str>,
    pub closed: bool,
    pub selected: bool,
    pub index: i64,
    pub children: Vec<TreeNode>,
}
impl TreeNode {
    pub fn new(name: impl Into<String>, element_type: i16) -> Self {
        Self { name: name.into(), element_type, icon: None, closed: false, selected: false, index: 0, children: Vec::new() }
    }
    pub fn with_icon(mut self, icon: &'static str) -> Self { self.icon = Some(icon); self }
    pub fn with_index(mut self, index: i64) -> Self { self.index = index; self }
    pub fn add(&mut self, child: TreeNode) { self.children.push(child); }
    /// Total nodes in this subtree, including self.
    pub fn count_recursive(&self) -> usize {
        1 + self.children.iter().map(|c| c.count_recursive()).sum::<usize>()
    }
    pub fn find_child(&self, name: &str) -> Option<&TreeNode> {
        self.children.iter().find(|c| c.name == name)
    }
    /// Slash-joined path of names from this node down to `target`, if present.
    pub fn path_to(&self, target: &str) -> Option<String> {
        if self.name == target { return Some(self.name.clone()); }
        for c in &self.children {
            if let Some(p) = c.path_to(target) { return Some(format!("{}/{}", self.name, p)); }
        }
        None
    }
}
/// Tree-store flag: element is collapsed.
pub const TSE_CLOSED: i16 = 1 << 0;
/// Tree-store flag: element is selected.
pub const TSE_SELECTED: i16 = 1 << 1;
/// Whether a tree-store type carries a real ID pointer (DNA rule).
pub fn tse_is_real_id(element_type: i16) -> bool {
    !matches!(element_type, 1 | 33 | 16 | 26 | 27 | 28 | 30 | 31 | 32 | 36 | 37 | 47)
}

/// Display modes (DNA `eSpaceOutliner_Mode`).
pub const SO_SCENES: i16 = 0;
pub const SO_LIBRARIES: i16 = 7;
pub const SO_SEQUENCE: i16 = 10;
pub const SO_DATA_API: i16 = 11;
pub const SO_ID_ORPHANS: i16 = 14;
pub const SO_VIEW_LAYER: i16 = 15;
pub const SO_OVERRIDES_LIBRARY: i16 = 16;
/// Store flags (DNA `eSpaceOutliner_StoreFlag`).
pub const SO_TREESTORE_CLEANUP: i16 = 1 << 0;
pub const SO_TREESTORE_REBUILD: i16 = 1 << 2;
/// Search flags (DNA).
pub const SO_FIND_CASE_SENSITIVE: i8 = 1 << 0;
pub const SO_FIND_COMPLETE: i8 = 1 << 1;
pub const SO_SEARCH_RECURSIVE: i8 = 1 << 2;
/// Space state mirroring the DNA fields that drive behaviour.
#[derive(Clone, Debug, PartialEq)]
pub struct SpaceOutliner {
    pub mode: i16,
    pub lib_override_view_mode: i16,
    pub storeflag: i16,
    pub search_flags: i8,
    pub search_string: String,
    pub filter: i32,
    pub filter_state: i8,
    pub filter_id_type: u16,
    pub show_restrict_flags: i8,
    pub sort_method: i16,
    pub treestore_len: usize,
    pub needs_rebuild: bool,
    pub needs_redraw: bool,
}
impl Default for SpaceOutliner {
    fn default() -> Self {
        Self { mode: SO_SCENES, lib_override_view_mode: 0, storeflag: 0, search_flags: 0,
               search_string: String::new(), filter: 0, filter_state: 0, filter_id_type: 0,
               show_restrict_flags: 0, sort_method: SO_SORT_CUSTOM, treestore_len: 0,
               needs_rebuild: true, needs_redraw: true }
    }
}
impl SpaceOutliner {
    pub fn new() -> Self { Self::default() }
    /// Changing mode invalidates the tree.
    pub fn set_mode(&mut self, mode: i16) {
        if self.mode != mode { self.mode = mode; self.tag_rebuild(); }
    }
    pub fn tag_rebuild(&mut self) {
        self.storeflag |= SO_TREESTORE_REBUILD;
        self.needs_rebuild = true;
        self.needs_redraw = true;
    }
    pub fn tag_cleanup(&mut self) { self.storeflag |= SO_TREESTORE_CLEANUP; }
    /// After a rebuild the store flags clear and redraw is consumed.
    pub fn finish_rebuild(&mut self, treestore_len: usize) {
        self.treestore_len = treestore_len;
        self.storeflag = 0;
        self.needs_rebuild = false;
        self.needs_redraw = false;
    }
    /// Listener reaction: data changes rebuild, selection changes only
    /// redraw unless the state filter depends on selection.
    pub fn on_listener_event(&mut self, data_changed: bool, selection_changed: bool) {
        if data_changed { self.tag_rebuild(); }
        else if selection_changed {
            if matches!(self.filter_state, 3 | 4) { self.tag_rebuild(); }
            else { self.needs_redraw = true; }
        }
    }
    /// ID remap: rename stored references; returns whether anything moved.
    pub fn id_remap(&mut self, old: &str, new: &str) -> bool {
        if self.search_string == old { self.search_string = new.to_string(); true } else { false }
    }
    /// Blend write snapshot: the persisted fields as key/value pairs.
    pub fn blend_write(&self) -> Vec<(&'static str, i64)> {
        vec![("outlinevis", self.mode as i64),
             ("lib_override_view_mode", self.lib_override_view_mode as i64),
             ("filter", self.filter as i64),
             ("sort_method", self.sort_method as i64)]
    }
    /// Blend read: restore persisted fields, tree starts dirty.
    pub fn blend_read(&mut self, values: &[(&str, i64)]) {
        for (k, v) in values {
            match *k {
                "outlinevis" => self.mode = *v as i16,
                "lib_override_view_mode" => self.lib_override_view_mode = *v as i16,
                "filter" => self.filter = *v as i32,
                "sort_method" => self.sort_method = *v as i16,
                _ => {}
            }
        }
        self.tag_rebuild();
    }
}
/// Space-type registration record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceTypeOutliner {
    pub name: &'static str,
    pub icon: &'static str,
    pub has_header_region: bool,
    pub has_main_region: bool,
}
pub fn ed_spacetype_outliner() -> SpaceTypeOutliner {
    SpaceTypeOutliner { name: "Outliner", icon: "ICON_OUTLINER", has_header_region: true, has_main_region: true }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_mode_change() {
        let mut so = SpaceOutliner::new();
        assert_eq!(so.mode, SO_SCENES);
        assert_eq!(so.sort_method, SO_SORT_CUSTOM);
        so.finish_rebuild(10);
        assert!(!so.needs_rebuild);
        so.set_mode(SO_VIEW_LAYER);
        assert!(so.needs_rebuild);
        assert_eq!(ed_spacetype_outliner().name, "Outliner");
    }
    #[test]
    fn blend_round_trip() {
        let mut so = SpaceOutliner::new();
        so.set_mode(SO_LIBRARIES);
        let saved = so.blend_write();
        let mut restored = SpaceOutliner::new();
        restored.blend_read(&saved);
        assert_eq!(restored.mode, SO_LIBRARIES);
        assert!(restored.needs_rebuild);
    }
    #[test]
    fn listener_rules() {
        let mut so = SpaceOutliner::new();
        so.finish_rebuild(0);
        so.on_listener_event(false, true);
        assert!(!so.needs_rebuild && so.needs_redraw);
        so.filter_state = 3;
        so.on_listener_event(false, true);
        assert!(so.needs_rebuild);
    }
}
