//! Rust port of `intern/cycles/bvh/params.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/params.h";
pub const ORIGINAL_LINES: u32 = 325;
pub const STATUS: &str = "written";

/// Bounding box stand-in (min/max corners).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl BoundBox {
    pub fn empty() -> Self {
        Self { min: [f32::INFINITY; 3], max: [f32::NEG_INFINITY; 3] }
    }
    pub fn center(&self) -> [f32; 3] {
        [
            0.5 * (self.min[0] + self.max[0]),
            0.5 * (self.min[1] + self.max[1]),
            0.5 * (self.min[2] + self.max[2]),
        ]
    }
    pub fn safe_area(&self) -> f32 {
        let s = [self.max[0] - self.min[0], self.max[1] - self.min[1], self.max[2] - self.min[2]];
        if s.iter().any(|v| !v.is_finite() || *v < 0.0) {
            return 0.0;
        }
        2.0 * (s[0] * s[1] + s[1] * s[2] + s[2] * s[0])
    }
    pub fn grow(&mut self, other: &BoundBox) {
        for i in 0..3 {
            self.min[i] = self.min[i].min(other.min[i]);
            self.max[i] = self.max[i].max(other.max[i]);
        }
    }
    pub fn intersect(&mut self, other: &BoundBox) {
        for i in 0..3 {
            self.min[i] = self.min[i].max(other.min[i]);
            self.max[i] = self.max[i].min(other.max[i]);
        }
    }
}

/// BVH tree layout (width in children per node).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
pub enum BvhLayout {
    Bvh2 = 1 << 1,
    Bvh4 = 1 << 2,
    Bvh8 = 1 << 3,
}

pub type BvhLayoutMask = i32;

pub fn bvh_layout_name(layout: BvhLayout) -> &'static str {
    match layout {
        BvhLayout::Bvh2 => "BVH2",
        BvhLayout::Bvh4 => "BVH4",
        BvhLayout::Bvh8 => "BVH8",
    }
}

/// Dynamic BVHs support geometry updates; static ones need a rebuild
/// but render fastest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BvhType {
    Dynamic = 0,
    Static = 1,
}

pub const BVH_NUM_TYPES: i32 = 2;

/// Build parameters with the original defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct BvhParams {
    pub use_spatial_split: bool,
    pub spatial_split_alpha: f32,
    pub unaligned_split_threshold: f32,
    pub sah_node_cost: f32,
    pub sah_primitive_cost: f32,
    pub min_leaf_size: i32,
    pub max_triangle_leaf_size: i32,
    pub max_motion_triangle_leaf_size: i32,
    pub max_curve_leaf_size: i32,
    pub max_motion_curve_leaf_size: i32,
    pub max_point_leaf_size: i32,
    pub max_motion_point_leaf_size: i32,
    pub top_level: bool,
    pub bvh_layout: BvhLayout,
    pub use_unaligned_nodes: bool,
    pub use_compact_structure: bool,
    pub num_motion_triangle_steps: i32,
    pub num_motion_curve_steps: i32,
    pub num_motion_point_steps: i32,
    pub bvh_type: i32,
    pub curve_subdivisions: i32,
}

impl BvhParams {
    pub const MAX_DEPTH: i32 = 64;
    pub const MAX_SPATIAL_DEPTH: i32 = 48;
    pub const NUM_SPATIAL_BINS: usize = 32;

    pub fn cost(&self, num_nodes: i32, num_primitives: i32) -> f32 {
        self.node_cost(num_nodes) + self.primitive_cost(num_primitives)
    }
    pub fn primitive_cost(&self, n: i32) -> f32 {
        n as f32 * self.sah_primitive_cost
    }
    pub fn node_cost(&self, n: i32) -> f32 {
        n as f32 * self.sah_node_cost
    }
    pub fn small_enough_for_leaf(&self, size: i32, level: i32) -> bool {
        size <= self.min_leaf_size || level >= Self::MAX_DEPTH
    }
    pub fn use_motion_steps(&self) -> bool {
        self.num_motion_curve_steps > 0
            || self.num_motion_triangle_steps > 0
            || self.num_motion_point_steps > 0
    }
    /// Requested layout when supported, else the widest supported
    /// layout below it (falling back to BVH2).
    pub fn best_bvh_layout(requested: BvhLayout, supported: BvhLayoutMask) -> BvhLayout {
        for layout in [BvhLayout::Bvh8, BvhLayout::Bvh4, BvhLayout::Bvh2] {
            if layout <= requested && supported & layout as i32 != 0 {
                return layout;
            }
        }
        BvhLayout::Bvh2
    }
}

impl Default for BvhParams {
    fn default() -> Self {
        Self {
            use_spatial_split: true,
            spatial_split_alpha: 1e-5,
            unaligned_split_threshold: 0.7,
            sah_node_cost: 1.0,
            sah_primitive_cost: 1.0,
            min_leaf_size: 1,
            max_triangle_leaf_size: 8,
            max_motion_triangle_leaf_size: 8,
            max_curve_leaf_size: 1,
            max_motion_curve_leaf_size: 4,
            max_point_leaf_size: 8,
            max_motion_point_leaf_size: 8,
            top_level: false,
            bvh_layout: BvhLayout::Bvh2,
            use_unaligned_nodes: false,
            use_compact_structure: false,
            num_motion_triangle_steps: 0,
            num_motion_curve_steps: 0,
            num_motion_point_steps: 0,
            bvh_type: 0,
            curve_subdivisions: 4,
        }
    }
}

