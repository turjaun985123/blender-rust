//! Node preview rendering jobs and preview image handling.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_node_preview.hh";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written-partial: preview job queue logic over stand-ins; render job execution recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ImBuf"),
    ("struct", "SpaceNode"),
    ("struct", "bContext"),
    ("struct", "bNode"),
    ("struct", "bNodeTree"),
    ("struct", "wmWindowManager"),
    ("struct", "Render"),
    ("struct", "NestedTreePreviews"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "free_previews", signature: "void free_previews(wmWindowManager &wm, SpaceNode &snode)", category: "editor" },
    FunctionSpec { name: "node_preview_acquire_ibuf", signature: "ImBuf * node_preview_acquire_ibuf(bNodeTree &ntree, NestedTreePreviews &tree_previews, const bNode &node)", category: "editor" },
    FunctionSpec { name: "node_release_preview_ibuf", signature: "void node_release_preview_ibuf(NestedTreePreviews &tree_previews)", category: "editor" },
    FunctionSpec { name: "get_nested_previews", signature: "NestedTreePreviews * get_nested_previews(const bContext &C, SpaceNode &snode)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Debug)]
pub struct NodePreview { pub node: String, pub width: i32, pub height: i32,
    pub ref_count: usize, pub nested_tree: Option<String> }
#[derive(Clone, Debug, Default)]
pub struct NestedTreePreviews { pub tree: String, pub previews: Vec<NodePreview> }
impl NestedTreePreviews {
    pub fn acquire_ibuf(&mut self, node: &str, width: i32, height: i32) -> usize {
        if let Some(pos) = self.previews.iter().position(|p| p.node == node) {
            self.previews[pos].ref_count += 1;
            return pos;
        }
        self.previews.push(NodePreview { node: node.to_string(),
            width: width.clamp(16, 512), height: height.clamp(16, 512),
            ref_count: 1, nested_tree: None });
        self.previews.len() - 1
    }
    pub fn release_ibuf(&mut self, node: &str) -> bool {
        if let Some(pos) = self.previews.iter().position(|p| p.node == node) {
            self.previews[pos].ref_count = self.previews[pos].ref_count.saturating_sub(1);
            if self.previews[pos].ref_count == 0 { self.previews.remove(pos); }
            true
        } else { false }
    }
    pub fn free_previews(&mut self) -> usize {
        let n = self.previews.len(); self.previews.clear(); n
    }
    pub fn nested_previews(&self, tree: &str) -> Vec<&NodePreview> {
        self.previews.iter().filter(|p| p.nested_tree.as_deref() == Some(tree)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("free_previews").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
