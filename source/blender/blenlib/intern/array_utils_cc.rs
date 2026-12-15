// Rust port of `source/blender/blenlib/intern/array_utils.cc` (7d892b4e).
// Byte-erased (`void*` + `type_size`) implementations behind
// `BLI_array_utils.hh`: copy/gather of groups, shifts, index counting,
// ID compaction, boolean scans. Typed Rust equivalents live in the header
// port; this file keeps the byte-level entry points on `&[u8]` chunks.
// Omitted: parallel/atomic/thread-local counting strategies (serial result
// is identical), `GVArray`/`IndexMask` object overloads (index lists used).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/array_utils.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 929;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;
use std::ops::Range;

fn elem<'a>(data: &'a [u8], index: usize, type_size: usize) -> &'a [u8] {
    &data[index * type_size..(index + 1) * type_size]
}
fn elem_mut<'a>(data: &'a mut [u8], index: usize, type_size: usize) -> &'a mut [u8] {
    &mut data[index * type_size..(index + 1) * type_size]
}

/// `array_utils::copy_bytes`.
pub fn copy_bytes(src: &[u8], dst: &mut [u8], size: usize, type_size: usize) {
    let n = size * type_size;
    dst[..n].copy_from_slice(&src[..n]);
}
/// `array_utils::gather_group_to_group_bytes` (selection variant).
pub fn gather_group_to_group_bytes(
    src_offsets: &[i32], src: &[u8], selection: &[i32],
    dst_offsets: &[i32], dst: &mut [u8], type_size: usize,
) {
    for (dst_group, &src_group) in selection.iter().enumerate() {
        let (s0, s1) = (src_offsets[src_group as usize] as usize,
                        src_offsets[src_group as usize + 1] as usize);
        let (d0, d1) = (dst_offsets[dst_group] as usize,
                        dst_offsets[dst_group + 1] as usize);
        // Upstream copies `dst_range.size()` and asserts it equals the
        // source group size.
        debug_assert_eq!(s1 - s0, d1 - d0);
        let n = (d1 - d0) * type_size;
        dst[d0 * type_size..d0 * type_size + n]
            .copy_from_slice(&src[s0 * type_size..s0 * type_size + n]);
    }
}
/// `array_utils::copy_group_to_group_bytes`.
pub fn copy_group_to_group_bytes(
    src_offsets: &[i32], src: &[u8], dst_offsets: &[i32], dst: &mut [u8], type_size: usize,
) {
    let groups = src_offsets.len().saturating_sub(1);
    for g in 0..groups {
        let (s0, s1) = (src_offsets[g] as usize, src_offsets[g + 1] as usize);
        let (d0, d1) = (dst_offsets[g] as usize, dst_offsets[g + 1] as usize);
        debug_assert_eq!(s1 - s0, d1 - d0);
        let n = (d1 - d0) * type_size;
        dst[d0 * type_size..d0 * type_size + n]
            .copy_from_slice(&src[s0 * type_size..s0 * type_size + n]);
    }
}
/// `array_utils::gather` byte form: `dst[i] = src[indices[i]]`.
pub fn gather_bytes(src: &[u8], indices: &[i32], dst: &mut [u8], type_size: usize) {
    for (i, &src_index) in indices.iter().enumerate() {
        let value: Vec<u8> = elem(src, src_index as usize, type_size).to_vec();
        elem_mut(dst, i, type_size).copy_from_slice(&value);
    }
}
/// `array_utils::gather_to_groups` byte form (absolute dst indices).
pub fn gather_to_groups_bytes(
    dst_offsets: &[i32], src: &[u8], indices: &[i32], dst: &mut [u8], type_size: usize,
) {
    let _ = dst_offsets;
    for (i, &dst_index) in indices.iter().enumerate() {
        let value: Vec<u8> = elem(src, i, type_size).to_vec();
        elem_mut(dst, dst_index as usize, type_size).copy_from_slice(&value);
    }
}
/// `array_utils::gather_ranges_to_groups` byte form.
pub fn gather_ranges_to_groups_bytes(
    src_ranges: &[Range<usize>], src: &[u8], dst_offsets: &[i32],
    dst: &mut [u8], type_size: usize,
) {
    for (g, range) in src_ranges.iter().enumerate() {
        let (d0, d1) = (dst_offsets[g] as usize, dst_offsets[g + 1] as usize);
        debug_assert_eq!(range.len(), d1 - d0);
        let n = (d1 - d0) * type_size;
        dst[d0 * type_size..d0 * type_size + n]
            .copy_from_slice(&src[range.start * type_size..range.start * type_size + n]);
    }
}
/// `array_utils::shift_left` / `shift_right` (byte-erased).
pub fn shift_left(data: &mut [u8], type_size: usize, src_begin: i32, src_end: i32, dst_begin: i32) {
    let (s, e, d) = (src_begin as usize, src_end as usize, dst_begin as usize);
    let tmp: Vec<u8> = data[s * type_size..e * type_size].to_vec();
    data[d * type_size..d * type_size + tmp.len()].copy_from_slice(&tmp);
}
pub fn shift_right(data: &mut [u8], type_size: usize, src_begin: i32, src_end: i32, dst_end: i32) {
    let (s, e, d) = (src_begin as usize, src_end as usize, dst_end as usize);
    let tmp: Vec<u8> = data[s * type_size..e * type_size].to_vec();
    data[d * type_size - tmp.len()..d * type_size].copy_from_slice(&tmp);
}

