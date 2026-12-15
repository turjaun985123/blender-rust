//! Rust port of `intern/cycles/bvh/split.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/split.cpp";
pub const ORIGINAL_LINES: u32 = 576;
pub const STATUS: &str = "written-partial: exact triangle/curve/point/object primitive clipping against the split plane omitted (bounds clipped instead); object-split SAH sweep, spatial binning with enter/exit counts, best-plane selection, reference categorisation/duplication and range splitting modelled over stand-ins";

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

pub const NUM_SPATIAL_BINS: usize = 32;

/// Sort references in [start, end) by centroid along `dim`.
fn sort_by_dim(references: &mut [BvhReference], start: usize, end: usize, dim: usize) {
    references[start..end].sort_by(|a, b| {
        let ca = a.bounds.min[dim] + a.bounds.max[dim];
        let cb = b.bounds.min[dim] + b.bounds.max[dim];
        ca.partial_cmp(&cb)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.prim_object.cmp(&b.prim_object))
            .then(a.prim_index.cmp(&b.prim_index))
    });
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhObjectSplit {
    pub sah: f32,
    pub dim: usize,
    pub num_left: i32,
    pub left_bounds: BoundBox,
    pub right_bounds: BoundBox,
}

/// Object split search: for each dimension, sort, precompute right
/// bounds sweeping right-to-left, then sweep left-to-right keeping
/// the lowest SAH partition.
pub fn find_object_split(
    references: &mut [BvhReference],
    range: BvhRange,
    node_sah: f32,
    primitive_cost: f32,
) -> BvhObjectSplit {
    let start = range.start.max(0) as usize;
    let end = (range.end().max(0) as usize).min(references.len());
    let size = end.saturating_sub(start);
    let mut best = BvhObjectSplit {
        sah: f32::MAX,
        dim: 0,
        num_left: 0,
        left_bounds: BoundBox::empty(),
        right_bounds: BoundBox::empty(),
    };
    if size < 2 {
        return best;
    }
    let mut right_bounds_sweep = vec![BoundBox::empty(); size];
    for dim in 0..3 {
        sort_by_dim(references, start, end, dim);
        let mut right = BoundBox::empty();
        for i in (1..size).rev() {
            right.grow(&references[start + i].bounds);
            right_bounds_sweep[i - 1] = right;
        }
        let mut left = BoundBox::empty();
        for i in 1..size {
            left.grow(&references[start + i - 1].bounds);
            let right = right_bounds_sweep[i - 1];
            let sah = node_sah
                + left.safe_area() * i as f32 * primitive_cost
                + right.safe_area() * (size - i) as f32 * primitive_cost;
            if sah < best.sah {
                best = BvhObjectSplit {
                    sah,
                    dim,
                    num_left: i as i32,
                    left_bounds: left,
                    right_bounds: right,
                };
            }
        }
    }
    best
}

