//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/tree_display_sequencer.cc`.
//!
//! Tree display: sequencer strips, duplicate filenames grouped under one duplicate element.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_display_sequencer.cc";
pub const ORIGINAL_LINES: u32 = 115;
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
/// Display-mode builder mirroring `TreeDisplaySequencer`.
#[derive(Clone, Debug, Default)]
pub struct TreeDisplaySequencer {
    pub filter_group: Option<String>,
    pub show_objects: bool,
}
impl TreeDisplaySequencer {
    pub fn supports_mode_column(&self) -> bool { false }
    pub fn is_lazy_built(&self) -> bool { false }
    fn passes_filter(&self, r: &SourceRecord) -> bool {
        self.filter_group.as_deref().map_or(true, |g| g == r.group)
    }

    /// Duplicate-filename rule: first strip with a filename that repeats
    /// later becomes a duplicate group; later repeats are grouped inside
    /// it; unique or filename-less strips stand alone.
    pub fn need_add_strip_dup(records: &[SourceRecord], index: usize) -> StripAddOp {
        let name = &records[index].filename;
        if name.is_empty() { return StripAddOp::None; }
        if records[..index].iter().any(|r| &r.filename == name) { return StripAddOp::Noop; }
        if records[index + 1..].iter().any(|r| &r.filename == name) { return StripAddOp::Add; }
        StripAddOp::None
    }
    pub fn build_tree(&self, records: &[SourceRecord]) -> Vec<TreeNode> {
        let mut tree = Vec::new();
        for (i, r) in records.iter().enumerate() {
            match Self::need_add_strip_dup(records, i) {
                StripAddOp::None => tree.push(TreeNode::new(r.name.clone(), TSE_STRIP)),
                StripAddOp::Noop => {}
                StripAddOp::Add => {
                    let mut dup = TreeNode::new(r.name.clone(), TSE_STRIP_DUP);
                    for (j, other) in records.iter().enumerate() {
                        if other.filename == r.filename && !other.filename.is_empty() {
                            dup.add(TreeNode::new(other.name.clone(), TSE_STRIP).with_index(j as i64));
                        }
                    }
                    tree.push(dup);
                }
            }
        }
        tree
    }

}
/// Whether a strip needs a duplicate-group element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripAddOp { Noop = 0, Add = 1, None = 2 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_filenames_group() {
        let mut a = SourceRecord::new("A", "Strip"); a.filename = "clip.mov".into();
        let mut b = SourceRecord::new("B", "Strip"); b.filename = "clip.mov".into();
        let c = SourceRecord::new("C", "Strip");
        let tree = TreeDisplaySequencer::default().build_tree(&[a, b, c]);
        assert_eq!(tree.len(), 2);
        assert_eq!(tree[0].children.len(), 2);
    }
}
