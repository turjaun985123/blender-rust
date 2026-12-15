//! Rust port of `intern/cycles/bvh/split.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/split.h";
pub const ORIGINAL_LINES: u32 = 234;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl BoundBox {
    pub fn empty() -> Self {
        Self { min: [f32::INFINITY; 3], max: [f32::NEG_INFINITY; 3] }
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhReference {
    pub bounds: BoundBox,
    pub prim_index: i32,
    pub prim_object: i32,
    pub prim_type: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhRange {
    pub bounds: BoundBox,
    pub start: i32,
    pub size: i32,
}

impl BvhRange {
    pub fn end(&self) -> i32 {
        self.start + self.size
    }
}

/// Object split candidate: best SAH, split dimension, left count and
/// the two child bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhObjectSplit {
    pub sah: f32,
    pub dim: usize,
    pub num_left: i32,
    pub left_bounds: BoundBox,
    pub right_bounds: BoundBox,
}

impl Default for BvhObjectSplit {
    fn default() -> Self {
        Self {
            sah: f32::MAX,
            dim: 0,
            num_left: 0,
            left_bounds: BoundBox::empty(),
            right_bounds: BoundBox::empty(),
        }
    }
}

/// Spatial split candidate: best SAH, dimension and plane position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhSpatialSplit {
    pub sah: f32,
    pub dim: usize,
    pub pos: f32,
}

impl Default for BvhSpatialSplit {
    fn default() -> Self {
        Self { sah: f32::MAX, dim: 0, pos: 0.0 }
    }
}

/// Mixed object/spatial split decision, as assembled by the header's
/// inline constructor: leaf vs object vs spatial SAH, spatial only
/// considered when enabled, depth allows, and child overlap is large
/// enough to be worth clipping primitives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhMixedSplit {
    pub object: BvhObjectSplit,
    pub spatial: BvhSpatialSplit,
    pub leaf_sah: f32,
    pub node_sah: f32,
    pub min_sah: f32,
    pub no_split: bool,
    pub bounds: BoundBox,
}

pub const MAX_SPATIAL_DEPTH: i32 = 48;

impl BvhMixedSplit {
    #[allow(clippy::too_many_arguments)]
    pub fn decide(
        bounds: BoundBox,
        range_size: i32,
        node_cost: f32,
        primitive_cost: f32,
        object: BvhObjectSplit,
        spatial_candidate: BvhSpatialSplit,
        use_spatial_split: bool,
        level: i32,
        spatial_min_overlap: f32,
        within_max_leaf_size: bool,
    ) -> Self {
        let area = bounds.safe_area();
        let leaf_sah = area * range_size as f32 * primitive_cost;
        let node_sah = area * 2.0 * node_cost;
        let mut spatial = BvhSpatialSplit::default();
        if use_spatial_split && level < MAX_SPATIAL_DEPTH {
            let mut overlap = object.left_bounds;
            overlap.intersect(&object.right_bounds);
            if overlap.safe_area() >= spatial_min_overlap {
                spatial = spatial_candidate;
            }
        }
        let min_sah = leaf_sah.min(object.sah).min(spatial.sah);
        let no_split = min_sah == leaf_sah && within_max_leaf_size;
        Self { object, spatial, leaf_sah, node_sah, min_sah, no_split, bounds }
    }

    pub fn uses_spatial(&self, use_spatial_split: bool) -> bool {
        use_spatial_split && self.min_sah == self.spatial.sah
    }
}

/// Which split the mixed decision applies; an empty side from a
/// spatial split falls back to the object split.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitChoice {
    Leaf,
    Object,
    Spatial,
}

pub fn choose_split(mixed: &BvhMixedSplit, use_spatial_split: bool, spatial_left: i32, spatial_right: i32) -> SplitChoice {
    if mixed.no_split {
        return SplitChoice::Leaf;
    }
    if mixed.uses_spatial(use_spatial_split) && spatial_left > 0 && spatial_right > 0 {
        SplitChoice::Spatial
    } else {
        SplitChoice::Object
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bx(max: f32) -> BoundBox {
        BoundBox { min: [0.0; 3], max: [max; 3] }
    }
    #[test]
    fn spatial_gated_by_overlap_and_depth() {
        let object = BvhObjectSplit { sah: 50.0, dim: 0, num_left: 2, left_bounds: bx(2.0), right_bounds: bx(2.0) };
        let spatial = BvhSpatialSplit { sah: 10.0, dim: 1, pos: 1.0 };
        let mixed = BvhMixedSplit::decide(bx(2.0), 4, 1.0, 1.0, object, spatial, true, 0, 1.0, false);
        assert_eq!(choose_split(&mixed, true, 2, 2), SplitChoice::Spatial);
        assert_eq!(choose_split(&mixed, true, 0, 4), SplitChoice::Object);
        let deep = BvhMixedSplit::decide(bx(2.0), 4, 1.0, 1.0, object, spatial, true, MAX_SPATIAL_DEPTH, 1.0, false);
        assert_eq!(deep.spatial.sah, f32::MAX);
    }
    #[test]
    fn leaf_wins_when_cheapest_and_small() {
        let object = BvhObjectSplit { sah: 1000.0, ..Default::default() };
        let mixed = BvhMixedSplit::decide(bx(1.0), 2, 1.0, 1.0, object, BvhSpatialSplit::default(), true, 0, 0.0, true);
        assert!(mixed.no_split);
        assert_eq!(choose_split(&mixed, true, 1, 1), SplitChoice::Leaf);
    }
}
