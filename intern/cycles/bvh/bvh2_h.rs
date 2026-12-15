//! Binary BVH declaration: packed node layout constants, pack stack entry
//! and the BVH2 state. Own-word mirror; packing/refit bodies in bvh2_cpp.
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/bvh2.h";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written";

pub const BVH_NODE_SIZE: usize = 4;        // float4s per aligned node
pub const BVH_NODE_LEAF_SIZE: usize = 1;   // float4s per leaf node
pub const BVH_UNALIGNED_NODE_SIZE: usize = 7;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Vec3, pub max: Vec3 }
impl BoundBox {
    pub fn empty() -> Self { Self { min: Vec3 { x: f32::INFINITY, y: f32::INFINITY, z: f32::INFINITY },
        max: Vec3 { x: f32::NEG_INFINITY, y: f32::NEG_INFINITY, z: f32::NEG_INFINITY } } }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub origin: Vec3, pub scale: Vec3 }

/// Tree node before packing (stand-in for the build tree).
#[derive(Clone, Debug, PartialEq)]
pub enum BvhNode {
    Leaf { start: usize, end: usize, bounds: BoundBox, visibility: u32 },
    Inner { bounds: BoundBox, visibility: u32, left: Box<BvhNode>, right: Box<BvhNode> },
}
impl BvhNode {
    pub fn bounds(&self) -> BoundBox {
        match self { Self::Leaf { bounds, .. } | Self::Inner { bounds, .. } => *bounds }
    }
    pub fn visibility(&self) -> u32 {
        match self { Self::Leaf { visibility, .. } | Self::Inner { visibility, .. } => *visibility }
    }
    pub fn is_leaf(&self) -> bool { matches!(self, Self::Leaf { .. }) }
}
pub type LeafNode = BvhNode;

/// One node awaiting packing, with its slot in the packed array.
/// Negative indices encode leaves in the packed child references.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BvhStackEntry { pub node_id: usize, pub idx: i32, pub is_leaf: bool }
impl BvhStackEntry {
    pub fn new(node_id: usize, idx: i32, is_leaf: bool) -> Self { Self { node_id, idx, is_leaf } }
    /// Child reference as stored in a packed parent: leaves are negated
    /// (offset by one so slot 0 stays distinguishable).
    pub fn encode_idx(&self) -> i32 {
        if self.is_leaf { -(self.idx + 1) } else { self.idx }
    }
    pub fn decode_idx(encoded: i32) -> (i32, bool) {
        if encoded < 0 { (-encoded - 1, true) } else { (encoded, false) }
    }
}

/// Packed arrays handed to the kernel/device.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackedBvh {
    pub nodes: Vec<[f32; 4]>,
    pub leaf_nodes: Vec<[f32; 4]>,
    pub prim_type: Vec<i32>,
    pub prim_index: Vec<i32>,
    pub prim_object: Vec<i32>,
    pub prim_time: Vec<[f32; 2]>,
    pub instances: Vec<i32>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhParams { pub use_unaligned_nodes: bool, pub max_leaf_size: usize }
impl Default for BvhParams {
    fn default() -> Self { Self { use_unaligned_nodes: false, max_leaf_size: 1 } }
}
#[derive(Clone, Debug, Default)] pub struct Progress { pub fraction: f64 }
#[derive(Clone, Debug, Default)] pub struct Stats { pub num_nodes: usize, pub num_leaves: usize }

#[derive(Clone, Debug)]
pub struct Bvh2 {
    pub params: BvhParams,
    pub num_geometry: usize,
    pub num_objects: usize,
    pub pack: PackedBvh,
    pub root: Option<BvhNode>,
}
impl Bvh2 {
    pub fn new(params: BvhParams, num_geometry: usize, num_objects: usize) -> Self {
        Self { params, num_geometry, num_objects, pack: PackedBvh::default(), root: None }
    }
    pub fn node_stride(&self) -> usize {
        if self.params.use_unaligned_nodes { BVH_UNALIGNED_NODE_SIZE } else { BVH_NODE_SIZE }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn leaf_encoding_round_trips() {
        for idx in [0, 1, 17] {
            let e = BvhStackEntry::new(0, idx, true);
            assert_eq!(BvhStackEntry::decode_idx(e.encode_idx()), (idx, true));
            let e = BvhStackEntry::new(0, idx, false);
            assert_eq!(BvhStackEntry::decode_idx(e.encode_idx()), (idx, false));
        }
    }
}