/// Reference to one primitive during build. The original packs the
/// primitive index/object into the box w lanes; here they are plain
/// fields with the same accessors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhReference {
    bounds: BoundBox,
    prim_index: i32,
    prim_object: i32,
    prim_type: u32,
    time_from: f32,
    time_to: f32,
}

impl BvhReference {
    pub fn new(
        bounds: BoundBox,
        prim_index: i32,
        prim_object: i32,
        prim_type: u32,
        time_from: f32,
        time_to: f32,
    ) -> Self {
        Self { bounds, prim_index, prim_object, prim_type, time_from, time_to }
    }
    pub fn bounds(&self) -> BoundBox {
        self.bounds
    }
    pub fn set_bounds(&mut self, bounds: BoundBox) {
        self.bounds = bounds;
    }
    pub fn prim_index(&self) -> i32 {
        self.prim_index
    }
    pub fn prim_object(&self) -> i32 {
        self.prim_object
    }
    pub fn prim_type(&self) -> u32 {
        self.prim_type
    }
    pub fn time_from(&self) -> f32 {
        self.time_from
    }
    pub fn time_to(&self) -> f32 {
        self.time_to
    }
}

/// Build range: bounds, centroid bounds, and a slice of the reference
/// array identified by start/size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhRange {
    bounds: BoundBox,
    cent_bounds: BoundBox,
    start: i32,
    size: i32,
}

impl Default for BvhRange {
    fn default() -> Self {
        Self { bounds: BoundBox::empty(), cent_bounds: BoundBox::empty(), start: 0, size: 0 }
    }
}

impl BvhRange {
    pub fn new(bounds: BoundBox, start: i32, size: i32) -> Self {
        Self { bounds, cent_bounds: BoundBox::empty(), start, size }
    }
    pub fn with_cent_bounds(bounds: BoundBox, cent_bounds: BoundBox, start: i32, size: i32) -> Self {
        Self { bounds, cent_bounds, start, size }
    }
    pub fn set_start(&mut self, start: i32) {
        self.start = start;
    }
    pub fn bounds(&self) -> BoundBox {
        self.bounds
    }
    pub fn cent_bounds(&self) -> BoundBox {
        self.cent_bounds
    }
    pub fn start(&self) -> i32 {
        self.start
    }
    pub fn size(&self) -> i32 {
        self.size
    }
    pub fn end(&self) -> i32 {
        self.start + self.size
    }
}

/// One spatial-split histogram bin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhSpatialBin {
    pub bounds: BoundBox,
    pub enter: i32,
    pub exit: i32,
}

impl Default for BvhSpatialBin {
    fn default() -> Self {
        Self { bounds: BoundBox::empty(), enter: 0, exit: 0 }
    }
}

/// Thread-local scratch for spatial splitting, preallocated to avoid
/// allocation churn during the split sweep.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BvhSpatialStorage {
    pub right_bounds: Vec<BoundBox>,
    pub bins: [[BvhSpatialBin; BvhParams::NUM_SPATIAL_BINS]; 3],
    pub new_references: Vec<BvhReference>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_costs() {
        let p = BvhParams::default();
        assert!(p.use_spatial_split);
        assert_eq!(p.max_curve_leaf_size, 1);
        assert_eq!(p.cost(2, 3), 5.0);
        assert!(p.small_enough_for_leaf(1, 0));
        assert!(p.small_enough_for_leaf(100, BvhParams::MAX_DEPTH));
        assert!(!p.use_motion_steps());
    }
    #[test]
    fn best_layout_falls_back_down() {
        let mask = BvhLayout::Bvh2 as i32 | BvhLayout::Bvh4 as i32;
        assert_eq!(BvhParams::best_bvh_layout(BvhLayout::Bvh8, mask), BvhLayout::Bvh4);
        assert_eq!(BvhParams::best_bvh_layout(BvhLayout::Bvh2, 0), BvhLayout::Bvh2);
        assert_eq!(bvh_layout_name(BvhLayout::Bvh4), "BVH4");
    }
    #[test]
    fn reference_and_range_accessors() {
        let b = BoundBox { min: [0.0; 3], max: [2.0; 3] };
        let r = BvhReference::new(b, 5, 6, 1, 0.25, 0.75);
        assert_eq!((r.prim_index(), r.prim_object(), r.prim_type()), (5, 6, 1));
        let mut range = BvhRange::new(b, 10, 4);
        assert_eq!(range.end(), 14);
        range.set_start(0);
        assert_eq!(range.start(), 0);
        let storage = BvhSpatialStorage::default();
        assert_eq!(storage.bins[2].len(), 32);
    }
}
