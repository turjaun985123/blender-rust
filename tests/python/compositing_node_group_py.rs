//! Rust port of upstream Blender test file `tests/python/compositing_node_group.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/compositing_node_group.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 26;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy node-tree assignment omitted; type validation modelled";

//! Compositing node groups: assigning a non-compositor tree (or a tree of
//! the wrong type) to a scene must be rejected.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TreeKind { Compositor, Shader, Geometry, Texture }
#[derive(Clone, Debug)]
pub struct NodeTree { pub name: &'static str, pub kind: TreeKind }
#[derive(Clone, Debug, Default)]
pub struct Scene { pub compositing_node_group: Option<NodeTree> }
impl Scene {
    pub fn assign_compositing_group(&mut self, tree: NodeTree) -> Result<(), String> {
        if tree.kind != TreeKind::Compositor {
            return Err(format!("{} is not a compositing node group", tree.name));
        }
        self.compositing_node_group = Some(tree); Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_assign_invalid() {
        let mut scene = Scene::default();
        for kind in [TreeKind::Shader, TreeKind::Geometry, TreeKind::Texture] {
            assert!(scene.assign_compositing_group(NodeTree{name:"Wrong", kind}).is_err());
            assert!(scene.compositing_node_group.is_none());
        }
    }
    #[test] fn valid_group_assigns() {
        let mut scene = Scene::default();
        scene.assign_compositing_group(NodeTree{name:"Comp", kind:TreeKind::Compositor}).unwrap();
        assert_eq!(scene.compositing_node_group.unwrap().name, "Comp");
    }
}
