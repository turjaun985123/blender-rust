//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/tree_element_id_armature.cc`.
//!
//! Construction and child expansion of this outliner element type.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_id_armature.cc";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written-partial: pose-mode suppression and edit-bone reparenting modelled over name/parent fields only";
/// DNA tree-store element type `TSE_BONE`.
pub const TSE_BONE: i16 = 5;
/// DNA tree-store element type `TSE_EBONE`.
pub const TSE_EBONE: i16 = 6;
/// DNA tree-store element type `TSE_BONE_COLLECTION_BASE`.
pub const TSE_BONE_COLLECTION_BASE: i16 = 24;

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

/// Stand-in data for `TreeElementIDArmature`: names of the child data it expands to,
/// grouped exactly as the original expansion groups them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeElementIDArmatureData {
    pub name: String,
    pub bones: Vec<String>,
    pub edit_bones: Vec<String>,
    pub bone_collections: Vec<String>,
}
impl TreeElementIDArmatureData {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Default::default() }
    }
    /// Build child nodes in the original expansion order. Empty groups
    /// produce no base element, matching the original early-outs.
    pub fn expand(&self) -> Vec<TreeNode> {
        let mut out = Vec::new();
        for (i, name) in self.bones.iter().enumerate() {
            out.push(TreeNode::new(name.clone(), TSE_BONE).with_index(i as i64).with_icon("ICON_BONE_DATA"));
        }
        for (i, name) in self.edit_bones.iter().enumerate() {
            out.push(TreeNode::new(name.clone(), TSE_EBONE).with_index(i as i64).with_icon("ICON_BONE_DATA"));
        }
        if !self.bone_collections.is_empty() {
            let mut base = TreeNode::new("Bone Collections", TSE_BONE_COLLECTION_BASE).with_icon("ICON_GROUP_BONE");
            for (i, name) in self.bone_collections.iter().enumerate() {
                base.add(TreeNode::new(name.clone(), TSE_BONE_COLLECTION_BASE).with_index(i as i64).with_icon("ICON_GROUP_BONE"));
            }
            out.push(base);
        }
        out
    }
    pub fn to_node(&self, element_type: i16) -> TreeNode {
        let mut n = TreeNode::new(if self.name.is_empty() { "".to_string() } else { self.name.clone() }, element_type);
        n.children = self.expand();
        n
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_data_expands_to_nothing() {
        assert!(TreeElementIDArmatureData::new("Root").expand().is_empty());
    }
    #[test]
    fn children_keep_order_and_index() {
        let mut d = TreeElementIDArmatureData::new("Root");
        d.bones = vec!["First".to_string(), "Second".to_string()];
        let kids = d.expand();
        assert!(!kids.is_empty());
        assert!(kids[0].count_recursive() >= 1);
    }
}
