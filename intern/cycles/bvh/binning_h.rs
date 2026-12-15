//! Object-binning split finder declaration: SAH over regularly spaced
//! centroid bins. Own-word mirror; the search itself is in binning_cpp.
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/binning.h";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub fn splat(v: f32) -> Self { Self { x: v, y: v, z: v } }
    pub fn axis(&self, dim: usize) -> f32 { [self.x, self.y, self.z][dim] }
    pub fn set_axis(&mut self, dim: usize, v: f32) {
        match dim { 0 => self.x = v, 1 => self.y = v, _ => self.z = v }
    }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self { x: self.x+o.x, y: self.y+o.y, z: self.z+o.z } } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self { x: self.x-o.x, y: self.y-o.y, z: self.z-o.z } } }
impl std::ops::Mul<Vec3> for Vec3 { type Output = Self;
    fn mul(self, o: Self) -> Self { Self { x: self.x*o.x, y: self.y*o.y, z: self.z*o.z } } }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Vec3, pub max: Vec3 }
impl BoundBox {
    pub fn empty() -> Self { Self { min: Vec3::splat(f32::INFINITY),
                                   max: Vec3::splat(f32::NEG_INFINITY) } }
    pub fn is_empty(&self) -> bool { self.min.x > self.max.x }
    pub fn grow_point(&mut self, p: Vec3) {
        for d in 0..3 {
            if p.axis(d) < self.min.axis(d) { self.min.set_axis(d, p.axis(d)); }
            if p.axis(d) > self.max.axis(d) { self.max.set_axis(d, p.axis(d)); }
        }
    }
    pub fn grow_box(&mut self, o: &BoundBox) {
        if !o.is_empty() { self.grow_point(o.min); self.grow_point(o.max); }
    }
    pub fn center(&self) -> Vec3 { (self.min + self.max) * Vec3::splat(0.5) }
    /// Twice the centre, as used by the bin computation to avoid a divide.
    pub fn center2(&self) -> Vec3 { self.min + self.max }
    pub fn size(&self) -> Vec3 { if self.is_empty() { Vec3::ZERO } else { self.max - self.min } }
    pub fn half_area(&self) -> f32 {
        if self.is_empty() { return 0.0; }
        let s = self.size();
        s.x * s.y + s.y * s.z + s.z * s.x
    }
}
/// A primitive reference: bounds plus identity of the source primitive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhReference { pub bounds: BoundBox, pub prim_index: i32, pub object_index: i32 }
impl BvhReference { pub fn bounds(&self) -> BoundBox { self.bounds } }
/// A contiguous range of references with their combined bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhRange { pub start: usize, pub end: usize, pub bounds: BoundBox }
impl BvhRange {
    pub fn new(start: usize, end: usize, bounds: BoundBox) -> Self { Self { start, end, bounds } }
    pub fn size(&self) -> usize { self.end.saturating_sub(self.start) }
}
/// Aligned-space transform stand-in for unaligned-node bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub origin: Vec3, pub scale: Vec3 }
impl Transform {
    pub fn apply_box(&self, b: &BoundBox) -> BoundBox {
        BoundBox { min: (b.min - self.origin) * self.scale,
                   max: (b.max - self.origin) * self.scale }
    }
}

pub const MAX_BINS: usize = 32;
pub const LOG_BLOCK_SIZE: u32 = 2;

/// Result of the binned SAH search over one range.
#[derive(Clone, Debug, PartialEq)]
pub struct BvhObjectBinning {
    pub range: BvhRange,
    pub split_sah: f32,
    pub leaf_sah: f32,
    pub dim: i32,
    pub pos: i32,
    pub num_bins: usize,
    pub scale: Vec3,
    pub bounds: BoundBox,
    pub cent_bounds: BoundBox,
    pub use_unaligned: bool,
    pub aligned_space: Option<Transform>,
}
impl Default for BvhObjectBinning {
    fn default() -> Self { Self { range: BvhRange::new(0, 0, BoundBox::empty()),
        split_sah: f32::MAX, leaf_sah: f32::MAX, dim: -1, pos: -1, num_bins: 0,
        scale: Vec3::ZERO, bounds: BoundBox::empty(), cent_bounds: BoundBox::empty(),
        use_unaligned: false, aligned_space: None } }
}
impl BvhObjectBinning {
    pub fn unaligned_bounds(&self) -> BoundBox { self.bounds }
    /// Bin index per dimension for a box, clamped to the bin range.
    pub fn get_bin_box(&self, b: &BoundBox) -> [i32; 3] {
        let v = (b.center2() - self.cent_bounds.min) * self.scale - Vec3::splat(0.5);
        let hi = self.num_bins.saturating_sub(1) as i32;
        [v.x as i32, v.y as i32, v.z as i32].map(|a| a.clamp(0, hi))
    }
    pub fn get_bin_point(&self, c: Vec3) -> [i32; 3] {
        let v = (c - self.cent_bounds.min) * self.scale - Vec3::splat(0.5);
        [v.x as i32, v.y as i32, v.z as i32]
    }
    /// Blocks of 2^LOG_BLOCK_SIZE occupied by `a` primitives (per lane).
    pub fn blocks3(a: [i32; 3]) -> [f32; 3] {
        a.map(|v| ((v + (1 << LOG_BLOCK_SIZE) - 1) >> LOG_BLOCK_SIZE) as f32)
    }
    pub fn blocks(a: usize) -> i32 {
        ((a + (1usize << LOG_BLOCK_SIZE) - 1) >> LOG_BLOCK_SIZE) as i32
    }
    pub fn prim_bounds(&self, prim: &BvhReference) -> BoundBox {
        match &self.aligned_space {
            None => prim.bounds(),
            Some(t) => t.apply_box(&prim.bounds()),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn blocks_round_up() {
        assert_eq!(BvhObjectBinning::blocks(0), 0);
        assert_eq!(BvhObjectBinning::blocks(4), 1);
        assert_eq!(BvhObjectBinning::blocks(5), 2);
    }
    #[test] fn empty_box_has_no_area() {
        let mut b = BoundBox::empty();
        assert_eq!(b.half_area(), 0.0);
        b.grow_point(Vec3 { x: 1.0, y: 2.0, z: 3.0 });
        b.grow_point(Vec3::ZERO);
        assert_eq!(b.center(), Vec3 { x: 0.5, y: 1.0, z: 1.5 });
    }
}
