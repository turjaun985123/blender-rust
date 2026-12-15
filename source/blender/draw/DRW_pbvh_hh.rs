//! Rust mirror of `source/blender/draw/DRW_pbvh.hh` (PBVH draw cache API).
//! CPU-mirror: attribute-request descriptors and draw-cache trait over
//! stand-in handles. No GPU batches are built.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/DRW_pbvh.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 86;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Batch(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Object(pub u64);
/// Nodes to update; calls within one viewport draw use the same mask.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct IndexMask(pub Vec<u32>);

/// `bke::AttrDomain` forward declaration (int8-backed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i8)]
pub enum AttrDomain { Point = 0, Edge = 1, Face = 2, Corner = 3, Curve = 4, Instance = 5 }

/// Built-in attribute requests (int8-backed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum CustomRequest { Position = 0, Normal = 1, Mask = 2, FaceSet = 3 }

impl CustomRequest {
    pub const ALL: [CustomRequest; 4] = [
        CustomRequest::Position, CustomRequest::Normal,
        CustomRequest::Mask, CustomRequest::FaceSet,
    ];
    pub fn name(self) -> &'static str {
        match self {
            CustomRequest::Position => "position",
            CustomRequest::Normal => "normal",
            CustomRequest::Mask => "mask",
            CustomRequest::FaceSet => "face_set",
        }
    }
}

pub type GenericRequest = String;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AttributeRequest {
    Custom(CustomRequest),
    Generic(GenericRequest),
}

impl AttributeRequest {
    pub fn is_custom(&self) -> bool { matches!(self, AttributeRequest::Custom(_)) }
    pub fn name(&self) -> &str {
        match self {
            AttributeRequest::Custom(c) => c.name(),
            AttributeRequest::Generic(g) => g.as_str(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ViewportRequest {
    pub attributes: Vec<AttributeRequest>,
    pub use_coarse_grids: bool,
}

impl ViewportRequest {
    pub fn new(attributes: Vec<AttributeRequest>, use_coarse_grids: bool) -> Self {
        Self { attributes, use_coarse_grids }
    }
    pub fn hash(&self) -> u64 {
        let mut h = DefaultHasher::new();
        Hash::hash(self, &mut h);
        h.finish()
    }
    pub fn requests(&self, custom: CustomRequest) -> bool {
        self.attributes.contains(&AttributeRequest::Custom(custom))
    }
}

/// `draw::pbvh::DrawCache`: prepare tris/lines batches for one attribute
/// combination; material index is uniform per node (BVH build guarantee).
pub trait DrawCache {
    fn ensure_tris_batches(&mut self, object: Object, request: &ViewportRequest,
        nodes_to_update: &IndexMask) -> &[Batch];
    fn ensure_lines_batches(&mut self, object: Object, request: &ViewportRequest,
        nodes_to_update: &IndexMask) -> &[Batch];
    fn ensure_material_indices(&mut self, object: Object) -> &[i32];
}

#[derive(Debug, Default)]
pub struct StandInDrawCache {
    tris: Vec<Batch>,
    lines: Vec<Batch>,
    material_indices: Vec<i32>,
    cached_request_hash: Option<u64>,
    next_batch: u64,
    pub rebuild_count: u32,
}

impl StandInDrawCache {
    pub fn new() -> Self { Self::default() }
    fn rebuild_if_needed(&mut self, request: &ViewportRequest, nodes: &IndexMask) {
        let hash = request.hash();
        if self.cached_request_hash == Some(hash) && nodes.0.is_empty() { return; }
        self.cached_request_hash = Some(hash);
        self.rebuild_count += 1;
        let count = nodes.0.len().max(1);
        self.tris.clear();
        self.lines.clear();
        for _ in 0..count {
            self.next_batch += 1;
            self.tris.push(Batch(self.next_batch));
            self.next_batch += 1;
            self.lines.push(Batch(self.next_batch));
        }
        self.material_indices = vec![0; count];
    }
}

impl DrawCache for StandInDrawCache {
    fn ensure_tris_batches(&mut self, _o: Object, r: &ViewportRequest,
        n: &IndexMask) -> &[Batch] {
        self.rebuild_if_needed(r, n);
        &self.tris
    }
    fn ensure_lines_batches(&mut self, _o: Object, r: &ViewportRequest,
        n: &IndexMask) -> &[Batch] {
        self.rebuild_if_needed(r, n);
        &self.lines
    }
    fn ensure_material_indices(&mut self, _o: Object) -> &[i32] {
        &self.material_indices
    }
}

/// `ensure_draw_data`: create cache in slot if absent, return it.
pub fn ensure_draw_data(slot: &mut Option<StandInDrawCache>) -> &mut StandInDrawCache {
    slot.get_or_insert_with(StandInDrawCache::new)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn request_and_reuse() {
        let req = ViewportRequest::new(vec![
            AttributeRequest::Custom(CustomRequest::Position),
            AttributeRequest::Generic("color".to_string())], false);
        assert!(req.requests(CustomRequest::Position));
        assert_eq!(req.hash(), req.clone().hash());
        let mut slot = None;
        let cache = ensure_draw_data(&mut slot);
        assert_eq!(cache.ensure_tris_batches(Object(1), &req, &IndexMask(vec![0, 1])).len(), 2);
        let rebuilds = cache.rebuild_count;
        let _ = cache.ensure_lines_batches(Object(1), &req, &IndexMask::default());
        assert_eq!(cache.rebuild_count, rebuilds);
        assert_eq!(cache.ensure_material_indices(Object(1)).len(), 2);
    }
}
