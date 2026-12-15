//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_geometry_nodes_gizmos_transforms.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Node gizmo identity and per-gizmo edit-hint transforms.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_geometry_nodes_gizmos_transforms.hh";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

use std::collections::HashMap;
use std::hash::{Hash, Hasher};

pub type Float4x4 = [[f32; 4]; 4];
pub const IDENTITY_4X4: Float4x4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];

/// A gizmo node in a specific compute context; only the context hash is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeGizmoId {
    pub compute_context_hash: u64,
    pub node_id: i32,
}
impl NodeGizmoId {
    pub fn new(compute_context_hash: u64, node_id: i32) -> Self {
        Self { compute_context_hash, node_id }
    }
    pub fn hash(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        Hash::hash(self, &mut h);
        h.finish()
    }
}

#[derive(Clone, Debug, Default)]
pub struct GizmoEditHints {
    pub gizmo_transforms: HashMap<NodeGizmoId, Float4x4>,
}
impl GizmoEditHints {
    pub fn new() -> Self { Self::default() }
    pub fn is_empty(&self) -> bool { self.gizmo_transforms.is_empty() }
    pub fn len(&self) -> usize { self.gizmo_transforms.len() }
    pub fn set_transform(&mut self, id: NodeGizmoId, transform: Float4x4) {
        self.gizmo_transforms.insert(id, transform);
    }
    /// Transform for a gizmo, identity when no hint was recorded.
    pub fn transform(&self, id: NodeGizmoId) -> Float4x4 {
        self.gizmo_transforms.get(&id).copied().unwrap_or(IDENTITY_4X4)
    }
    pub fn remove(&mut self, id: NodeGizmoId) -> Option<Float4x4> {
        self.gizmo_transforms.remove(&id)
    }
    pub fn clear(&mut self) { self.gizmo_transforms.clear(); }
    pub fn merge_from(&mut self, other: &GizmoEditHints) {
        for (id, t) in &other.gizmo_transforms { self.gizmo_transforms.insert(*id, *t); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hints_round_trip() {
        let mut hints = GizmoEditHints::new();
        let id = NodeGizmoId::new(42, 7);
        assert_eq!(hints.transform(id), IDENTITY_4X4);
        let mut m = IDENTITY_4X4; m[3][0] = 2.0;
        hints.set_transform(id, m);
        assert_eq!(hints.transform(id)[3][0], 2.0);
        assert_ne!(id.hash(), NodeGizmoId::new(42, 8).hash());
        assert!(hints.remove(id).is_some() && hints.is_empty());
    }
}
