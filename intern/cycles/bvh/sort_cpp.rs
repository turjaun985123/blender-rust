//! Rust port of `intern/cycles/bvh/sort.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/sort.cpp";
pub const ORIGINAL_LINES: u32 = 190;
pub const STATUS: &str = "written";

use std::cmp::Ordering;

/// Below this many references a plain sort beats threaded quicksort.
pub const BVH_SORT_THRESHOLD: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhReference {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub prim_index: i32,
    pub prim_object: i32,
    pub prim_type: u32,
}

/// Comparator: centroid sum along `dim`, then object, index, type as
/// deterministic tie-breakers. An optional hook supplies bounds in
/// aligned (unaligned-node) space.
pub struct BvhReferenceCompare<'a> {
    pub dim: usize,
    pub aligned_bounds: Option<&'a dyn Fn(&BvhReference) -> ([f32; 3], [f32; 3])>,
}

impl BvhReferenceCompare<'_> {
    pub fn compare(&self, a: &BvhReference, b: &BvhReference) -> Ordering {
        let (a_min, a_max) = self.bounds(a);
        let (b_min, b_max) = self.bounds(b);
        let ca = a_min[self.dim] + a_max[self.dim];
        let cb = b_min[self.dim] + b_max[self.dim];
        ca.partial_cmp(&cb)
            .unwrap_or(Ordering::Equal)
            .then(a.prim_object.cmp(&b.prim_object))
            .then(a.prim_index.cmp(&b.prim_index))
            .then(a.prim_type.cmp(&b.prim_type))
    }
    fn bounds(&self, r: &BvhReference) -> ([f32; 3], [f32; 3]) {
        match self.aligned_bounds {
            Some(f) => f(r),
            None => (r.min, r.max),
        }
    }
}

/// One median-of-three quicksort partition step over data[start..=end]
/// (inclusive), returning the pivot position. Mirrors the threaded
/// sort's single-step partitioning; subranges above the threshold
/// would be handed to the task pool.
pub fn partition_step(
    data: &mut [BvhReference],
    start: usize,
    end: usize,
    compare: &BvhReferenceCompare,
) -> usize {
    if end <= start + 1 {
        if end == start + 1 && compare.compare(&data[start], &data[end]) == Ordering::Greater {
            data.swap(start, end);
        }
        return start;
    }
    let center = (start + end) >> 1;
    if compare.compare(&data[start], &data[center]) == Ordering::Greater {
        data.swap(start, center);
    }
    if compare.compare(&data[start], &data[end]) == Ordering::Greater {
        data.swap(start, end);
    }
    if compare.compare(&data[center], &data[end]) == Ordering::Greater {
        data.swap(center, end);
    }
    data.swap(center, end - 1);
    let median = data[end - 1];
    let mut left = start;
    let mut right = end;
    loop {
        while compare.compare(&data[left], &median) == Ordering::Less {
            left += 1;
        }
        while compare.compare(&data[right], &median) == Ordering::Greater {
            right -= 1;
        }
        if left >= right {
            break;
        }
        data.swap(left, right);
        left += 1;
        right -= 1;
    }
    data.swap(left, end - 1);
    left
}

/// Sort data[start..=end]: small ranges sort directly; large ranges
/// partition recursively (the original offloads partitions to a task
/// pool, the ordering result is identical).
pub fn bvh_reference_sort(
    start: usize,
    end: usize,
    data: &mut [BvhReference],
    dim: usize,
    aligned_bounds: Option<&dyn Fn(&BvhReference) -> ([f32; 3], [f32; 3])>,
) {
    if data.is_empty() || start >= data.len() {
        return;
    }
    let end = end.min(data.len() - 1);
    if start >= end {
        return;
    }
    let compare = BvhReferenceCompare { dim, aligned_bounds };
    sort_range(data, start, end, &compare);
}

fn sort_range(data: &mut [BvhReference], start: usize, end: usize, compare: &BvhReferenceCompare) {
    if end - start + 1 < BVH_SORT_THRESHOLD {
        data[start..=end].sort_by(|a, b| compare.compare(a, b));
        return;
    }
    let pivot = partition_step(data, start, end, compare);
    if pivot > start {
        sort_range(data, start, pivot - 1, compare);
    }
    if pivot < end {
        sort_range(data, pivot + 1, end, compare);
    }
}

/// Whether a range is large enough to deserve threaded partitioning.
pub fn use_threaded_sort(count: usize) -> bool {
    count >= BVH_SORT_THRESHOLD
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(x: f32, idx: i32) -> BvhReference {
        BvhReference { min: [x, 0.0, 0.0], max: [x + 1.0, 1.0, 1.0], prim_index: idx, prim_object: 0, prim_type: 0 }
    }
    #[test]
    fn comparator_tie_breaks() {
        let cmp = BvhReferenceCompare { dim: 0, aligned_bounds: None };
        assert_eq!(cmp.compare(&r(1.0, 5), &r(1.0, 3)), Ordering::Greater);
        assert_eq!(cmp.compare(&r(0.0, 9), &r(2.0, 0)), Ordering::Less);
    }
    #[test]
    fn large_range_partitions_and_sorts() {
        let mut data: Vec<BvhReference> =
            (0..5000).map(|i| r(((i * 7919) % 5000) as f32, i)).collect();
        let end = data.len() - 1;
        bvh_reference_sort(0, end, &mut data, 0, None);
        assert!(data.windows(2).all(|w| w[0].min[0] <= w[1].min[0]));
        assert!(use_threaded_sort(4096) && !use_threaded_sort(4095));
    }
}
