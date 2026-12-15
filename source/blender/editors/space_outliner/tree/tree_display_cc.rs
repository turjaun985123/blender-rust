//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/tree_display.cc`.
//!
//! Factory selecting a display from the outliner mode; mode-column and lazy-build defaults.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_display.cc";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written";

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum OutlinerMode {
    Scenes = 0, Libraries = 7, Sequence = 10, DataApi = 11,
    IdOrphans = 14, ViewLayer = 15, OverridesLibrary = 16,
}
impl OutlinerMode {
    pub fn from_value(v: i16) -> Option<Self> {
        Some(match v {
            0 => Self::Scenes, 7 => Self::Libraries, 10 => Self::Sequence,
            11 => Self::DataApi, 14 => Self::IdOrphans, 15 => Self::ViewLayer,
            16 => Self::OverridesLibrary, _ => return None,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum LibOverrideViewMode { Properties = 0, Hierarchies = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayKind {
    Scenes, Libraries, Sequencer, DataApi, IdOrphans,
    OverrideProperties, OverrideHierarchies, ViewLayer,
}
/// Create the display for a mode; unknown modes yield `None`.
pub fn create_from_display_mode(mode: i16, override_view: LibOverrideViewMode) -> Option<DisplayKind> {
    Some(match OutlinerMode::from_value(mode)? {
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
    })
}
/// Defaults: no mode column, not lazy-built (concrete displays override).
pub fn supports_mode_column(kind: DisplayKind) -> bool {
    matches!(kind, DisplayKind::Scenes | DisplayKind::ViewLayer)
}
pub fn is_lazy_built(kind: DisplayKind) -> bool {
    matches!(kind, DisplayKind::DataApi | DisplayKind::OverrideHierarchies)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn factory() {
        assert_eq!(create_from_display_mode(0, LibOverrideViewMode::Properties), Some(DisplayKind::Scenes));
        assert_eq!(create_from_display_mode(16, LibOverrideViewMode::Hierarchies), Some(DisplayKind::OverrideHierarchies));
        assert_eq!(create_from_display_mode(99, LibOverrideViewMode::Properties), None);
        assert!(supports_mode_column(DisplayKind::ViewLayer));
        assert!(!supports_mode_column(DisplayKind::Libraries));
        assert!(is_lazy_built(DisplayKind::DataApi));
    }
}
