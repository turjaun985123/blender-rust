//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/tree_element_edit_bone.cc`.
//!
//! Construction and child expansion of this outliner element type.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_edit_bone.cc";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";
/// DNA tree-store element type `TSE_EBONE`.
pub const TSE_EBONE: i16 = 6;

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

/// Leaf element mirroring `TreeElementEditBone`; it adds no children when expanded.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeElementEditBone {
    pub name: String,
    pub icon: Option<&'static str>,
}
impl TreeElementEditBone {
    pub const ELEMENT_TYPE: i16 = TSE_EBONE;
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), icon: Some("ICON_BONE_DATA") }
    }
    pub fn expand(&self) -> Vec<TreeNode> { Vec::new() }
    pub fn to_node(&self) -> TreeNode {
        let mut n = TreeNode::new(self.name.clone(), Self::ELEMENT_TYPE);
        n.icon = self.icon; n
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leaf_has_no_children() {
        let e = TreeElementEditBone::new("Item");
        assert!(e.expand().is_empty());
        assert_eq!(e.to_node().element_type, TSE_EBONE);
    }
}
