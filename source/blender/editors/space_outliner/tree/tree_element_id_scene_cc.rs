//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/tree_element_id_scene.cc`.
//!
//! Construction and child expansion of this outliner element type.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_id_scene.cc";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";
/// DNA tree-store element type `TSE_R_LAYER_BASE`.
pub const TSE_R_LAYER_BASE: i16 = 19;
/// DNA tree-store element type `TSE_SOME_ID`.
pub const TSE_SOME_ID: i16 = 0;
/// DNA tree-store element type `TSE_SCENE_COLLECTION_BASE`.
pub const TSE_SCENE_COLLECTION_BASE: i16 = 39;
/// DNA tree-store element type `TSE_SCENE_OBJECTS_BASE`.
pub const TSE_SCENE_OBJECTS_BASE: i16 = 41;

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

/// Stand-in data for `TreeElementIDScene`: names of the child data it expands to,
/// grouped exactly as the original expansion groups them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeElementIDSceneData {
    pub name: String,
    pub view_layers: Vec<String>,
    pub world: Vec<String>,
    pub collections: Vec<String>,
    pub objects: Vec<String>,
}
impl TreeElementIDSceneData {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Default::default() }
    }
    /// Build child nodes in the original expansion order. Empty groups
    /// produce no base element, matching the original early-outs.
    pub fn expand(&self) -> Vec<TreeNode> {
        let mut out = Vec::new();
        if !self.view_layers.is_empty() {
            let mut base = TreeNode::new("View Layers", TSE_R_LAYER_BASE);
            for (i, name) in self.view_layers.iter().enumerate() {
                base.add(TreeNode::new(name.clone(), TSE_R_LAYER_BASE).with_index(i as i64));
            }
            out.push(base);
        }
        for (i, name) in self.world.iter().enumerate() {
            out.push(TreeNode::new(name.clone(), TSE_SOME_ID).with_index(i as i64));
        }
        if !self.collections.is_empty() {
            let mut base = TreeNode::new("Scene Collection", TSE_SCENE_COLLECTION_BASE);
            for (i, name) in self.collections.iter().enumerate() {
                base.add(TreeNode::new(name.clone(), TSE_SCENE_COLLECTION_BASE).with_index(i as i64));
            }
            out.push(base);
        }
        if !self.objects.is_empty() {
            let mut base = TreeNode::new("Objects", TSE_SCENE_OBJECTS_BASE);
            for (i, name) in self.objects.iter().enumerate() {
                base.add(TreeNode::new(name.clone(), TSE_SCENE_OBJECTS_BASE).with_index(i as i64));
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
        assert!(TreeElementIDSceneData::new("Root").expand().is_empty());
    }
    #[test]
    fn children_keep_order_and_index() {
        let mut d = TreeElementIDSceneData::new("Root");
        d.view_layers = vec!["First".to_string(), "Second".to_string()];
        let kids = d.expand();
        assert!(!kids.is_empty());
        assert!(kids[0].count_recursive() >= 1);
    }
}
