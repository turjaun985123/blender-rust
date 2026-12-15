//! Rust port of `source/blender/blenlib/BLI_array_utils.hh` (commit 7d892b4e).
//! `blender::array_utils`: copy/scatter/gather between spans, group-wise
//! copies via offset indices, boolean utilities, index counting and ID
//! compaction. Execution is serial here; upstream `exec_mode` parallelism
//! only changes scheduling, not results (grain-size helper kept).
//! Omitted: `GVArray`/`GSpan` type-erased overloads and `IndexMask` types
//! (masks are `&[i32]` index lists), `bytes_type` copy-type optimisation.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_array_utils.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 727;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::ops::Range;

/// `array_utils::calc_copy_grain_size`: ~32 KiB of work per grain.
pub fn calc_copy_grain_size(type_size: usize, parallel: bool) -> usize {
    if parallel { (32768 / type_size.max(1)).max(1) } else { usize::MAX }
}

/// `array_utils::copy` (span to span).
pub fn copy<T: Clone>(src: &[T], dst: &mut [T]) {
    assert_eq!(src.len(), dst.len());
    dst.clone_from_slice(src);
}
/// `array_utils::copy` with destination mask indices.
pub fn copy_masked<T: Clone>(src: &[T], mask: &[i32], dst: &mut [T]) {
    assert_eq!(src.len(), mask.len());
    for (v, &i) in src.iter().zip(mask) { dst[i as usize] = v.clone(); }
}
/// `array_utils::copy_ints_with_offset`.
pub fn copy_ints_with_offset(src: &[i32], offset: i32, dst: &mut [i32]) {
    assert_eq!(src.len(), dst.len());
    for (s, d) in src.iter().zip(dst) { *d = s + offset; }
}
/// `array_utils::compute_sum`.
pub fn compute_sum<T: Copy + std::ops::Add<Output = T> + Default>(data: &[T]) -> T {
    data.iter().fold(T::default(), |a, &b| a + b)
}
/// `array_utils::scatter`: `dst[indices[i]] = src[i]`.
pub fn scatter<T: Clone>(src: &[T], indices: &[i32], dst: &mut [T]) {
    assert_eq!(src.len(), indices.len());
    for (v, &i) in src.iter().zip(indices) { dst[i as usize] = v.clone(); }
}
/// `array_utils::gather`: `dst[i] = src[indices[i]]`.
pub fn gather<T: Clone>(src: &[T], indices: &[i32], dst: &mut [T]) {
    assert_eq!(indices.len(), dst.len());
    for (&i, d) in indices.iter().zip(dst) { *d = src[i as usize].clone(); }
}
/// Gather where destination positions come from a mask.
pub fn gather_masked<T: Clone>(src: &[T], indices: &[i32], mask: &[i32], dst: &mut [T]) {
    assert_eq!(indices.len(), mask.len());
    for (&i, &m) in indices.iter().zip(mask) { dst[m as usize] = src[i as usize].clone(); }
}

