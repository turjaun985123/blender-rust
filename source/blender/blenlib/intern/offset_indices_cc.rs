//! Rust port of `source/blender/blenlib/intern/offset_indices.cc` (7d892b4e).
//! `blender::offset_indices` helpers over `OffsetIndices<int>` (represented
//! as `&[i32]` offset arrays, group `g` = `offsets[g]..offsets[g+1]`):
//! accumulating counts, gathering group sizes/selections, reverse maps,
//! sorting/reversing indices within groups, building groups from indices.
//! Parallel counting/atomic variants upstream produce identical results and
//! are implemented serially here. Omitted: `IndexMask` overloads
//! (`copy_group_sizes` mask form, masked `build_groups_from_indices`),
//! and the `sort` flag / value-group chunking parameters of
//! `reverse_indices_in_groups` (stable order always produced).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/offset_indices.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 453;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::ops::Range;

fn group(offsets: &[i32], g: usize) -> Range<usize> {
    offsets[g] as usize..offsets[g + 1] as usize
}
pub fn group_count(offsets: &[i32]) -> usize { offsets.len().saturating_sub(1) }
pub fn total_size(offsets: &[i32]) -> i32 {
    if offsets.len() > 1 { offsets[offsets.len() - 1] - offsets[0] } else { 0 }
}

