//! Rust port of upstream Blender file `intern/cycles/util/algorithm.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/algorithm.h";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";

//! The C++ header only re-exports five std algorithms into the Cycles
//! namespace. The Rust equivalents operate on slices.
use std::cmp::Ordering;
/// Remove consecutive duplicates matching `pred` (std::remove analogue is
/// order-preserving compaction; here we return the kept prefix length).
pub fn remove<T, F: FnMut(&T) -> bool>(v: &mut Vec<T>, mut pred: F) {
    v.retain(|x| !pred(x));
}
pub fn sort<T: Ord>(v: &mut [T]) { v.sort(); }
pub fn sort_by<T, F: FnMut(&T, &T) -> Ordering>(v: &mut [T], cmp: F) { v.sort_by(cmp); }
/// Rust's sort is already stable (merge sort); sort_unstable is the other one.
pub fn stable_sort<T: Ord>(v: &mut [T]) { v.sort(); }
pub fn swap<T>(a: &mut T, b: &mut T) { std::mem::swap(a, b); }
/// First index whose element is not less than `value` in a sorted slice
/// (upper_bound in the C++ sense is first element greater than value).
pub fn upper_bound<T: Ord>(v: &[T], value: &T) -> usize {
    v.partition_point(|x| x <= value)
}
pub fn lower_bound<T: Ord>(v: &[T], value: &T) -> usize {
    v.partition_point(|x| x < value)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bounds() {
        let v = [1, 2, 2, 3];
        assert_eq!(upper_bound(&v, &2), 3);
        assert_eq!(lower_bound(&v, &2), 1);
        let mut w = vec![3, 1, 2]; sort(&mut w); assert_eq!(w, [1, 2, 3]);
        let mut u = vec![1, 2, 3, 4]; remove(&mut u, |x| x % 2 == 0);
        assert_eq!(u, [1, 3]);
    }
}
