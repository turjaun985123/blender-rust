// Rust port of upstream Blender file `source/blender/blenlib/BLI_offset_indices.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_offset_indices.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 293;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// `OffsetIndices`: a wrapper over increasing offsets encoding consecutive
// ranges (group `i` is `[offsets[i], offsets[i+1])`), plus the free
// functions declared in the header. Mask arguments are represented as
// sorted index slices (the `IndexMask` content).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange { pub start: i64, pub size: i64 }
impl IndexRange {
    pub fn from_begin_end(start: i64, end: i64) -> Self { Self { start, size: end - start } }
    pub fn one_after_last(&self) -> i64 { self.start + self.size }
    pub fn last(&self) -> i64 { self.start + self.size - 1 }
    pub fn is_empty(&self) -> bool { self.size == 0 }
}

/// Marker to skip the sortedness check.
pub struct NoSortCheck;

#[derive(Clone, Copy, Debug)]
pub struct OffsetIndices<'a, T = i32> {
    offsets: &'a [T],
}
impl<'a, T> Default for OffsetIndices<'a, T> {
    fn default() -> Self { Self { offsets: &[] } }
}
pub trait OffsetInt: Copy + Ord {
    fn to_i64(self) -> i64;
}
impl OffsetInt for i32 { fn to_i64(self) -> i64 { self as i64 } }
impl OffsetInt for i64 { fn to_i64(self) -> i64 { self } }

impl<'a, T: OffsetInt> OffsetIndices<'a, T> {
    pub fn new(offsets: &'a [T]) -> Self {
        debug_assert!(offsets.len() < 2 || offsets.windows(2).all(|w| w[0] <= w[1]));
        Self { offsets }
    }
    pub fn new_no_sort_check(offsets: &'a [T], _check: NoSortCheck) -> Self {
        Self { offsets }
    }
    /// Total elements in all groups.
    pub fn total_size(&self) -> i64 {
        if self.offsets.len() > 1 {
            self.offsets.last().unwrap().to_i64() - self.offsets[0].to_i64()
        } else { 0 }
    }
    /// Number of groups.
    pub fn size(&self) -> i64 { (self.offsets.len() as i64 - 1).max(0) }
    pub fn is_empty(&self) -> bool { self.size() == 0 }
    pub fn index_range(&self) -> IndexRange { IndexRange { start: 0, size: self.size() } }
    pub fn get(&self, index: i64) -> IndexRange {
        assert!(index >= 0 && index < self.offsets.len() as i64 - 1);
        IndexRange::from_begin_end(
            self.offsets[index as usize].to_i64(),
            self.offsets[index as usize + 1].to_i64())
    }
    /// Combined range of groups `range`.
    pub fn get_range(&self, range: IndexRange) -> IndexRange {
        IndexRange::from_begin_end(
            self.offsets[range.start as usize].to_i64(),
            self.offsets[range.one_after_last() as usize].to_i64())
    }
    /// Sub-view over the groups in `range`.
    pub fn slice(&self, range: IndexRange) -> OffsetIndices<'a, T> {
        OffsetIndices::new(&self.offsets[range.start as usize..=range.one_after_last() as usize])
    }
    /// Group containing element `index` (binary search).
    pub fn find_group(&self, index: i64) -> i64 {
        assert!(!self.offsets.is_empty()
            && index >= self.offsets[0].to_i64()
            && index < self.offsets.last().unwrap().to_i64());
        // Last offset that is <= index starts the group.
        let pos = self.offsets.partition_point(|&o| o.to_i64() <= index);
        pos as i64 - 1
    }
    pub fn data(&self) -> &'a [T] { self.offsets }
}

/// Many spans in one contiguous array, grouped by offsets.
#[derive(Clone, Copy, Debug)]
pub struct GroupedSpan<'a, T> {
    pub offsets: OffsetIndices<'a, i32>,
    pub data: &'a [T],
}
impl<'a, T> GroupedSpan<'a, T> {
    pub fn new(offsets: OffsetIndices<'a, i32>, data: &'a [T]) -> Self {
        debug_assert_eq!(offsets.total_size(), data.len() as i64);
        Self { offsets, data }
    }
    pub fn get(&self, index: i64) -> &'a [T] {
        let range = self.offsets.get(index);
        &self.data[range.start as usize..range.one_after_last() as usize]
    }
    pub fn size(&self) -> i64 { self.offsets.size() }
    pub fn index_range(&self) -> IndexRange { self.offsets.index_range() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
}

