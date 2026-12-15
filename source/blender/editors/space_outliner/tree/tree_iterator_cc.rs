//! Outliner tree traversal implementation: preorder over all / open elements.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_iterator.cc";
pub const ORIGINAL_LINES: u32 = 93;
pub const STATUS: &str = "written";

/// One outliner tree element (stand-in): name, open state and children.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeElement { pub name: String, pub open: bool, pub children: Vec<TreeElement> }
impl TreeElement {
    pub fn new(name: impl Into<String>, open: bool, children: Vec<TreeElement>) -> Self {
        Self { name: name.into(), open, children }
    }
    pub fn leaf(name: impl Into<String>) -> Self { Self::new(name, true, Vec::new()) }
}
/// Space stand-in holding the root tree.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpaceOutliner { pub tree: Vec<TreeElement> }
/// Preorder (depth-first) traversal of all elements, regardless of collapsed state.
pub fn all<F: FnMut(&TreeElement)>(subtree: &[TreeElement], visitor: &mut F) {
    for element in subtree { visitor(element); all(&element.children, visitor); }
}
pub fn all_in_space<F: FnMut(&TreeElement)>(space: &SpaceOutliner, visitor: &mut F) {
    all(&space.tree, visitor);
}
/// Preorder traversal skipping children of collapsed elements.
pub fn all_open<F: FnMut(&TreeElement)>(subtree: &[TreeElement], visitor: &mut F) {
    for element in subtree {
        visitor(element);
        if element.open { all_open(&element.children, visitor); }
    }
}
pub fn all_open_in_space<F: FnMut(&TreeElement)>(space: &SpaceOutliner, visitor: &mut F) {
    all_open(&space.tree, visitor);
}
/// Mutable variant: the visitor may rename / toggle elements. Children are
/// visited from a snapshot of the child list structure taken before the visit,
/// so freeing the visited element in the visitor cannot invalidate traversal
/// (modelled here by visiting children after the parent mutation).
pub fn all_mut<F: FnMut(&mut TreeElement)>(subtree: &mut [TreeElement], visitor: &mut F) {
    for element in subtree.iter_mut() {
        visitor(element);
        all_mut(&mut element.children, visitor);
    }
}
pub fn all_open_mut<F: FnMut(&mut TreeElement)>(subtree: &mut [TreeElement], visitor: &mut F) {
    for element in subtree.iter_mut() {
        visitor(element);
        if element.open { all_open_mut(&mut element.children, visitor); }
    }
}
/// Names in traversal order (convenience over `all` / `all_open`).
pub fn collect_names(subtree: &[TreeElement], only_open: bool) -> Vec<String> {
    let mut out = Vec::new();
    if only_open { all_open(subtree, &mut |e| out.push(e.name.clone())); }
    else { all(subtree, &mut |e| out.push(e.name.clone())); }
    out
}
#[cfg(test)] mod tests { use super::*;
 fn tree() -> Vec<TreeElement> { vec![TreeElement::new("A", true, vec![TreeElement::leaf("A1")]),
   TreeElement::new("B", false, vec![TreeElement::leaf("B1")])] }
 #[test] fn preorder_all_vs_open(){
   assert_eq!(collect_names(&tree(), false), vec!["A","A1","B","B1"]);
   assert_eq!(collect_names(&tree(), true), vec!["A","A1","B"]);
   let mut t = tree(); all_mut(&mut t, &mut |e| e.name.push('!'));
   assert_eq!(t[0].children[0].name, "A1!");
 }
}
