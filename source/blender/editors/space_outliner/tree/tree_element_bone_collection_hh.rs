//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/tree_element_bone_collection.hh`.
//!
//! Declaration of outliner tree element type(s): tree-store type, icon and identity rules.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_bone_collection.hh";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written";
/// DNA tree-store element type `TSE_BONE_COLLECTION_BASE`.
pub const TSE_BONE_COLLECTION_BASE: i16 = 24;
/// DNA tree-store element type `TSE_BONE_COLLECTION`.
pub const TSE_BONE_COLLECTION: i16 = 25;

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

/// Element declaration mirroring `TreeElementBoneCollectionBase` (base: `AbstractTreeElement`).
#[derive(Clone, Debug, PartialEq)]
pub struct TreeElementBoneCollectionBase {
    pub name: String,
    pub owner_name: Option<String>,
    pub index: i64,
}
impl TreeElementBoneCollectionBase {
    pub const ELEMENT_TYPE: i16 = TSE_BONE_COLLECTION_BASE;
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), owner_name: None, index: 0 }
    }
    pub fn with_owner(mut self, owner: impl Into<String>) -> Self {
        self.owner_name = Some(owner.into()); self
    }
    /// Icon shown for this element, if the type defines one.
    pub fn icon(&self) -> Option<&'static str> { Some("ICON_GROUP_BONE") }
    /// Elements are expandable unless a concrete type overrides this.
    pub fn expand_poll(&self) -> bool { true }
    pub fn warning(&self) -> Option<&'static str> { None }
    pub fn to_node(&self) -> TreeNode {
        let mut n = TreeNode::new(self.name.clone(), Self::ELEMENT_TYPE).with_index(self.index);
        n.icon = self.icon(); n
    }
}

/// Element declaration mirroring `TreeElementBoneCollection` (base: `AbstractTreeElement`).
#[derive(Clone, Debug, PartialEq)]
pub struct TreeElementBoneCollection {
    pub name: String,
    pub owner_name: Option<String>,
    pub index: i64,
}
impl TreeElementBoneCollection {
    pub const ELEMENT_TYPE: i16 = TSE_BONE_COLLECTION;
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), owner_name: None, index: 0 }
    }
    pub fn with_owner(mut self, owner: impl Into<String>) -> Self {
        self.owner_name = Some(owner.into()); self
    }
    /// Icon shown for this element, if the type defines one.
    pub fn icon(&self) -> Option<&'static str> { Some("ICON_GROUP_BONE") }
    /// Elements are expandable unless a concrete type overrides this.
    pub fn expand_poll(&self) -> bool { true }
    pub fn warning(&self) -> Option<&'static str> { None }
    pub fn to_node(&self) -> TreeNode {
        let mut n = TreeNode::new(self.name.clone(), Self::ELEMENT_TYPE).with_index(self.index);
        n.icon = self.icon(); n
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn element_type_and_node() {
        let e = TreeElementBoneCollectionBase::new("Example").with_owner("Owner");
        assert_eq!(e.to_node().element_type, TreeElementBoneCollectionBase::ELEMENT_TYPE);
        assert_eq!(e.owner_name.as_deref(), Some("Owner"));
        assert!(e.expand_poll());
        assert!(e.warning().is_none());
    }
    #[test]
    fn real_id_rule() {
        assert!(!tse_is_real_id(36));
    }
}