/// Turn counts into offsets in place: `[2, 0, 3]` with start 0 becomes
/// `[0, 2, 2, 5]`-style prefix sums written over the input plus its last
/// slot holds the total. Input length is groups+1; the last slot is
/// overwritten with the total. Returns a view of the whole buffer.
pub fn accumulate_counts_to_offsets<'a>(
    counts_to_offsets: &'a mut [i32], start_offset: i32,
) -> OffsetIndices<'a, i32> {
    assert!(!counts_to_offsets.is_empty());
    let mut offset = start_offset;
    let last = counts_to_offsets.len() - 1;
    for slot in &mut counts_to_offsets[..last] {
        let count = *slot;
        assert!(count >= 0);
        *slot = offset;
        offset += count;
    }
    counts_to_offsets[last] = offset;
    OffsetIndices::new(counts_to_offsets)
}
/// Like above, but returns `None` when the total reaches `i32::MAX`.
pub fn accumulate_counts_to_offsets_with_overflow_check<'a>(
    counts_to_offsets: &'a mut [i32], start_offset: i32,
) -> Option<OffsetIndices<'a, i32>> {
    assert!(!counts_to_offsets.is_empty());
    let mut offset = start_offset as i64;
    let last = counts_to_offsets.len() - 1;
    for slot in &mut counts_to_offsets[..last] {
        let count = *slot as i64;
        assert!(count >= 0);
        *slot = offset as i32;
        offset += count;
    }
    counts_to_offsets[last] = offset as i32;
    if offset >= i32::MAX as i64 { return None; }
    Some(OffsetIndices::new(counts_to_offsets))
}
/// Offsets where every group has `size` elements.
pub fn fill_constant_group_size(size: i32, start_offset: i32, offsets: &mut [i32]) {
    for (i, slot) in offsets.iter_mut().enumerate() {
        *slot = start_offset + size * i as i32;
    }
}
/// For each mask index `i`: `sizes[i]` = size of group `i`.
pub fn copy_group_sizes(offsets: OffsetIndices<i32>, mask: &[i32], sizes: &mut [i32]) {
    for &i in mask {
        sizes[i as usize] = offsets.get(i as i64).size as i32;
    }
}
/// `sizes[j]` = size of group `indices[j]`.
pub fn gather_group_sizes(offsets: OffsetIndices<i32>, indices: &[i32], sizes: &mut [i32]) {
    for (j, &index) in indices.iter().enumerate() {
        sizes[j] = offsets.get(index as i64).size as i32;
    }
}
pub fn sum_group_sizes(offsets: OffsetIndices<i32>, indices: &[i32]) -> i32 {
    indices.iter().map(|&i| offsets.get(i as i64).size as i32).sum()
}
/// Build offsets containing only the selected groups, into `dst_offsets`
/// (length selection+1). Returns a view of the filled part.
pub fn gather_selected_offsets<'a>(
    src_offsets: OffsetIndices<i32>, selection: &[i32], start_offset: i32,
    dst_offsets: &'a mut [i32],
) -> OffsetIndices<'a, i32> {
    let mut offset = start_offset;
    for (j, &index) in selection.iter().enumerate() {
        dst_offsets[j] = offset;
        offset += src_offsets.get(index as i64).size as i32;
    }
    dst_offsets[selection.len()] = offset;
    OffsetIndices::new(&dst_offsets[..selection.len() + 1])
}
/// Element -> group map: `[0, 2, 2, 5] -> [0, 0, 2, 2, 2]`.
pub fn build_reverse_map(offsets: OffsetIndices<i32>, r_map: &mut [i32]) {
    for group in 0..offsets.size() {
        let range = offsets.get(group);
        for i in range.start..range.one_after_last() {
            r_map[(i - offsets.data()[0] as i64) as usize] = group as i32;
        }
    }
}
/// Offsets grouping elements by their value in `indices`:
/// `[1, 0, 1, 1]` (values in `[0, 2)`) -> `[0, 1, 4]`.
/// `offsets` must have room for max+2 entries; returns the filled view.
pub fn build_reverse_offsets<'a>(indices: &[i32], offsets: &'a mut [i32]) -> OffsetIndices<'a, i32> {
    let groups = offsets.len() - 1;
    offsets.iter_mut().for_each(|o| *o = 0);
    for &index in indices {
        if (index as usize) < groups { offsets[index as usize + 1] += 1; }
    }
    for i in 1..offsets.len() { offsets[i] += offsets[i - 1]; }
    OffsetIndices::new(offsets)
}
/// Sort each group's indices ascending (deterministic parallel fill fix-up).
pub fn sort_groups(groups: OffsetIndices<i32>, indices: &mut [i32]) {
    for group in 0..groups.size() {
        let range = groups.get(group);
        indices[range.start as usize..range.one_after_last() as usize].sort_unstable();
    }
}
/// Fill `results` with positions grouped by bucket:
/// `[1, 0, 1, 1]`, offsets `[0, 1, 4]` -> `[1, 0, 2, 3]`.
/// With `sort`, each bucket is ordered by position (sequential fill
/// already guarantees this; unsorted upstream is nondeterministic).
pub fn reverse_indices_in_groups(
    group_indices: &[i32], offsets: OffsetIndices<i32>, results: &mut [i32], _sort: bool,
) {
    let mut cursors: Vec<i32> = offsets.data().to_vec();
    for (position, &group) in group_indices.iter().enumerate() {
        let slot = cursors[group as usize];
        results[slot as usize] = position as i32;
        cursors[group as usize] += 1;
    }
}
/// Like above, but results contain the value-group of each position:
/// `[1, 0, 1, 1]`, offsets `[0, 1, 4]`, value_groups `[0, 2, 4]`
/// -> `[0, 0, 1, 1]`.
pub fn reverse_indices_in_groups_value_groups(
    group_indices: &[i32], offsets: OffsetIndices<i32>, results: &mut [i32],
    value_groups: OffsetIndices<i32>,
) {
    let mut positions = vec![0i32; group_indices.len()];
    reverse_indices_in_groups(group_indices, offsets, &mut positions, true);
    for (j, &position) in positions.iter().enumerate() {
        results[j] = value_groups.find_group(position as i64) as i32;
    }
}
/// Same with uniform value-group size.
pub fn reverse_indices_in_groups_uniform(
    group_indices: &[i32], offsets: OffsetIndices<i32>, results: &mut [i32],
    value_group_size: i32,
) {
    let mut positions = vec![0i32; group_indices.len()];
    reverse_indices_in_groups(group_indices, offsets, &mut positions, true);
    for (j, &position) in positions.iter().enumerate() {
        results[j] = position / value_group_size;
    }
}
/// Group positions by value: `[1, 0, 1, 1]`, 2 groups ->
/// offsets `[0, 1, 4]`, indices `[1, 0, 2, 3]`.
pub fn build_groups_from_indices<'a>(
    indices: &[i32], groups_num: i32,
    offset_data: &'a mut Vec<i32>, index_data: &'a mut Vec<i32>,
) -> GroupedSpan<'a, i32> {
    offset_data.clear();
    offset_data.resize(groups_num as usize + 1, 0);
    build_reverse_offsets(indices, offset_data);
    index_data.clear();
    index_data.resize(indices.len(), 0);
    let offsets = OffsetIndices::new(offset_data);
    reverse_indices_in_groups(indices, offsets, index_data, true);
    GroupedSpan::new(OffsetIndices::new(offset_data), index_data)
}
/// Same, but grouped values are `values[position]` instead of positions.
pub fn build_groups_from_indices_masked<'a>(
    indices: &[i32], groups_num: i32,
    offset_data: &'a mut Vec<i32>, index_data: &'a mut Vec<i32>, values: &[i32],
) -> GroupedSpan<'a, i32> {
    // Reborrow so the grouped view's borrow of `index_data` ends before
    // the in-place remap below; the filled offsets/indices stay in the
    // vecs, and fresh views are built for the return value.
    let _ = build_groups_from_indices(indices, groups_num, &mut *offset_data, &mut *index_data);
    for slot in index_data.iter_mut() { *slot = values[*slot as usize]; }
    GroupedSpan::new(OffsetIndices::new(offset_data), index_data)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_and_reverse() {
        let offsets = OffsetIndices::new(&[0, 2, 2, 5]);
        assert_eq!(offsets.size(), 3);
        assert_eq!(offsets.total_size(), 5);
        assert_eq!(offsets.get(2), IndexRange::from_begin_end(2, 5));
        assert_eq!(offsets.find_group(3), 2);
        let mut map = [0; 5];
        build_reverse_map(offsets, &mut map);
        assert_eq!(map, [0, 0, 2, 2, 2]);
    }
    #[test]
    fn accumulate_and_build() {
        // Buffer holds counts plus a trailing zero slot for the total.
        let mut counts = [2, 0, 3, 0];
        let offsets = accumulate_counts_to_offsets(&mut counts, 0);
        assert_eq!(offsets.data(), &[0, 2, 2, 5]);
        let mut offset_data = Vec::new();
        let mut index_data = Vec::new();
        let grouped = build_groups_from_indices(
            &[1, 0, 1, 1], 2, &mut offset_data, &mut index_data);
        assert_eq!(grouped.offsets.data(), &[0, 1, 4]);
        assert_eq!(grouped.data, &[1, 0, 2, 3]);
        let mut results = [0; 4];
        reverse_indices_in_groups_value_groups(
            &[1, 0, 1, 1], OffsetIndices::new(&[0, 1, 4]), &mut results,
            OffsetIndices::new(&[0, 2, 4]));
        assert_eq!(results, [0, 0, 1, 1]);
    }
}
