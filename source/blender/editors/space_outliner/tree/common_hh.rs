//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/common.hh`.
//!
//! Shared helpers: object parent hierarchy, animation-data test, ID-type plural names.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/common.hh";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";
/// DNA tree-store element type `TSE_SOME_ID`.
pub const TSE_SOME_ID: i16 = 0;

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

/// ID code for objects (`ID_OB`, two-char code packed little-endian).
pub const ID_OB: u16 = (b'O' as u16) | ((b'B' as u16) << 8);
/// Plural display name for common ID codes; unknown codes yield "UNKNOWN".
pub fn outliner_idcode_to_plural(idcode: u16) -> &'static str {
    let a = (idcode & 0xff) as u8 as char;
    let b = ((idcode >> 8) & 0xff) as u8 as char;
    match (a, b) {
        ('O', 'B') => "Objects", ('M', 'E') => "Meshes", ('S', 'C') => "Scenes",
        ('C', 'A') => "Cameras", ('L', 'A') => "Lights", ('M', 'A') => "Materials",
        ('T', 'E') => "Textures", ('I', 'M') => "Images", ('A', 'C') => "Actions",
        ('A', 'R') => "Armatures", ('C', 'U') => "Curves", ('G', 'R') => "Collections",
        ('W', 'O') => "Worlds", ('L', 'I') => "Libraries", ('N', 'T') => "Node Trees",
        _ => "UNKNOWN",
    }
}
/// Stand-in animation data presence flags.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimDataInfo { pub has_action: bool, pub has_drivers: bool, pub has_nla_tracks: bool }
/// True when animation data carries an action, drivers or NLA tracks.
pub fn outliner_animdata_test(adt: Option<&AnimDataInfo>) -> bool {
    adt.map_or(false, |a| a.has_action || a.has_drivers || a.has_nla_tracks)
}
/// Reparent object nodes under their parent object node when both are
/// present at the same level; others keep their place and order.
pub fn outliner_make_object_parent_hierarchy(nodes: Vec<TreeNode>, parents: &[(String, String)]) -> Vec<TreeNode> {
    let mut roots: Vec<TreeNode> = Vec::new();
    let mut deferred: Vec<TreeNode> = Vec::new();
    for n in nodes {
        if parents.iter().any(|(child, _)| child == &n.name) { deferred.push(n); } else { roots.push(n); }
    }
    for child in deferred {
        let parent_name = parents.iter().find(|(c, _)| c == &child.name).map(|(_, p)| p.clone());
        let mut placed = false;
        if let Some(pname) = parent_name {
            fn attach(nodes: &mut [TreeNode], pname: &str, child: TreeNode) -> Option<TreeNode> {
                for n in nodes.iter_mut() {
                    if n.name == pname { n.add(child); return None; }
                    if let None = attach(&mut n.children, pname, child.clone()) { return None; }
                }
                Some(child)
            }
            if attach(&mut roots, &pname, child.clone()).is_none() { placed = true; }
        }
        if !placed { roots.push(child); }
    }
    roots
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn animdata_test() {
        assert!(!outliner_animdata_test(None));
        assert!(!outliner_animdata_test(Some(&AnimDataInfo::default())));
        assert!(outliner_animdata_test(Some(&AnimDataInfo { has_drivers: true, ..Default::default() })));
    }
    #[test]
    fn parent_hierarchy() {
        let nodes = vec![TreeNode::new("Parent", TSE_SOME_ID), TreeNode::new("Child", TSE_SOME_ID)];
        let tree = outliner_make_object_parent_hierarchy(nodes, &[("Child".into(), "Parent".into())]);
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].children[0].name, "Child");
        assert_eq!(outliner_idcode_to_plural(ID_OB), "Objects");
        assert_eq!(outliner_idcode_to_plural(0), "UNKNOWN");
    }
}
