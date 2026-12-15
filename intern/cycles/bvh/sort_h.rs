//! Rust port of `intern/cycles/bvh/sort.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/sort.h";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written";

/// Primitive reference stand-in sorted by the BVH builder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhReference {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub prim_index: i32,
    pub prim_object: i32,
    pub prim_type: u32,
}

/// Sort data[start..=end] (inclusive end, as in the original) by
/// centroid along `dim`. The optional unaligned heuristic / aligned
/// space of the original are represented by a bounds-transform hook.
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
    let key = |r: &BvhReference| -> f32 {
        let (min, max) = match aligned_bounds {
            Some(f) => f(r),
            None => (r.min, r.max),
        };
        min[dim] + max[dim]
    };
    data[start..=end].sort_by(|a, b| {
        key(a)
            .partial_cmp(&key(b))
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.prim_object.cmp(&b.prim_object))
            .then(a.prim_index.cmp(&b.prim_index))
            .then(a.prim_type.cmp(&b.prim_type))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(x: f32, idx: i32) -> BvhReference {
        BvhReference { min: [x, 0.0, 0.0], max: [x + 1.0, 1.0, 1.0], prim_index: idx, prim_object: 0, prim_type: 0 }
    }
    #[test]
    fn sorts_inclusive_range() {
        let mut data = vec![r(5.0, 0), r(1.0, 1), r(3.0, 2)];
        bvh_reference_sort(0, 2, &mut data, 0, None);
        assert_eq!(data.iter().map(|x| x.prim_index).collect::<Vec<_>>(), vec![1, 2, 0]);
    }
}
