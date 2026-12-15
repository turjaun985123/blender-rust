//! Rust mirror of upstream `intern/cycles/scene/procedural.h`.
//! A procedural is an abstract node creating other nodes before render,
//! owning everything it creates (owner id on each owned record).

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/procedural.h";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";
pub const PROCEDURAL_NODE_TYPE: &str = "procedural_base";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnedNode { pub id: u64, pub kind: String, pub owner: Option<u64> }

#[derive(Clone, Debug, Default)]
pub struct ProceduralScene { pub generated_kinds: Vec<String> }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress { pub cancelled: bool }

pub trait Procedural {
    fn id(&self) -> u64;
    fn generate(&mut self, scene: &mut ProceduralScene, progress: &mut Progress);
    fn owned_nodes(&self) -> &[OwnedNode];
    fn owned_nodes_mut(&mut self) -> &mut Vec<OwnedNode>;
    fn create_node(&mut self, kind: &str) -> u64 {
        let id = self.owned_nodes().iter().map(|n| n.id + 1).max().unwrap_or(0);
        let owner = self.id();
        self.owned_nodes_mut().push(OwnedNode {
            id, kind: kind.to_string(), owner: Some(owner) });
        id
    }
    fn delete_node(&mut self, id: u64) -> bool {
        let owner = self.id();
        let nodes = self.owned_nodes_mut();
        if let Some(pos) = nodes.iter().position(|n| n.id == id) {
            assert_eq!(nodes[pos].owner, Some(owner), "node not owned by procedural");
            nodes.remove(pos);
            true
        } else { false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProceduralManager { pub need_update: bool }
impl Default for ProceduralManager {
    fn default() -> Self { Self { need_update: true } }
}
impl ProceduralManager {
    pub fn new() -> Self { Self::default() }
    pub fn tag_update(&mut self) { self.need_update = true; }
    pub fn need_update(&self) -> bool { self.need_update }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Demo { nodes: Vec<OwnedNode> }
    impl Procedural for Demo {
        fn id(&self) -> u64 { 42 }
        fn generate(&mut self, scene: &mut ProceduralScene, _p: &mut Progress) {
            self.create_node("mesh");
            scene.generated_kinds.push("mesh".to_string());
        }
        fn owned_nodes(&self) -> &[OwnedNode] { &self.nodes }
        fn owned_nodes_mut(&mut self) -> &mut Vec<OwnedNode> { &mut self.nodes }
    }
    #[test]
    fn create_and_delete_owned() {
        let mut demo = Demo { nodes: Vec::new() };
        let id = demo.create_node("object");
        assert_eq!(demo.owned_nodes()[0].owner, Some(42));
        assert!(demo.delete_node(id));
        assert!(!demo.delete_node(id));
    }
    #[test]
    fn manager_starts_dirty() { assert!(ProceduralManager::new().need_update()); }
}
