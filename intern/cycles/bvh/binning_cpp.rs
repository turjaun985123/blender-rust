//! Binned SAH split search: primitives are binned by centroid along each
//! axis, prefix/suffix bounds and block counts give every candidate
//! split's cost, and the cheapest is kept. Own-word implementation over
//! stand-in references; prefetch hints are no-ops in safe Rust.
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/binning.cpp";
pub const ORIGINAL_LINES: u32 = 277;
pub const STATUS: &str = "written";

pub fn prefetch_l1<T>(_p: &T) {}
pub fn prefetch_l2<T>(_p: &T) {}
pub fn prefetch_l3<T>(_p: &T) {}
pub fn prefetch_nta<T>(_p: &T) {}

/// Lane extract/insert for 4-wide values (the SIMD helpers, scalar form).
pub fn extract<const SRC: usize>(b: [i32; 4]) -> f32 { b[SRC] as f32 }
pub fn insert<const DST: usize>(mut a: [f32; 4], b: f32) -> [f32; 4] { a[DST] = b; a }
/// Dimension with the smallest SAH; ties keep the earliest dimension.
pub fn get_best_dimension(best_sah: [f32; 4]) -> usize {
    let mut dim = 0;
    for d in 1..3 { if best_sah[d] < best_sah[dim] { dim = d; } }
    dim
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub fn splat(v: f32) -> Self { Self { x: v, y: v, z: v } }
    pub fn axis(&self, d: usize) -> f32 { [self.x, self.y, self.z][d] }
    pub fn set_axis(&mut self, d: usize, v: f32) {
        match d { 0 => self.x = v, 1 => self.y = v, _ => self.z = v }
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
    pub fn empty() -> Self { Self { min: Vec3::splat(f32::INFINITY), max: Vec3::splat(f32::NEG_INFINITY) } }
    pub fn is_empty(&self) -> bool { self.min.x > self.max.x }
    pub fn grow_point(&mut self, p: Vec3) {
        for d in 0..3 {
            self.min.set_axis(d, self.min.axis(d).min(p.axis(d)));
            self.max.set_axis(d, self.max.axis(d).max(p.axis(d)));
        }
    }
    pub fn grow_box(&mut self, o: &BoundBox) {
        if !o.is_empty() { self.grow_point(o.min); self.grow_point(o.max); }
    }
    pub fn center(&self) -> Vec3 { (self.min + self.max) * Vec3::splat(0.5) }
    pub fn center2(&self) -> Vec3 { self.min + self.max }
    pub fn half_area(&self) -> f32 {
        if self.is_empty() { return 0.0; }
        let s = self.max - self.min;
        (s.x * s.y + s.y * s.z + s.z * s.x).max(0.0)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhReference { pub bounds: BoundBox, pub prim_index: i32, pub object_index: i32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhRange { pub start: usize, pub end: usize, pub bounds: BoundBox }
impl BvhRange { pub fn size(&self) -> usize { self.end.saturating_sub(self.start) } }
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
pub fn blocks(a: usize) -> i32 { ((a + (1usize << LOG_BLOCK_SIZE) - 1) >> LOG_BLOCK_SIZE) as i32 }

#[derive(Clone, Copy, Default)]
struct Bin { bounds: Option<BoundBox>, count: usize }

/// Binned split search result for one range of references.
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
    pub aligned_space: Option<Transform>,
}
impl BvhObjectBinning {
    /// Evaluate all binned splits. Leaf cost is the range's half-area
    /// times its block count; a split costs the sum over both sides.
    /// Degenerate centroid bounds (all centres equal) yield no split.
    pub fn new(job: BvhRange, prims: &[BvhReference],
               aligned_space: Option<Transform>) -> Self {
        let mut out = Self { range: job, split_sah: f32::MAX, leaf_sah: f32::MAX,
            dim: -1, pos: -1, num_bins: 0, scale: Vec3::default(),
            bounds: BoundBox::empty(), cent_bounds: BoundBox::empty(), aligned_space };
        let slice = &prims[job.start..job.end.min(prims.len())];
        if slice.is_empty() { out.leaf_sah = 0.0; return out; }
        for p in slice {
            let b = out.prim_bounds(p);
            out.bounds.grow_box(&b);
            out.cent_bounds.grow_point(b.center());
        }
        out.leaf_sah = out.bounds.half_area() * blocks(slice.len()) as f32;
        let cent_size = out.cent_bounds.max - out.cent_bounds.min;
        // Bin count grows with range size, capped; at least 2 to split.
        out.num_bins = slice.len().clamp(2, MAX_BINS);
        for d in 0..3 {
            let extent = cent_size.axis(d);
            out.scale.set_axis(d, if extent > 0.0 {
                out.num_bins as f32 / extent } else { 0.0 });
        }
        if cent_size.x <= 0.0 && cent_size.y <= 0.0 && cent_size.z <= 0.0 {
            return out;
        }
        // Bin every primitive once per dimension.
        let mut bins = [[Bin::default(); MAX_BINS]; 3];
        for p in slice {
            let b = out.prim_bounds(p);
            let idx = out.get_bin_box(&b);
            for d in 0..3 {
                let bin = &mut bins[d][idx[d] as usize];
                match &mut bin.bounds { Some(bb) => bb.grow_box(&b), None => bin.bounds = Some(b) }
                bin.count += 1;
            }
        }
        // Sweep split positions per dimension with prefix/suffix unions.
        let mut best = [f32::MAX; 4];
        let mut best_pos = [-1i32; 3];
        for d in 0..3 {
            if cent_size.axis(d) <= 0.0 { continue; }
            let mut suffix_bounds = [None::<BoundBox>; MAX_BINS + 1];
            let mut suffix_count = [0usize; MAX_BINS + 1];
            for i in (0..out.num_bins).rev() {
                suffix_bounds[i] = suffix_bounds[i + 1];
                if let Some(b) = bins[d][i].bounds {
                    match &mut suffix_bounds[i] { Some(bb) => bb.grow_box(&b), None => suffix_bounds[i] = Some(b) }
                }
                suffix_count[i] = suffix_count[i + 1] + bins[d][i].count;
            }
            let mut left: Option<BoundBox> = None;
            let mut left_count = 0usize;
            for i in 0..out.num_bins - 1 {
                if let Some(b) = bins[d][i].bounds {
                    match &mut left { Some(bb) => bb.grow_box(&b), None => left = Some(b) }
                }
                left_count += bins[d][i].count;
                let right_count = suffix_count[i + 1];
                if left_count == 0 || right_count == 0 { continue; }
                let cost = left.map_or(0.0, |b| b.half_area()) * blocks(left_count) as f32
                    + suffix_bounds[i + 1].map_or(0.0, |b| b.half_area())
                        * blocks(right_count) as f32;
                if cost < best[d] { best[d] = cost; best_pos[d] = i as i32; }
            }
        }
        let dim = get_best_dimension(best);
        if best_pos[dim] >= 0 {
            out.dim = dim as i32;
            out.pos = best_pos[dim];
            out.split_sah = best[dim];
        }
        out
    }
    pub fn prim_bounds(&self, prim: &BvhReference) -> BoundBox {
        match &self.aligned_space { None => prim.bounds, Some(t) => t.apply_box(&prim.bounds) }
    }
    pub fn get_bin_box(&self, b: &BoundBox) -> [i32; 3] {
        // centre2 form: (min+max - 2*cent_min) * scale/2 == (centre-cent_min)*scale
        let v = (b.center() - self.cent_bounds.min) * self.scale - Vec3::splat(0.5);
        let hi = self.num_bins.saturating_sub(1) as i32;
        [v.x as i32, v.y as i32, v.z as i32].map(|a| a.clamp(0, hi))
    }
    pub fn unaligned_bounds(&self) -> BoundBox { self.bounds }
    /// Partition the range's references by the chosen bin boundary and
    /// describe both halves. Without a valid split, everything goes left.
    pub fn split(&self, prims: &mut [BvhReference]) -> (BvhRange, BvhRange) {
        let (start, end) = (self.range.start, self.range.end.min(prims.len()));
        if self.dim < 0 {
            return (BvhRange { start, end, bounds: self.bounds },
                    BvhRange { start: end, end, bounds: BoundBox::empty() });
        }
        let dim = self.dim as usize;
        let mut lo = start;
        let mut hi = end;
        while lo < hi {
            if self.get_bin_box(&self.prim_bounds(&prims[lo]))[dim] <= self.pos {
                lo += 1;
            } else {
                hi -= 1;
                prims.swap(lo, hi);
            }
        }
        let mid = lo.clamp(start, end);
        let bounds_of = |s: &[BvhReference]| {
            let mut b = BoundBox::empty();
            for p in s { b.grow_box(&self.prim_bounds(p)); }
            b
        };
        (BvhRange { start, end: mid, bounds: bounds_of(&prims[start..mid]) },
         BvhRange { start: mid, end, bounds: bounds_of(&prims[mid..end]) })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn prim(x: f32) -> BvhReference {
        BvhReference { bounds: BoundBox { min: Vec3 { x, y: 0.0, z: 0.0 },
            max: Vec3 { x: x + 1.0, y: 1.0, z: 1.0 } }, prim_index: x as i32, object_index: 0 }
    }
    #[test] fn two_clusters_split_on_x() {
        let mut prims: Vec<_> = (0..4).map(|i| prim(i as f32)).chain((0..4).map(|i| prim(100.0 + i as f32))).collect();
        let range = BvhRange { start: 0, end: prims.len(), bounds: BoundBox::empty() };
        let bin = BvhObjectBinning::new(range, &prims, None);
        assert_eq!(bin.dim, 0);
        assert!(bin.split_sah < bin.leaf_sah);
        let (l, r) = bin.split(&mut prims);
        assert_eq!((l.size(), r.size()), (4, 4));
    }
    #[test] fn coincident_centres_do_not_split() {
        let prims = vec![prim(0.0); 4];
        let bin = BvhObjectBinning::new(
            BvhRange { start: 0, end: 4, bounds: BoundBox::empty() }, &prims, None);
        assert_eq!(bin.dim, -1);
    }
    #[test] fn lane_helpers() {
        assert_eq!(extract::<2>([1, 2, 3, 4]), 3.0);
        assert_eq!(insert::<1>([0.0; 4], 9.0)[1], 9.0);
        assert_eq!(get_best_dimension([5.0, 2.0, 2.0, 0.0]), 1);
    }
}
