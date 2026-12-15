//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/tree_display_orphaned.cc`.
//!
//! Tree display: orphaned data-blocks (zero users) grouped by ID type.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_display_orphaned.cc";
pub const ORIGINAL_LINES: u32 = 93;
pub const STATUS: &str = "written-partial: real Main/ID lists, tree-store persistence and lazy rebuild modelled over stand-in records";
/// DNA tree-store element type `TSE_SOME_ID`.
pub const TSE_SOME_ID: i16 = 0;
/// DNA tree-store element type `TSE_ID_BASE`.
pub const TSE_ID_BASE: i16 = 36;
/// DNA tree-store element type `TSE_GENERIC_LABEL`.
pub const TSE_GENERIC_LABEL: i16 = 47;
/// DNA tree-store element type `TSE_STRIP`.
pub const TSE_STRIP: i16 = 26;
/// DNA tree-store element type `TSE_STRIP_DUP`.
pub const TSE_STRIP_DUP: i16 = 28;
/// DNA tree-store element type `TSE_LAYER_COLLECTION`.
pub const TSE_LAYER_COLLECTION: i16 = 38;
/// DNA tree-store element type `TSE_VIEW_COLLECTION_BASE`.
pub const TSE_VIEW_COLLECTION_BASE: i16 = 40;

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

/// One source record feeding this display (an ID, strip, collection or
/// override, depending on mode).
#[derive(Clone, Debug, PartialEq)]
pub struct SourceRecord {
    pub name: String,
    pub group: String,
    pub users: i32,
    pub library: Option<String>,
    pub filename: String,
    pub parent: Option<String>,
    pub is_active: bool,
}
impl SourceRecord {
    pub fn new(name: impl Into<String>, group: impl Into<String>) -> Self {
        Self { name: name.into(), group: group.into(), users: 1, library: None,
                filename: String::new(), parent: None, is_active: false }
    }
}
/// Display-mode builder mirroring `TreeDisplayIDOrphans`.
#[derive(Clone, Debug, Default)]
pub struct TreeDisplayIDOrphans {
    pub filter_group: Option<String>,
    pub show_objects: bool,
}
impl TreeDisplayIDOrphans {
    pub fn supports_mode_column(&self) -> bool { false }
    pub fn is_lazy_built(&self) -> bool { false }
    fn passes_filter(&self, r: &SourceRecord) -> bool {
        self.filter_group.as_deref().map_or(true, |g| g == r.group)
    }

    /// A group has orphans when any record has no users; never-unused
    /// types are excluded by the caller marking users as positive.
    pub fn datablock_has_orphans(records: &[SourceRecord]) -> bool {
        records.iter().any(|r| r.users <= 0)
    }
    pub fn build_tree(&self, records: &[SourceRecord]) -> Vec<TreeNode> {
        let mut groups: Vec<String> = Vec::new();
        for r in records { if self.passes_filter(r) && !groups.contains(&r.group) { groups.push(r.group.clone()); } }
        let mut tree = Vec::new();
        for g in groups {
            let in_group: Vec<&SourceRecord> = records.iter().filter(|r| r.group == g).collect();
            if !Self::datablock_has_orphans(&in_group.iter().map(|r| (*r).clone()).collect::<Vec<_>>()) { continue; }
            if self.filter_group.is_some() {
                for r in in_group.iter().filter(|r| r.users <= 0) {
                    tree.push(TreeNode::new(r.name.clone(), TSE_SOME_ID));
                }
            } else {
                let mut base = TreeNode::new(g.clone(), TSE_ID_BASE);
                for r in in_group.iter().filter(|r| r.users <= 0) {
                    base.add(TreeNode::new(r.name.clone(), TSE_SOME_ID));
                }
                tree.push(base);
            }
        }
        tree
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_orphans_listed() {
        let mut a = SourceRecord::new("Used", "Meshes");
        let mut b = SourceRecord::new("Orphan", "Meshes"); b.users = 0;
        a.users = 2;
        let tree = TreeDisplayIDOrphans::default().build_tree(&[a, b]);
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].children.len(), 1);
        assert_eq!(tree[0].children[0].name, "Orphan");
    }
}