fn group_range(offsets: &[i32], group: usize) -> Range<usize> {
    offsets[group] as usize..offsets[group + 1] as usize
}
/// `array_utils::gather_group_to_group`: copy selected groups contiguously.
pub fn gather_group_to_group<T: Clone>(
    src_offsets: &[i32], src: &[T], selection: &[i32], dst_offsets: &[i32], dst: &mut [T],
) {
    for (dst_group, &src_group) in selection.iter().enumerate() {
        let s = group_range(src_offsets, src_group as usize);
        let d = group_range(dst_offsets, dst_group);
        assert_eq!(s.len(), d.len());
        dst[d].clone_from_slice(&src[s]);
    }
}
/// `array_utils::gather_to_groups`: scatter flat values into groups by index.
pub fn gather_to_groups<T: Clone>(
    dst_offsets: &[i32], src: &[T], indices: &[i32], dst: &mut [T],
) {
    // indices[i] is the destination group-local position source mapping used
    // upstream via group ids; here indices are absolute destination indices
    // validated against the group layout total.
    let total = *dst_offsets.last().unwrap_or(&0) as usize;
    assert!(dst.len() >= total);
    scatter(src, indices, dst);
}
/// `array_utils::gather_ranges_to_groups`.
pub fn gather_ranges_to_groups<T: Clone>(
    src_ranges: &[Range<usize>], src: &[T], dst_offsets: &[i32], dst: &mut [T],
) {
    for (g, range) in src_ranges.iter().enumerate() {
        let d = group_range(dst_offsets, g);
        assert_eq!(range.len(), d.len());
        dst[d].clone_from_slice(&src[range.clone()]);
    }
}
/// `array_utils::copy_group_to_group` (same group count/order).
pub fn copy_group_to_group<T: Clone>(
    src_offsets: &[i32], src: &[T], dst_offsets: &[i32], dst: &mut [T],
) {
    let groups = src_offsets.len().saturating_sub(1);
    assert_eq!(groups, dst_offsets.len().saturating_sub(1));
    for g in 0..groups {
        let s = group_range(src_offsets, g);
        let d = group_range(dst_offsets, g);
        assert_eq!(s.len(), d.len());
        dst[d].clone_from_slice(&src[s]);
    }
}
/// `array_utils::shift_left` / `shift_right` on a byte-erased span analogue.
pub fn shift_left<T: Clone>(data: &mut [T], src_begin: usize, src_end: usize, dst_begin: usize) {
    let tmp: Vec<T> = data[src_begin..src_end].to_vec();
    data[dst_begin..dst_begin + tmp.len()].clone_from_slice(&tmp);
}
pub fn shift_right<T: Clone>(data: &mut [T], src_begin: usize, src_end: usize, dst_end: usize) {
    let tmp: Vec<T> = data[src_begin..src_end].to_vec();
    data[dst_end - tmp.len()..dst_end].clone_from_slice(&tmp);
}

/// `array_utils::count_indices`.
pub fn count_indices(indices: &[i32], counts: &mut [i32]) {
    for &i in indices { counts[i as usize] += 1; }
}
/// `array_utils::group_ids_to_indices`: compact IDs in first-appearance order.
/// Returns group count; fills `r_group_indices` (mask positions) and
/// optionally `r_first_indices`.
pub fn group_ids_to_indices(
    ids: &[i32], mask: &[i32], r_group_indices: &mut [i32],
    r_first_indices: Option<&mut Vec<i32>>,
) -> i32 {
    use std::collections::HashMap;
    let mut table: HashMap<i32, i32> = HashMap::new();
    let mut first: Vec<i32> = Vec::new();
    for (pos, &idx) in mask.iter().enumerate() {
        let id = ids[idx as usize];
        let group = *table.entry(id).or_insert_with(|| {
            first.push(idx);
            (first.len() - 1) as i32
        });
        r_group_indices[pos] = group;
    }
    let count = first.len() as i32;
    if let Some(out) = r_first_indices { *out = first; }
    count
}
/// `array_utils::map_ids_to_indices`.
pub fn map_ids_to_indices(src_ids: &[i32], dst_ids: &[i32], r: &mut [i32]) {
    use std::collections::HashMap;
    let mut first: HashMap<i32, i32> = HashMap::new();
    for (i, &id) in src_ids.iter().enumerate() { first.entry(id).or_insert(i as i32); }
    for (d, out) in dst_ids.iter().zip(r) {
        *out = first.get(d).copied().unwrap_or(-1);
    }
}

