//! Rust port of `intern/cycles/bvh/bvh.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/bvh.h";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written";

/// Alignment (bytes) used when allocating packed BVH node storage.
pub const BVH_ALIGN: usize = 4096;
/// Number of triangles packed into one triangle node.
pub const TRI_NODE_SIZE: usize = 3;

/// Stand-in for the build parameters carried by every BVH flavour.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BvhParamsStandIn {
    pub top_level: bool,
    pub layout_mask: i32,
    pub use_spatial_split: bool,
    pub use_compact_structure: bool,
}

/// One packed node slot: four 32-bit lanes, mirroring the int4 lanes the
/// device traversal reads (two boxes plus child/prim indices over 4 slots).
pub type PackedLane = [i32; 4];

/// BVH in the exact layout uploaded for device traversal.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackedBvh {
    pub nodes: Vec<PackedLane>,
    pub leaf_nodes: Vec<PackedLane>,
    /// Object index -> BVH node index, for instances.
    pub object_node: Vec<i32>,
    pub prim_type: Vec<i32>,
    pub prim_visibility: Vec<u32>,
    /// BVH primitive index -> true primitive index (-1 for instances);
    /// primitives may repeat because of spatial splits.
    pub prim_index: Vec<i32>,
    pub prim_object: Vec<i32>,
    /// Time range (from, to) of each BVH primitive.
    pub prim_time: Vec<[f32; 2]>,
    pub root_index: i32,
}

impl PackedBvh {
    pub fn new() -> Self {
        Self::default()
    }
    /// Number of traversal nodes; each node occupies four lanes.
    pub fn node_count(&self) -> usize {
        self.nodes.len() / 4
    }
    pub fn prim_count(&self) -> usize {
        self.prim_index.len()
    }
    /// True when every per-primitive array agrees in length.
    pub fn prim_arrays_consistent(&self) -> bool {
        let n = self.prim_index.len();
        self.prim_type.len() == n
            && self.prim_visibility.len() == n
            && self.prim_object.len() == n
            && self.prim_time.len() == n
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// Which concrete acceleration structure a BVH instance represents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BvhKind {
    Packed,
    Embree,
    Optix,
    Hiprt,
    Metal,
    Multi,
}

/// Base BVH: parameters plus the geometry/object id lists it was built
/// over. Concrete backends extend this in their own modules.
#[derive(Clone, Debug, PartialEq)]
pub struct Bvh {
    pub params: BvhParamsStandIn,
    pub geometry: Vec<u32>,
    pub objects: Vec<u32>,
    pub kind: BvhKind,
}

impl Bvh {
    pub fn new(params: BvhParamsStandIn, geometry: Vec<u32>, objects: Vec<u32>, kind: BvhKind) -> Self {
        Self { params, geometry, objects, kind }
    }
    /// Swap in fresh geometry/object lists (the default replace behaviour;
    /// multi-BVH forwards this to every sub-BVH instead).
    pub fn replace_geometry(&mut self, geometry: Vec<u32>, objects: Vec<u32>) {
        self.geometry = geometry;
        self.objects = objects;
    }
    pub fn is_top_level(&self) -> bool {
        self.params.top_level
    }
}

/// Factory decision: pick the backend kind for a device flavour. The
/// native creation itself is recorded by the backend modules.
pub fn create_kind(device_supports_embree: bool, hardware_raytracing: Option<BvhKind>) -> BvhKind {
    if let Some(kind) = hardware_raytracing {
        return kind;
    }
    if device_supports_embree {
        BvhKind::Embree
    } else {
        BvhKind::Packed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packed_defaults_and_counts() {
        let mut p = PackedBvh::new();
        assert_eq!(p.root_index, 0);
        p.nodes = vec![[0; 4]; 8];
        assert_eq!(p.node_count(), 2);
        p.prim_index = vec![3, -1];
        assert!(!p.prim_arrays_consistent());
        p.prim_type = vec![0, 0];
        p.prim_visibility = vec![1, 1];
        p.prim_object = vec![0, 1];
        p.prim_time = vec![[0.0, 1.0]; 2];
        assert!(p.prim_arrays_consistent());
        p.clear();
        assert_eq!(p.prim_count(), 0);
    }
    #[test]
    fn replace_geometry_swaps_lists() {
        let mut b = Bvh::new(BvhParamsStandIn::default(), vec![1], vec![2], BvhKind::Packed);
        b.replace_geometry(vec![7, 8], vec![9]);
        assert_eq!(b.geometry, vec![7, 8]);
        assert_eq!(create_kind(true, None), BvhKind::Embree);
        assert_eq!(create_kind(true, Some(BvhKind::Optix)), BvhKind::Optix);
    }
}
