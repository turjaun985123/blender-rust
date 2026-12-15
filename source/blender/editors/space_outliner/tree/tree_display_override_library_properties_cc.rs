//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/tree_display_override_library_properties.cc`.
//!
//! Tree display: library overrides with editable properties, grouped by library.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_display_override_library_properties.cc";
pub const ORIGINAL_LINES: u32 = 122;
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
/// Display-mode builder mirroring `TreeDisplayOverrideLibraryProperties`.
#[derive(Clone, Debug, Default)]
pub struct TreeDisplayOverrideLibraryProperties {
    pub filter_group: Option<String>,
    pub show_objects: bool,
}
impl TreeDisplayOverrideLibraryProperties {
    pub fn supports_mode_column(&self) -> bool { false }
    pub fn is_lazy_built(&self) -> bool { false }
    fn passes_filter(&self, r: &SourceRecord) -> bool {
        self.filter_group.as_deref().map_or(true, |g| g == r.group)
    }

    /// Group records under a base element per library (or the current
    /// file), then by ID-type group, honouring the type filter.
    pub fn build_tree(&self, records: &[SourceRecord]) -> Vec<TreeNode> {
        let mut libs: Vec<Option<String>> = Vec::new();
        for r in records { if !libs.contains(&r.library) { libs.push(r.library.clone()); } }
        // Current file first, then libraries in first-seen order.
        libs.sort_by_key(|l| l.is_some());
        let mut tree = Vec::new();
        for lib in libs {
            let in_lib: Vec<&SourceRecord> = records.iter()
                .filter(|r| r.library == lib && self.passes_filter(r)).collect();
            if in_lib.is_empty() { continue; }
            let label = lib.clone().unwrap_or_else(|| "Current File".to_string());
            let mut base = TreeNode::new(label, if lib.is_some() { TSE_SOME_ID } else { TSE_ID_BASE });
            if self.filter_group.is_some() {
                for r in &in_lib { base.add(TreeNode::new(r.name.clone(), TSE_SOME_ID)); }
            } else {
                let mut groups: Vec<String> = Vec::new();
                for r in &in_lib { if !groups.contains(&r.group) { groups.push(r.group.clone()); } }
                for g in groups {
                    let mut gnode = TreeNode::new(g.clone(), TSE_ID_BASE);
                    for r in in_lib.iter().filter(|r| r.group == g) {
                        gnode.add(TreeNode::new(r.name.clone(), TSE_SOME_ID));
                    }
                    base.add(gnode);
                }
            }
            tree.push(base);
        }
        tree
    }
    /// ID-type filter is active only when a filter group is set.
    pub fn id_filter_get(&self) -> Option<&str> { self.filter_group.as_deref() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn current_file_grouped_first() {
        let a = SourceRecord::new("Cube", "Objects");
        let mut b = SourceRecord::new("Linked", "Objects");
        b.library = Some("lib.blend".into());
        let tree = TreeDisplayOverrideLibraryProperties::default().build_tree(&[b, a]);
        assert_eq!(tree[0].name, "Current File");
        assert_eq!(tree.len(), 2);
    }
}