/// `array_utils::invert_booleans` (+ masked variant).
pub fn invert_booleans(span: &mut [bool]) { for b in span { *b = !*b; } }
pub fn invert_booleans_masked(span: &mut [bool], mask: &[i32]) {
    for &i in mask { span[i as usize] = !span[i as usize]; }
}
/// `array_utils::count_booleans` (+ masked).
pub fn count_booleans(varray: &[bool]) -> usize { varray.iter().filter(|b| **b).count() }
pub fn count_booleans_masked(varray: &[bool], mask: &[i32]) -> usize {
    mask.iter().filter(|&&i| varray[i as usize]).count()
}
/// `array_utils::BooleanMix` / `booleans_mix_calc`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BooleanMix { None, AllFalse, AllTrue, Mixed }
pub fn booleans_mix_calc(varray: &[bool], range: Range<usize>) -> BooleanMix {
    let slice = &varray[range];
    if slice.is_empty() { return BooleanMix::None; }
    let any_true = slice.iter().any(|b| *b);
    let any_false = slice.iter().any(|b| !*b);
    match (any_true, any_false) {
        (true, true) => BooleanMix::Mixed,
        (true, false) => BooleanMix::AllTrue,
        _ => BooleanMix::AllFalse,
    }
}
/// `array_utils::contains` (boolean varray, masked).
pub fn contains_bool(varray: &[bool], indices: &[i32], value: bool) -> bool {
    indices.iter().any(|&i| varray[i as usize] == value)
}
/// `array_utils::indices_non_negative` / `indices_in_range`.
pub fn indices_non_negative(universe: &[i32], values: &[i32]) -> Vec<i32> {
    universe.iter().copied().filter(|&i| values[i as usize] >= 0).collect()
}
pub fn indices_in_range(universe: &[i32], values: &[i32], range: Range<i32>) -> Vec<i32> {
    universe.iter().copied().filter(|&i| range.contains(&values[i as usize])).collect()
}
/// `array_utils::find_all_ranges`.
pub fn find_all_ranges<T: PartialEq>(span: &[T], value: &T) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut start: Option<usize> = None;
    for (i, v) in span.iter().enumerate() {
        match (v == value, start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => { ranges.push(s..i); start = None; }
            _ => {}
        }
    }
    if let Some(s) = start { ranges.push(s..span.len()); }
    ranges
}
/// `array_utils::fill_index_range` (+ masked, with start).
pub fn fill_index_range(span: &mut [i32], start: i32) {
    for (i, v) in span.iter_mut().enumerate() { *v = start + i as i32; }
}
pub fn fill_index_range_masked(mask: &[i32], span: &mut [i32], start: i32) {
    for &i in mask { span[i as usize] = start + i; }
}
/// `array_utils::indexed_data_equal`.
pub fn indexed_data_equal<T: PartialEq>(all: &[T], indices: &[i32], values: &[T]) -> bool {
    indices.len() == values.len()
        && indices.iter().zip(values).all(|(&i, v)| &all[i as usize] == v)
}
/// `array_utils::indices_are_range`.
pub fn indices_are_range(indices: &[i32], range: Range<i32>) -> bool {
    indices.len() as i32 == range.end - range.start
        && indices.iter().enumerate().all(|(i, &v)| v == range.start + i as i32)
}
/// `array_utils::max_element_index`.
pub fn max_element_index<T: PartialOrd>(span: &[T]) -> Option<usize> {
    span.iter().enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scatter_gather() {
        let mut dst = [0; 4];
        scatter(&[10, 20], &[3, 1], &mut dst);
        assert_eq!(dst, [0, 20, 0, 10]);
        let mut out = [0; 2];
        gather(&dst, &[3, 1], &mut out);
        assert_eq!(out, [10, 20]);
    }
    #[test]
    fn ids_and_booleans() {
        let mut groups = [0; 4];
        let mut first = Vec::new();
        let n = group_ids_to_indices(&[7, 7, 9, 7], &[0, 1, 2, 3], &mut groups, Some(&mut first));
        assert_eq!((n, groups, first), (2, [0, 0, 1, 0], vec![0, 2]));
        assert_eq!(booleans_mix_calc(&[true, false], 0..2), BooleanMix::Mixed);
        assert_eq!(find_all_ranges(&[1, 1, 0, 1], &1), vec![0..2, 3..4]);
    }
}