/// `offset_indices::accumulate_counts_to_offsets`: in-place prefix sum.
/// `counts_to_offsets` holds group sizes; on return it holds offsets and
/// the returned slice view is the same buffer (upstream returns
/// `OffsetIndices` over it). Extra trailing slot receives the total.
pub fn accumulate_counts_to_offsets(counts_to_offsets: &mut [i32], start_offset: i32) {
    // Upstream: counts live in all but the last slot; last receives total.
    let mut offset = start_offset;
    let n = counts_to_offsets.len();
    for v in counts_to_offsets[..n.saturating_sub(1)].iter_mut() {
        let count = *v;
        assert!(count >= 0);
        *v = offset;
        offset += count;
    }
    if n > 0 { counts_to_offsets[n - 1] = offset; }
}
/// `accumulate_counts_to_offsets_with_overflow_check`: `None` on i32 overflow.
pub fn accumulate_counts_to_offsets_with_overflow_check(
    counts_to_offsets: &mut [i32], start_offset: i32,
) -> Option<()> {
    let mut offset = start_offset as i64;
    let n = counts_to_offsets.len();
    for v in counts_to_offsets[..n.saturating_sub(1)].iter_mut() {
        let count = *v as i64;
        *v = offset as i32;
        offset += count;
    }
    if n > 0 { counts_to_offsets[n - 1] = offset as i32; }
    // Upstream: overflow when total >= i32::MAX.
    if offset >= i32::MAX as i64 { None } else { Some(()) }
}
/// `offset_indices::fill_constant_group_size`.
pub fn fill_constant_group_size(size: i32, start_offset: i32, offsets: &mut [i32]) {
    for (i, o) in offsets.iter_mut().enumerate() {
        *o = start_offset + size * i as i32;
    }
}
/// `offset_indices::copy_group_sizes`.
pub fn copy_group_sizes(offsets: &[i32], sizes: &mut [i32]) {
    for g in 0..group_count(offsets) {
        sizes[g] = offsets[g + 1] - offsets[g];
    }
}
/// `offset_indices::gather_group_sizes` (selection / mask variants).
pub fn gather_group_sizes(offsets: &[i32], selection: &[i32], sizes: &mut [i32]) {
    for (out, &g) in sizes.iter_mut().zip(selection) {
        *out = offsets[g as usize + 1] - offsets[g as usize];
    }
}
/// `offset_indices::sum_group_sizes` (indices / mask variants).
pub fn sum_group_sizes(offsets: &[i32], indices: &[i32]) -> i32 {
    indices.iter().map(|&g| offsets[g as usize + 1] - offsets[g as usize]).sum()
}
/// `offset_indices::gather_selected_offsets`: offsets for selected groups,
/// written into `dst_offsets` (len = selection + 1).
pub fn gather_selected_offsets(
    src_offsets: &[i32], selection: &[i32], start_offset: i32, dst_offsets: &mut [i32],
) {
    let mut offset = start_offset;
    for (i, &g) in selection.iter().enumerate() {
        dst_offsets[i] = offset;
        offset += src_offsets[g as usize + 1] - src_offsets[g as usize];
    }
    dst_offsets[selection.len()] = offset;
}
/// `offset_indices::build_reverse_map`: `r_map[element] = group`.
pub fn build_reverse_map(offsets: &[i32], r_map: &mut [i32]) {
    for g in 0..group_count(offsets) {
        for i in group(offsets, g) {
            r_map[i] = g as i32;
        }
    }
}
/// `offset_indices::build_reverse_offsets`: counts per value in `indices`
/// accumulated into offsets; returns total via the last slot.
pub fn build_reverse_offsets(indices: &[i32], offsets: &mut [i32]) {
    for o in offsets.iter_mut() { *o = 0; }
    for &i in indices {
        if (i as usize) < offsets.len() { offsets[i as usize] += 1; }
    }
    accumulate_counts_to_offsets(offsets, 0);
}
/// `offset_indices::sort_groups`: sort indices within each group.
pub fn sort_groups(groups: &[i32], indices: &mut [i32]) {
    for g in 0..group_count(groups) {
        let r = group(groups, g);
        indices[r].sort_unstable();
    }
}
/// `offset_indices::reverse_indices_in_groups`: given for each element its
/// group (`group_indices`), produce indices ordered by group (stable),
/// i.e. the inverse permutation grouping elements. `value_group_offsets`
/// are the group offsets of the output; result written to `r_indices`.
pub fn reverse_indices_in_groups(
    group_indices: &[i32], value_group_offsets: &[i32], r_indices: &mut [i32],
) {
    let mut cursors: Vec<i32> = value_group_offsets[..group_count(value_group_offsets)].to_vec();
    let base = value_group_offsets.first().copied().unwrap_or(0);
    for (i, &g) in group_indices.iter().enumerate() {
        let pos = cursors[g as usize];
        r_indices[(pos - base) as usize] = i as i32;
        cursors[g as usize] += 1;
    }
}
/// Uniform-group-size variant of `reverse_indices_in_groups`.
pub fn reverse_indices_in_groups_uniform(
    group_indices: &[i32], value_group_size: i32, r_indices: &mut [i32],
) {
    let groups = if value_group_size > 0 {
        (r_indices.len() as i32 + value_group_size - 1) / value_group_size
    } else { 0 };
    let mut offsets: Vec<i32> = (0..=groups).map(|g| g * value_group_size).collect();
    if let Some(last) = offsets.last_mut() { *last = r_indices.len() as i32; }
    reverse_indices_in_groups(group_indices, &offsets, r_indices);
}
/// `offset_indices::build_groups_from_indices`: group element indices by
/// their group id. Returns `(offsets, grouped_indices)`; group count is
/// `max_id + 1` (or `groups_num` in the explicit variant).
pub fn build_groups_from_indices(indices: &[i32]) -> (Vec<i32>, Vec<i32>) {
    let groups = indices.iter().max().map(|m| (*m + 1).max(0) as usize).unwrap_or(0);
    build_groups_from_indices_with_count(indices, groups)
}
pub fn build_groups_from_indices_with_count(
    indices: &[i32], groups_num: usize,
) -> (Vec<i32>, Vec<i32>) {
    let mut offsets = vec![0i32; groups_num + 1];
    for &g in indices {
        if g >= 0 && (g as usize) < groups_num { offsets[g as usize] += 1; }
    }
    accumulate_counts_to_offsets(&mut offsets, 0);
    let mut grouped = vec![0i32; indices.len()];
    // Reuse reverse_indices_in_groups with a copy of offsets as cursors.
    let mut cursors = offsets[..groups_num].to_vec();
    for (i, &g) in indices.iter().enumerate() {
        if g >= 0 && (g as usize) < groups_num {
            grouped[cursors[g as usize] as usize] = i as i32;
            cursors[g as usize] += 1;
        }
    }
    (offsets, grouped)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accumulate_and_sizes() {
        let mut buf = [2, 0, 3, 0];
        accumulate_counts_to_offsets(&mut buf, 0);
        assert_eq!(buf, [0, 2, 2, 5]);
        let mut sizes = [0; 3];
        copy_group_sizes(&buf, &mut sizes);
        assert_eq!(sizes, [2, 0, 3]);
        assert_eq!(sum_group_sizes(&buf, &[0, 2]), 5);
        let mut dst = [0; 3];
        gather_selected_offsets(&buf, &[2, 0], 10, &mut dst);
        assert_eq!(dst, [10, 13, 15]);
    }
    #[test]
    fn reverse_and_build() {
        let (offsets, grouped) = build_groups_from_indices(&[1, 0, 1, 1, 0]);
        assert_eq!(offsets, [0, 2, 5]);
        assert_eq!(grouped, [1, 4, 0, 2, 3]);
        let mut r_map = [0; 5];
        build_reverse_map(&offsets, &mut r_map);
        assert_eq!(r_map, [0, 0, 1, 1, 1]);
        let mut idx = [3, 1, 2];
        sort_groups(&[0, 3], &mut idx);
        assert_eq!(idx, [1, 2, 3]);
    }
    #[test]
    fn overflow_check() {
        let mut buf = [i32::MAX, 1, 0];
        assert!(accumulate_counts_to_offsets_with_overflow_check(&mut buf, 0).is_none());
    }
}
