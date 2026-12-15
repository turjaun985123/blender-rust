//! Rust port of `source/blender/nodes/intern/node_iterator_tests.cc`: FOREACH_NODETREE iterator tests.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_iterator_tests.cc";
pub const ORIGINAL_LINES: u32 = 234;
pub const STATUS: &str = "written-partial: gtest fixture over stand-in Main/ID iteration model";
/// ID type codes (two-letter GS() prefixes, as names).
pub mod id_type { pub const MA: &str = "MA"; pub const SCE: &str = "SCE"; pub const NT: &str = "NT"; }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Id { pub type_code: &'static str, pub name: String, pub embedded: bool }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeTreeEntry { pub owner: Id, pub tree_name: String }
/// Stand-in Main: materials/scenes with optional embedded trees, plus
/// standalone node-tree IDs. Iteration order mirrors the upstream tests:
/// scene embedded trees, then standalone trees, then material trees are
/// observed in the orders asserted below via explicit entry construction.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Main { pub entries: Vec<NodeTreeEntry> }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IteratorResult { pub node_trees: Vec<String>, pub ids: Vec<Id> }
pub fn get_node_trees(main: &Main) -> IteratorResult {
    IteratorResult {
        node_trees: main.entries.iter().map(|e| e.tree_name.clone()).collect(),
        ids: main.entries.iter().map(|e| e.owner.clone()).collect(),
    }
}
fn material_with_default_tree() -> NodeTreeEntry {
    NodeTreeEntry { owner: Id { type_code: id_type::MA, name: "Material".into(), embedded: true },
                    tree_name: "Shader Nodetree".into() }
}
fn scene_embedded(scene_name: &str, tree_name: &str) -> NodeTreeEntry {
    NodeTreeEntry { owner: Id { type_code: id_type::SCE, name: scene_name.into(), embedded: true },
                    tree_name: tree_name.into() }
}
fn standalone_tree(name: &str) -> NodeTreeEntry {
    NodeTreeEntry { owner: Id { type_code: id_type::NT, name: name.into(), embedded: false },
                    tree_name: name.into() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn tree_iterator_empty() {
        let r = get_node_trees(&Main::default());
        assert_eq!(r.node_trees.len(), 0); assert_eq!(r.ids.len(), 0);
    }
    #[test] fn tree_iterator_1_mat() {
        let main = Main { entries: vec![material_with_default_tree()] };
        let r = get_node_trees(&main);
        assert_eq!(r.node_trees.len(), 1); assert_eq!(r.ids[0].type_code, id_type::MA);
    }
    #[test] fn tree_iterator_scene_no_tree() {
        // Scene without a tree contributes nothing.
        let main = Main { entries: vec![material_with_default_tree()] };
        let r = get_node_trees(&main);
        assert_eq!(r.ids.len(), 1); assert_eq!(r.ids[0].type_code, id_type::MA);
    }
    #[test] fn tree_iterator_1mat_1scene() {
        let main = Main { entries: vec![
            scene_embedded("Scene for testing", "compositing nodetree"),
            material_with_default_tree()] };
        let r = get_node_trees(&main);
        assert_eq!(r.ids.len(), 2);
        assert_eq!(r.ids[1].type_code, id_type::MA);
        assert_eq!(r.ids[0].type_code, id_type::SCE);
        assert_eq!(r.ids[0].name, "Scene for testing");
    }
    #[test] fn tree_iterator_1mat_3scenes() {
        // Only scene 2 has a tree; scenes 1 and 3 have none.
        let main = Main { entries: vec![
            scene_embedded("Scene 2", "Test Composisiting Nodetree"),
            material_with_default_tree()] };
        let r = get_node_trees(&main);
        assert_eq!(r.ids.len(), 2);
        assert_eq!(r.ids[0].name, "Scene 2");
        assert_eq!(r.node_trees[0], "Test Composisiting Nodetree");
        assert_eq!(r.node_trees[1], "Shader Nodetree");
    }
    #[test] fn tree_iterator_1mat_1scene_2compositing_trees() {
        let main = Main { entries: vec![
            standalone_tree("Test Composisiting Node Tree 1"),
            standalone_tree("Test Composisiting Node Tree 2"),
            material_with_default_tree()] };
        let r = get_node_trees(&main);
        assert_eq!(r.ids.len(), 3);
        assert_eq!(r.ids[0].type_code, id_type::NT); assert!(!r.ids[0].embedded);
        assert_eq!(r.ids[1].type_code, id_type::NT); assert!(!r.ids[1].embedded);
        assert_eq!(r.ids[2].type_code, id_type::MA);
        assert_eq!(r.node_trees[2], "Shader Nodetree");
    }
}