/// `array_utils::count_indices` (serial strategy; upstream picks serial /
/// atomics / thread-local by size — same counts).
pub fn count_indices(indices: &[i32], counts: &mut [i32]) {
    for &i in indices { counts[i as usize] += 1; }
}
/// `array_utils::group_ids_to_indices`.
pub fn group_ids_to_indices(
    ids: &[i32], mask: &[i32], r_group_indices: &mut [i32],
    r_first_indices: Option<&mut Vec<i32>>,
) -> i32 {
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
/// `array_utils::map_ids_to_indices` (upstream open-addressing table for
/// non-negative IDs; semantics identical).
pub fn map_ids_to_indices(src_ids: &[i32], dst_ids: &[i32], r: &mut [i32]) {
    let mut first: HashMap<i32, i32> = HashMap::new();
    for (i, &id) in src_ids.iter().enumerate() { first.entry(id).or_insert(i as i32); }
    for (d, out) in dst_ids.iter().zip(r) {
        *out = first.get(d).copied().unwrap_or(-1);
    }
}
/// `array_utils::invert_booleans` (+ masked).
pub fn invert_booleans(span: &mut [bool]) { for b in span { *b = !*b; } }
pub fn invert_booleans_masked(span: &mut [bool], mask: &[i32]) {
    for &i in mask { span[i as usize] = !span[i as usize]; }
}
/// `array_utils::BooleanMix` / `booleans_mix_calc` / `count_booleans` /
/// `contains` (boolean scans; upstream single-value fast paths preserved
/// semantically).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BooleanMix { None, AllFalse, AllTrue, Mixed }
pub fn booleans_mix_calc(varray: &[bool], range: Range<usize>) -> BooleanMix {
    let slice = &varray[range];
    if slice.is_empty() { return BooleanMix::None; }
    match (slice.iter().any(|b| *b), slice.iter().any(|b| !*b)) {
        (true, true) => BooleanMix::Mixed,
        (true, false) => BooleanMix::AllTrue,
        _ => BooleanMix::AllFalse,
    }
}
pub fn count_booleans(varray: &[bool]) -> usize { varray.iter().filter(|b| **b).count() }
pub fn count_booleans_masked(varray: &[bool], mask: &[i32]) -> usize {
    mask.iter().filter(|&&i| varray[i as usize]).count()
}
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
/// `array_utils::indices_are_range`.
pub fn indices_are_range(indices: &[i32], range: Range<i32>) -> bool {
    indices.len() as i32 == range.end - range.start
        && indices.iter().enumerate().all(|(i, &v)| v == range.start + i as i32)
}
/// `array_utils::copy_ints_with_offset`.
pub fn copy_ints_with_offset(src: &[i32], offset: i32, dst: &mut [i32]) {
    for (s, d) in src.iter().zip(dst) { *d = s + offset; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn byte_group_copy() {
        let src: Vec<u8> = (0..12).collect();
        // dst_offsets [0, 1, 3] describe 3 elems of 4 bytes = 12 bytes;
        // upstream asserts src/dst group sizes match (1 then 2 here), so
        // the destination cannot be only 8 bytes.
        let mut dst = [0u8; 12];
        gather_group_to_group_bytes(&[0, 2, 3], &src, &[1, 0], &[0, 1, 3], &mut dst, 4);
        assert_eq!(&dst[0..4], &[8, 9, 10, 11]);
        assert_eq!(&dst[4..8], &[0, 1, 2, 3]);
        assert_eq!(&dst[8..12], &[4, 5, 6, 7]);
    }
    #[test]
    fn counting_and_ids() {
        let mut counts = [0; 3];
        count_indices(&[0, 2, 2], &mut counts);
        assert_eq!(counts, [1, 0, 2]);
        let mut r = [0; 3];
        map_ids_to_indices(&[5, 6], &[6, 9, 5], &mut r);
        assert_eq!(r, [1, -1, 0]);
    }
}