/// Apply an object split: re-sort along the split dimension and cut
/// the range; bounds are recomputed from the actual references when
/// an aligned space was in play.
pub fn apply_object_split(
    references: &mut [BvhReference],
    range: BvhRange,
    split: &BvhObjectSplit,
    aligned_space: bool,
) -> (BvhRange, BvhRange) {
    let start = range.start.max(0) as usize;
    let end = (range.end().max(0) as usize).min(references.len());
    sort_by_dim(references, start, end, split.dim);
    let num_left = (split.num_left.max(0) as usize).min(end - start);
    let (left_bounds, right_bounds) = if aligned_space {
        let mut l = BoundBox::empty();
        let mut r = BoundBox::empty();
        for reference in &references[start..start + num_left] {
            l.grow(&reference.bounds);
        }
        for reference in &references[start + num_left..end] {
            r.grow(&reference.bounds);
        }
        (l, r)
    } else {
        (split.left_bounds, split.right_bounds)
    };
    (
        BvhRange { bounds: left_bounds, start: range.start, size: num_left as i32 },
        BvhRange {
            bounds: right_bounds,
            start: range.start + num_left as i32,
            size: (end - start - num_left) as i32,
        },
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BvhSpatialBin {
    pub bounds: Option<BoundBox>,
    pub enter: i32,
    pub exit: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhSpatialSplit {
    pub sah: f32,
    pub dim: usize,
    pub pos: f32,
}

/// Clip a reference's bounds at a plane, producing left/right parts.
/// (The original clips the underlying primitive geometry; the bounds
/// clip is the stand-in.)
pub fn split_reference_bounds(
    reference: &BvhReference,
    dim: usize,
    pos: f32,
) -> (BvhReference, BvhReference) {
    let mut left = *reference;
    let mut right = *reference;
    left.bounds.max[dim] = left.bounds.max[dim].min(pos);
    right.bounds.min[dim] = right.bounds.min[dim].max(pos);
    (left, right)
}

/// Spatial split search: chop every reference into the 32 bins per
/// dimension, track enter/exit counts, sweep for the best plane.
pub fn find_spatial_split(
    references: &[BvhReference],
    range: BvhRange,
    node_sah: f32,
    primitive_cost: f32,
) -> BvhSpatialSplit {
    let start = range.start.max(0) as usize;
    let end = (range.end().max(0) as usize).min(references.len());
    let mut best = BvhSpatialSplit { sah: f32::MAX, dim: 0, pos: 0.0 };
    if end <= start {
        return best;
    }
    let origin = range.bounds.min;
    let mut bin_size = [0.0f32; 3];
    for i in 0..3 {
        bin_size[i] = (range.bounds.max[i] - origin[i]) / NUM_SPATIAL_BINS as f32;
    }
    let inv_bin = [
        if bin_size[0] > 0.0 { 1.0 / bin_size[0] } else { 0.0 },
        if bin_size[1] > 0.0 { 1.0 / bin_size[1] } else { 0.0 },
        if bin_size[2] > 0.0 { 1.0 / bin_size[2] } else { 0.0 },
    ];
    let mut bins = [[BvhSpatialBin::default(); NUM_SPATIAL_BINS]; 3];
    for reference in &references[start..end] {
        let mut first = [0i32; 3];
        let mut last = [0i32; 3];
        for dim in 0..3 {
            first[dim] = (((reference.bounds.min[dim] - origin[dim]) * inv_bin[dim]) as i32)
                .clamp(0, NUM_SPATIAL_BINS as i32 - 1);
            last[dim] = (((reference.bounds.max[dim] - origin[dim]) * inv_bin[dim]) as i32)
                .clamp(first[dim], NUM_SPATIAL_BINS as i32 - 1);
        }
        for dim in 0..3 {
            let mut current = *reference;
            for i in first[dim]..last[dim] {
                let plane = origin[dim] + bin_size[dim] * (i + 1) as f32;
                let (left, right) = split_reference_bounds(&current, dim, plane);
                grow_bin(&mut bins[dim][i as usize], left.bounds);
                current = right;
            }
            grow_bin(&mut bins[dim][last[dim] as usize], current.bounds);
            bins[dim][first[dim] as usize].enter += 1;
            bins[dim][last[dim] as usize].exit += 1;
        }
    }
    let range_size = (end - start) as i32;
    for dim in 0..3 {
        let mut right_bounds = [BoundBox::empty(); NUM_SPATIAL_BINS];
        let mut right = BoundBox::empty();
        for i in (1..NUM_SPATIAL_BINS).rev() {
            if let Some(b) = bins[dim][i].bounds {
                right.grow(&b);
            }
            right_bounds[i - 1] = right;
        }
        let mut left = BoundBox::empty();
        let mut left_num = 0i32;
        let mut right_num = range_size;
        for i in 1..NUM_SPATIAL_BINS {
            if let Some(b) = bins[dim][i - 1].bounds {
                left.grow(&b);
            }
            left_num += bins[dim][i - 1].enter;
            right_num -= bins[dim][i - 1].exit;
            let sah = node_sah
                + left.safe_area() * left_num as f32 * primitive_cost
                + right_bounds[i - 1].safe_area() * right_num as f32 * primitive_cost;
            if sah < best.sah {
                best = BvhSpatialSplit {
                    sah,
                    dim,
                    pos: origin[dim] + bin_size[dim] * i as f32,
                };
            }
        }
    }
    best
}

fn grow_bin(bin: &mut BvhSpatialBin, bounds: BoundBox) {
    match &mut bin.bounds {
        Some(existing) => existing.grow(&bounds),
        None => bin.bounds = Some(bounds),
    }
}

/// Apply a spatial split: references fully left/right stay whole,
/// straddling references are duplicated with clipped bounds on both
/// sides. Returns the new reference list and the two ranges.
pub fn apply_spatial_split(
    references: &[BvhReference],
    range: BvhRange,
    split: &BvhSpatialSplit,
) -> (Vec<BvhReference>, BvhRange, BvhRange) {
    let start = range.start.max(0) as usize;
    let end = (range.end().max(0) as usize).min(references.len());
    let mut left_refs = Vec::new();
    let mut right_refs = Vec::new();
    let mut left_bounds = BoundBox::empty();
    let mut right_bounds = BoundBox::empty();
    for reference in &references[start..end] {
        if reference.bounds.max[split.dim] <= split.pos {
            left_bounds.grow(&reference.bounds);
            left_refs.push(*reference);
        } else if reference.bounds.min[split.dim] >= split.pos {
            right_bounds.grow(&reference.bounds);
            right_refs.push(*reference);
        } else {
            let (left, right) = split_reference_bounds(reference, split.dim, split.pos);
            left_bounds.grow(&left.bounds);
            right_bounds.grow(&right.bounds);
            left_refs.push(left);
            right_refs.push(right);
        }
    }
    let left_size = left_refs.len() as i32;
    let right_size = right_refs.len() as i32;
    let mut out = references[..start].to_vec();
    out.extend(left_refs);
    out.extend(right_refs);
    out.extend_from_slice(&references[end..]);
    (
        out,
        BvhRange { bounds: left_bounds, start: range.start, size: left_size },
        BvhRange { bounds: right_bounds, start: range.start + left_size, size: right_size },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reference(x: f32, idx: i32) -> BvhReference {
        BvhReference {
            bounds: BoundBox { min: [x, 0.0, 0.0], max: [x + 1.0, 1.0, 1.0] },
            prim_index: idx,
            prim_object: 0,
            prim_type: 0,
        }
    }
    #[test]
    fn object_split_finds_gap() {
        let mut refs = vec![reference(0.0, 0), reference(1.0, 1), reference(10.0, 2), reference(11.0, 3)];
        let range = BvhRange { bounds: BoundBox { min: [0.0; 3], max: [12.0, 1.0, 1.0] }, start: 0, size: 4 };
        let split = find_object_split(&mut refs, range, 0.0, 1.0);
        assert_eq!(split.dim, 0);
        assert_eq!(split.num_left, 2);
        let (left, right) = apply_object_split(&mut refs, range, &split, false);
        assert_eq!((left.size, right.size), (2, 2));
    }
    #[test]
    fn spatial_split_duplicates_straddler() {
        let refs = vec![reference(0.0, 0), reference(0.5, 1), reference(3.0, 2)];
        let range = BvhRange { bounds: BoundBox { min: [0.0; 3], max: [4.0, 1.0, 1.0] }, start: 0, size: 3 };
        let split = BvhSpatialSplit { sah: 0.0, dim: 0, pos: 1.0 };
        let (out, left, right) = apply_spatial_split(&refs, range, &split);
        assert_eq!(left.size, 2);
        assert_eq!(right.size, 2);
        assert_eq!(out.len(), 4);
        let found = find_spatial_split(&refs, range, 0.0, 1.0);
        assert!(found.sah < f32::MAX);
    }
}
