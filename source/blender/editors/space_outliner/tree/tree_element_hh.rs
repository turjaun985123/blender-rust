//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/tree_element.hh`.
//!
//! Abstract tree element interface: expansion, icon, warning and path printing.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element.hh";
pub const ORIGINAL_LINES: u32 = 137;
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

/// Interface every concrete outliner element implements.
pub trait AbstractTreeElement {
    fn name(&self) -> &str;
    fn element_type(&self) -> i16;
    fn expand_poll(&self) -> bool { true }
    fn warning(&self) -> Option<&'static str> { None }
    fn icon(&self) -> Option<&'static str> { None }
    fn expand(&self) -> Vec<TreeNode> { Vec::new() }
    fn to_node(&self) -> TreeNode {
        let mut n = TreeNode::new(self.name().to_string(), self.element_type());
        n.icon = self.icon();
        if self.expand_poll() { n.children = self.expand(); }
        n
    }
}
/// Parameters for adding an element: list position, parent, array index,
/// owner identity and whether it may expand.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeElementAddParams {
    pub index: i64,
    pub owner_name: Option<String>,
    pub expand: bool,
    pub persistent_id: Option<u64>,
}
impl Default for TreeElementAddParams {
    fn default() -> Self { Self { index: 0, owner_name: None, expand: true, persistent_id: None } }
}
/// Expand an element into its node, honouring the expand flag: a
/// non-expanding element keeps no children.
pub fn tree_element_expand<E: AbstractTreeElement>(element: &E, params: &TreeElementAddParams) -> TreeNode {
    let mut node = element.to_node();
    node.index = params.index;
    if !params.expand { node.children.clear(); }
    node
}
/// First display of an element starts uncollapsed.
pub fn uncollapse_by_default(node: &mut TreeNode, first_display: bool) {
    if first_display { node.closed = false; }
}
/// Slash-joined path through nested node names.
pub fn print_path(node: &TreeNode) -> String {
    let mut parts = vec![node.name.clone()];
    let mut cur = node;
    while let Some(first) = cur.children.first() { parts.push(first.name.clone()); cur = first; }
    parts.join("/")
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Leaf;
    impl AbstractTreeElement for Leaf {
        fn name(&self) -> &str { "Leaf" }
        fn element_type(&self) -> i16 { TSE_SOME_ID }
    }
    #[test]
    fn defaults_and_expand_flag() {
        let node = tree_element_expand(&Leaf, &TreeElementAddParams::default());
        assert_eq!(node.name, "Leaf");
        assert!(Leaf.warning().is_none() && Leaf.icon().is_none());
        let mut closed = TreeNode::new("X", TSE_ID_BASE); closed.closed = true;
        uncollapse_by_default(&mut closed, true);
        assert!(!closed.closed);
        assert_eq!(print_path(&node), "Leaf");
    }
}
