//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_compute_context_cache.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! `ComputeContextCache`: memoizes compute contexts by their parent and
//! the node/zone that created them, so repeated evaluation reuses the
//! same context identity (and its hash) instead of rebuilding it.
//! Omission: contexts are stored as hash+kind records, not the full
//! `ComputeContext` objects of `BKE_compute_contexts_hh`.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_compute_context_cache.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 114;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ComputeContextKind {
    DataBlock, GeometryNodesModifier, SceneCompositorEffect, Operator,
    Shader, GroupNode, SimulationZone, RepeatZone,
    ForeachGeometryElementZone, EvaluateClosure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ComputeContextKey {
    pub parent_hash: u64,
    pub kind: ComputeContextKind,
    /// Node / modifier / data-block identifier within the parent.
    pub owner: u64,
    /// Extra discriminator (iteration, element index, closure id...).
    pub sub_id: i64,
}
impl ComputeContextKey {
    pub fn hash(&self) -> u64 {
        let mut h = self.parent_hash ^ 0xcbf2_9ce4_8422_2325;
        let mut mix = |v: u64| { h ^= v; h = h.wrapping_mul(0x0000_0100_0000_01b3); };
        mix(self.kind as u64 + 1);
        mix(self.owner);
        mix(self.sub_id as u64);
        h
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CachedContext { pub hash: u64, pub kind: ComputeContextKind, pub owner: u64 }

#[derive(Clone, Debug, Default)]
pub struct ComputeContextCache {
    entries: HashMap<ComputeContextKey, CachedContext>,
}
impl ComputeContextCache {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
    pub fn clear(&mut self) { self.entries.clear(); }

    fn get_or_insert(&mut self, key: ComputeContextKey) -> CachedContext {
        *self.entries.entry(key).or_insert_with(|| CachedContext {
            hash: key.hash(), kind: key.kind, owner: key.owner })
    }
    pub fn for_data_block(&mut self, data_block: u64) -> CachedContext {
        self.get_or_insert(ComputeContextKey { parent_hash: 0,
            kind: ComputeContextKind::DataBlock, owner: data_block, sub_id: 0 })
    }
    pub fn for_geometry_nodes_modifier(&mut self, parent: u64, modifier: u64) -> CachedContext {
        self.get_or_insert(ComputeContextKey { parent_hash: parent,
            kind: ComputeContextKind::GeometryNodesModifier, owner: modifier, sub_id: 0 })
    }
    pub fn for_scene_compositor_effect(&mut self, parent: u64, effect: u64) -> CachedContext {
        self.get_or_insert(ComputeContextKey { parent_hash: parent,
            kind: ComputeContextKind::SceneCompositorEffect, owner: effect, sub_id: 0 })
    }
    pub fn for_operator(&mut self, parent: u64, operator: u64) -> CachedContext {
        self.get_or_insert(ComputeContextKey { parent_hash: parent,
            kind: ComputeContextKind::Operator, owner: operator, sub_id: 0 })
    }
    pub fn for_shader(&mut self, parent: u64, shader: u64) -> CachedContext {
        self.get_or_insert(ComputeContextKey { parent_hash: parent,
            kind: ComputeContextKind::Shader, owner: shader, sub_id: 0 })
    }
    pub fn for_group_node(&mut self, parent: u64, node: u64) -> CachedContext {
        self.get_or_insert(ComputeContextKey { parent_hash: parent,
            kind: ComputeContextKind::GroupNode, owner: node, sub_id: 0 })
    }
    pub fn for_simulation_zone(&mut self, parent: u64, node: u64) -> CachedContext {
        self.get_or_insert(ComputeContextKey { parent_hash: parent,
            kind: ComputeContextKind::SimulationZone, owner: node, sub_id: 0 })
    }
    pub fn for_repeat_zone(&mut self, parent: u64, node: u64, iteration: i64) -> CachedContext {
        self.get_or_insert(ComputeContextKey { parent_hash: parent,
            kind: ComputeContextKind::RepeatZone, owner: node, sub_id: iteration })
    }
    pub fn for_foreach_geometry_element_zone(&mut self, parent: u64, node: u64,
        element_index: i64) -> CachedContext {
        self.get_or_insert(ComputeContextKey { parent_hash: parent,
            kind: ComputeContextKind::ForeachGeometryElementZone,
            owner: node, sub_id: element_index })
    }
    pub fn for_evaluate_closure(&mut self, parent: u64, closure: u64) -> CachedContext {
        self.get_or_insert(ComputeContextKey { parent_hash: parent,
            kind: ComputeContextKind::EvaluateClosure, owner: closure, sub_id: 0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn memoizes() {
        let mut cache = ComputeContextCache::new();
        let a = cache.for_group_node(10, 5);
        let b = cache.for_group_node(10, 5);
        assert_eq!(a, b);
        assert_eq!(cache.len(), 1);
        let c = cache.for_repeat_zone(a.hash, 5, 1);
        let d = cache.for_repeat_zone(a.hash, 5, 2);
        assert_ne!(c.hash, d.hash);
        assert_eq!(cache.len(), 3);
    }
}
