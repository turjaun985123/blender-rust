//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/tree_element_id.hh`.
//!
//! ID tree element declaration: name from ID name, expand poll, animation-data expansion.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_id.hh";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";
/// DNA tree-store element type `TSE_SOME_ID`.
pub const TSE_SOME_ID: i16 = 0;
/// DNA tree-store element type `TSE_ID_BASE`.
pub const TSE_ID_BASE: i16 = 36;
/// DNA tree-store element type `TSE_ANIM_DATA`.
pub const TSE_ANIM_DATA: i16 = 15;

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

/// Element representing a data-block itself.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeElementID {
    pub id_name: String,
    pub id_code: u16,
    pub parent_type: Option<i16>,
    pub filter_id_type: u16,
    pub has_anim_data: bool,
}
impl TreeElementID {
    pub const ELEMENT_TYPE: i16 = TSE_SOME_ID;
    pub fn new(id_name: impl Into<String>, id_code: u16) -> Self {
        Self { id_name: id_name.into(), id_code, parent_type: None, filter_id_type: 0, has_anim_data: false }
    }
    /// Display name strips the two-character ID-code prefix.
    pub fn display_name(&self) -> &str {
        if self.id_name.len() > 2 { &self.id_name[2..] } else { &self.id_name }
    }
    /// Under an ID-base group, expansion needs an active type filter.
    pub fn expand_poll(&self) -> bool {
        self.parent_type != Some(TSE_ID_BASE) || self.filter_id_type != 0
    }
    pub fn expand(&self) -> Vec<TreeNode> {
        if self.has_anim_data {
            vec![TreeNode::new("Animation", TSE_ANIM_DATA).with_icon("ICON_ANIM_DATA")]
        } else { Vec::new() }
    }
    pub fn to_node(&self) -> TreeNode {
        let mut n = TreeNode::new(self.display_name().to_string(), TSE_SOME_ID);
        if self.expand_poll() { n.children = self.expand(); }
        n
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn name_and_poll() {
        let mut e = TreeElementID::new("OBCube", 0x424f);
        assert_eq!(e.display_name(), "Cube");
        assert!(e.expand_poll());
        e.parent_type = Some(TSE_ID_BASE);
        assert!(!e.expand_poll());
        e.filter_id_type = 1;
        assert!(e.expand_poll());
    }
}
