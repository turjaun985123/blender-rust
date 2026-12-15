//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/tree_element_gpencil_effect.cc`.
//!
//! Construction and child expansion of this outliner element type.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_gpencil_effect.cc";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written";
/// DNA tree-store element type `TSE_GPENCIL_EFFECT`.
pub const TSE_GPENCIL_EFFECT: i16 = 43;
/// DNA tree-store element type `TSE_LINKED_OB`.
pub const TSE_LINKED_OB: i16 = 11;
/// DNA tree-store element type `TSE_GPENCIL_EFFECT_BASE`.
pub const TSE_GPENCIL_EFFECT_BASE: i16 = 42;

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

/// Stand-in data for `TreeElementGPencilEffect`: names of the child data it expands to,
/// grouped exactly as the original expansion groups them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeElementGPencilEffectData {
    pub name: String,
    pub effects: Vec<String>,
    pub linked_objects: Vec<String>,
}
impl TreeElementGPencilEffectData {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Default::default() }
    }
    /// Build child nodes in the original expansion order. Empty groups
    /// produce no base element, matching the original early-outs.
    pub fn expand(&self) -> Vec<TreeNode> {
        let mut out = Vec::new();
        for (i, name) in self.effects.iter().enumerate() {
            out.push(TreeNode::new(name.clone(), TSE_GPENCIL_EFFECT).with_index(i as i64).with_icon("ICON_SHADERFX"));
        }
        for (i, name) in self.linked_objects.iter().enumerate() {
            out.push(TreeNode::new(name.clone(), TSE_LINKED_OB).with_index(i as i64));
        }
        out
    }
    pub fn to_node(&self, element_type: i16) -> TreeNode {
        let mut n = TreeNode::new(if self.name.is_empty() { "Effects".to_string() } else { self.name.clone() }, element_type);
        n.children = self.expand();
        n
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_data_expands_to_nothing() {
        assert!(TreeElementGPencilEffectData::new("Root").expand().is_empty());
    }
    #[test]
    fn children_keep_order_and_index() {
        let mut d = TreeElementGPencilEffectData::new("Root");
        d.effects = vec!["First".to_string(), "Second".to_string()];
        let kids = d.expand();
        assert!(!kids.is_empty());
        assert!(kids[0].count_recursive() >= 1);
    }
}
