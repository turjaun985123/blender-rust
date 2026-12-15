//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_compute_contexts.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Concrete compute contexts: the chain of scopes (data block, modifier,
//! group node, zones, closure evaluation...) a node executes inside.
//! Each context hashes itself from its parent so caches keyed by hash
//! distinguish the same node reached through different paths.
//! Omission: node-tree pointers are ids; no lazy-function graph access.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_compute_contexts.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 282;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ComputeContextKind {
    DataBlock, GeometryNodesModifier, SceneCompositorEffect, Node,
    GroupNode, SimulationZone, RepeatZone, ForeachGeometryElementZone,
    EvaluateClosure, ClosureToList, Operator, Shader,
}

fn mix(parent: u64, kind: ComputeContextKind, owner: u64, sub: i64) -> u64 {
    let mut h = parent ^ 0xcbf2_9ce4_8422_2325;
    for v in [kind as u64 + 1, owner, sub as u64] {
        h ^= v;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// One link in a compute-context chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputeContext {
    pub kind: ComputeContextKind,
    pub owner: u64,
    pub sub_id: i64,
    pub parent: Option<Box<ComputeContext>>,
    hash: u64,
}
impl ComputeContext {
    fn root(kind: ComputeContextKind, owner: u64) -> Self {
        Self { kind, owner, sub_id: 0, parent: None, hash: mix(0, kind, owner, 0) }
    }
    fn child(&self, kind: ComputeContextKind, owner: u64, sub_id: i64) -> Self {
        Self { kind, owner, sub_id,
               hash: mix(self.hash, kind, owner, sub_id),
               parent: Some(Box::new(self.clone())) }
    }
    pub fn hash(&self) -> u64 { self.hash }
    pub fn parent_hash(&self) -> u64 { self.parent.as_ref().map_or(0, |p| p.hash) }
    pub fn depth(&self) -> usize {
        1 + self.parent.as_ref().map_or(0, |p| p.depth())
    }
    /// True when `other` appears in this context's ancestry (same hash),
    /// which is how recursive group/closure evaluation is detected.
    pub fn is_recursive(&self, other: &ComputeContext) -> bool {
        self.hash == other.hash
            || self.parent.as_ref().map_or(false, |p| p.is_recursive(other))
    }
    pub fn ancestors(&self) -> Vec<(ComputeContextKind, u64)> {
        let mut out = vec![(self.kind, self.owner)];
        let mut cur = &self.parent;
        while let Some(p) = cur { out.push((p.kind, p.owner)); cur = &p.parent; }
        out
    }
    pub fn find_ancestor(&self, kind: ComputeContextKind) -> Option<&ComputeContext> {
        if self.kind == kind { return Some(self); }
        self.parent.as_ref().and_then(|p| p.find_ancestor(kind))
    }

    // Constructors mirroring the upstream context classes.
    pub fn data_block(id: u64) -> Self { Self::root(ComputeContextKind::DataBlock, id) }
    pub fn geometry_nodes_modifier(&self, modifier: u64) -> Self {
        self.child(ComputeContextKind::GeometryNodesModifier, modifier, 0)
    }
    pub fn scene_compositor_effect(&self, effect: u64) -> Self {
        self.child(ComputeContextKind::SceneCompositorEffect, effect, 0)
    }
    pub fn node(&self, node: u64) -> Self { self.child(ComputeContextKind::Node, node, 0) }
    pub fn group_node(&self, node: u64) -> Self {
        self.child(ComputeContextKind::GroupNode, node, 0)
    }
    pub fn simulation_zone(&self, node: u64) -> Self {
        self.child(ComputeContextKind::SimulationZone, node, 0)
    }
    pub fn repeat_zone(&self, node: u64, iteration: i64) -> Self {
        self.child(ComputeContextKind::RepeatZone, node, iteration)
    }
    pub fn foreach_geometry_element_zone(&self, node: u64, element: i64) -> Self {
        self.child(ComputeContextKind::ForeachGeometryElementZone, node, element)
    }
    pub fn evaluate_closure(&self, closure: u64) -> Self {
        self.child(ComputeContextKind::EvaluateClosure, closure, 0)
    }
    pub fn closure_to_list(&self, node: u64) -> Self {
        self.child(ComputeContextKind::ClosureToList, node, 0)
    }
    pub fn operator(&self, operator: u64) -> Self {
        self.child(ComputeContextKind::Operator, operator, 0)
    }
    pub fn shader(&self, shader: u64) -> Self {
        self.child(ComputeContextKind::Shader, shader, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chain_hashes() {
        let root = ComputeContext::data_block(1);
        let a = root.geometry_nodes_modifier(2).group_node(3);
        let b = root.geometry_nodes_modifier(9).group_node(3);
        assert_ne!(a.hash(), b.hash(), "same node, different path");
        assert_eq!(a.depth(), 3);
        assert!(a.is_recursive(&root));
        assert_eq!(a.find_ancestor(ComputeContextKind::GeometryNodesModifier)
            .unwrap().owner, 2);
        let r1 = a.repeat_zone(4, 1);
        let r2 = a.repeat_zone(4, 2);
        assert_ne!(r1.hash(), r2.hash());
    }
}
