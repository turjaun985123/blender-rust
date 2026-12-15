//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/tree_element.cc`.
//!
//! Base element behaviour: no warning/icon by default, path printing, uncollapse-on-first-display, child adding.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element.cc";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written";
/// DNA tree-store element type `TSE_SOME_ID`.
pub const TSE_SOME_ID: i16 = 0;
/// DNA tree-store element type `TSE_ID_BASE`.
pub const TSE_ID_BASE: i16 = 36;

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

/// Base element state shared by concrete types.
#[derive(Clone, Debug, PartialEq)]
pub struct AbstractTreeElement {
    pub name: String,
    pub element_type: i16,
    pub parent_name: Option<String>,
}
impl AbstractTreeElement {
    pub fn new(name: impl Into<String>, element_type: i16) -> Self {
        Self { name: name.into(), element_type, parent_name: None }
    }
    pub fn warning(&self) -> Option<&'static str> { None }
    pub fn icon(&self) -> Option<&'static str> { None }
    pub fn expand_poll(&self) -> bool { true }
    /// Path built from ancestor names plus this element.
    pub fn print_path(&self, ancestors: &[String]) -> String {
        let mut parts: Vec<String> = ancestors.to_vec();
        parts.push(self.name.clone());
        parts.join("/")
    }
}
/// Adding a child defaults its parent to the element it is added through
/// and inherits expansion unless explicitly disabled.
#[derive(Clone, Debug, PartialEq)]
pub struct AddParams { pub index: i64, pub expand: bool, pub owner_name: Option<String> }
impl Default for AddParams {
    fn default() -> Self { Self { index: 0, expand: true, owner_name: None } }
}
pub fn add_child(parent: &mut TreeNode, mut child: TreeNode, params: &AddParams) {
    child.index = params.index;
    if !params.expand { child.children.clear(); }
    parent.add(child);
}
/// A null ID adds nothing; otherwise an ID node is appended.
pub fn add_id_element(parent: &mut TreeNode, id_name: Option<&str>, params: &AddParams) -> bool {
    match id_name {
        None => false,
        Some(name) => { add_child(parent, TreeNode::new(name.to_string(), TSE_SOME_ID), params); true }
    }
}
pub fn uncollapse_by_default(node: &mut TreeNode, first_display: bool) {
    if first_display { node.closed = false; }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base_defaults() {
        let e = AbstractTreeElement::new("Item", TSE_SOME_ID);
        assert!(e.warning().is_none() && e.icon().is_none() && e.expand_poll());
        assert_eq!(e.print_path(&["Root".to_string()]), "Root/Item");
    }
    #[test]
    fn add_id_tolerates_null() {
        let mut root = TreeNode::new("Root", TSE_ID_BASE);
        assert!(!add_id_element(&mut root, None, &AddParams::default()));
        assert!(add_id_element(&mut root, Some("Cube"), &AddParams::default()));
        assert_eq!(root.children.len(), 1);
    }
}
