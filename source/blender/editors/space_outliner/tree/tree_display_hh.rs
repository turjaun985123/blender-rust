//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/tree_display.hh`.
//!
//! Abstract tree display interface, source data, add parameters and the eight display-mode declarations.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_display.hh";
pub const ORIGINAL_LINES: u32 = 440;
pub const STATUS: &str = "written-partial: template add_element identity derivation modelled with explicit owner/persistent fields";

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

/// Outliner display modes (DNA `eSpaceOutliner_Mode` values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum OutlinerMode {
    Scenes = 0, Libraries = 7, Sequence = 10, DataApi = 11,
    IdOrphans = 14, ViewLayer = 15, OverridesLibrary = 16,
}
/// Library-override sub-view (DNA values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum LibOverrideViewMode { Properties = 0, Hierarchies = 1 }
/// Which concrete display a mode selects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayKind {
    Scenes, Libraries, Sequencer, DataApi, IdOrphans,
    OverrideProperties, OverrideHierarchies, ViewLayer,
}
pub fn display_kind_for_mode(mode: OutlinerMode, override_view: LibOverrideViewMode) -> DisplayKind {
    match mode {
        OutlinerMode::Scenes => DisplayKind::Scenes,
        OutlinerMode::Libraries => DisplayKind::Libraries,
        OutlinerMode::Sequence => DisplayKind::Sequencer,
        OutlinerMode::DataApi => DisplayKind::DataApi,
        OutlinerMode::IdOrphans => DisplayKind::IdOrphans,
        OutlinerMode::ViewLayer => DisplayKind::ViewLayer,
        OutlinerMode::OverridesLibrary => match override_view {
            LibOverrideViewMode::Properties => DisplayKind::OverrideProperties,
            LibOverrideViewMode::Hierarchies => DisplayKind::OverrideHierarchies,
        },
    }
}
/// Context data a display builds from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeSourceData {
    pub scene_name: String,
    pub view_layer_name: String,
    pub workspace_name: String,
    pub id_names: Vec<String>,
}
/// Parameters for adding an element (index, owner, expansion, identity).
#[derive(Clone, Debug, PartialEq)]
pub struct TreeElementAddParams {
    pub index: i64,
    pub owner_name: Option<String>,
    pub expand: bool,
    pub persistent_id: Option<u64>,
    pub allow_null_identity: bool,
}
impl Default for TreeElementAddParams {
    fn default() -> Self {
        Self { index: 0, owner_name: None, expand: true, persistent_id: None, allow_null_identity: false }
    }
}
impl TreeElementAddParams {
    /// Identity must come from owner, persistent pointer, or an explicit
    /// opt-out for label-like elements.
    pub fn identity_ok(&self) -> bool {
        self.owner_name.is_some() || self.persistent_id.is_some() || self.allow_null_identity
    }
}
/// Interface implemented by each display mode.
pub trait AbstractTreeDisplay {
    fn build_tree(&self, source: &TreeSourceData) -> Vec<TreeNode>;
    fn supports_mode_column(&self) -> bool { false }
    fn is_lazy_built(&self) -> bool { false }
}
macro_rules! display_decl {
    ($name:ident, $mode_col:expr, $lazy:expr) => {
        #[derive(Clone, Debug, Default)]
        pub struct $name { pub filter_group: Option<String> }
        impl AbstractTreeDisplay for $name {
            fn build_tree(&self, source: &TreeSourceData) -> Vec<TreeNode> {
                source.id_names.iter().map(|n| TreeNode::new(n.clone(), 0)).collect()
            }
            fn supports_mode_column(&self) -> bool { $mode_col }
            fn is_lazy_built(&self) -> bool { $lazy }
        }
    };
}
display_decl!(TreeDisplayViewLayer, true, false);
display_decl!(TreeDisplayLibraries, false, false);
display_decl!(TreeDisplayOverrideLibraryProperties, false, false);
display_decl!(TreeDisplayOverrideLibraryHierarchies, false, true);
display_decl!(TreeDisplaySequencer, false, false);
display_decl!(TreeDisplayIDOrphans, false, false);
display_decl!(TreeDisplayScenes, true, false);
display_decl!(TreeDisplayDataAPI, false, true);
/// Sequencer duplicate-strip decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripAddOp { Noop = 0, Add = 1, None = 2 }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mode_dispatch() {
        assert_eq!(display_kind_for_mode(OutlinerMode::Scenes, LibOverrideViewMode::Properties), DisplayKind::Scenes);
        assert_eq!(display_kind_for_mode(OutlinerMode::OverridesLibrary, LibOverrideViewMode::Hierarchies), DisplayKind::OverrideHierarchies);
        assert_eq!(OutlinerMode::ViewLayer as i16, 15);
    }
    #[test]
    fn identity_rule() {
        assert!(!TreeElementAddParams::default().identity_ok());
        let p = TreeElementAddParams { allow_null_identity: true, ..Default::default() };
        assert!(p.identity_ok());
        assert!(TreeDisplayScenes::default().supports_mode_column());
        assert!(TreeDisplayDataAPI::default().is_lazy_built());
    }
}
