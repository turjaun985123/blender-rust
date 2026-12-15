// Conversion of `source/blender/blenlib/intern/index_mask.cc`.
// Original: out-of-line `IndexMask` implementation — slicing/shifting,
// `from_segments` (+ `consolidate_index_mask_segments`), constructors
// `from_indices/bits/bools(_inverse)/ranges/grouped_indices/union/
// difference/intersection/initializers/predicate/batch_predicate`,
// `complement`, `to_indices`, `set_bits/to_bits/to_bools`, `to_ranges
// (_invert)`, `find(_larger/smaller_equal)`, `contains`, `from_repeating`,
// `from_every_nth`, `foreach_segment_zipped`, equality, `from_group_ids`,
// `foreach_group_with_indices`, `random_mask`, `build_reverse_map`,
// static index array/mask helpers, stream output.
// Rust: owning sorted-unique `Vec<i64>` mask (the header conversion in
// `BLI_index_mask_hh.rs` carries the segment view API; this file is
// self-contained as modules are not yet wired). Parallel segment
// collection (`ParallelSegmentsCollector`) becomes serial construction.
// Omissions (written-partial): segment/allocator storage layout, parallel
// construction and foreach, batch-predicate bit-parallel fast paths
// (semantics via per-index predicate), `VArray`/`BitSpan` typed overloads
// (slice equivalents), upstream RNG stream for `random_mask` (seeded LCG).

use std::collections::BTreeSet;

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/index_mask.cc";
pub const ORIGINAL_LINES: u32 = 1460;
pub const STATUS: &str = "written-partial";

/// Original: `index_mask::max_segment_size`.
pub const MAX_SEGMENT_SIZE: i64 = 16384;

/// Half-open index range (original: `IndexRange`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IndexRange {
    pub start: i64,
    pub size: i64,
}
impl IndexRange {
    pub fn new(size: i64) -> Self {
        Self { start: 0, size }
    }
    pub fn from_start_size(start: i64, size: i64) -> Self {
        Self { start, size }
    }
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
    pub fn one_after_last(&self) -> i64 {
        self.start + self.size
    }
    pub fn iter(&self) -> impl Iterator<Item = i64> {
        self.start..self.one_after_last()
    }
}

/// Segment view: offset + sorted `i16` offsets (original `IndexMaskSegment`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexMaskSegment {
    pub offset: i64,
    pub indices: Vec<i16>,
}
impl IndexMaskSegment {
    pub fn iter(&self) -> impl Iterator<Item = i64> + '_ {
        self.indices.iter().map(move |&i| self.offset + i as i64)
    }
    pub fn size(&self) -> i64 {
        self.indices.len() as i64
    }
}

/// Original: `blender::IndexMask` (owning form; see header note).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IndexMask {
    indices: Vec<i64>,
}

impl IndexMask {
    pub fn new() -> Self {
        Self::default()
    }
    /// Original: `IndexMask(size)` / `IndexMask(IndexRange)`.
    pub fn with_size(size: i64) -> Self {
        Self::from_range(IndexRange::new(size))
    }
    pub fn from_range(range: IndexRange) -> Self {
        Self { indices: range.iter().collect() }
    }
    fn from_sorted(indices: Vec<i64>) -> Self {
        debug_assert!(indices.windows(2).all(|w| w[0] < w[1]));
        debug_assert!(indices.iter().all(|&i| i >= 0));
        Self { indices }
    }
    pub fn size(&self) -> i64 {
        self.indices.len() as i64
    }
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }
    pub fn first(&self) -> i64 {
        *self.indices.first().expect("empty mask")
    }
    pub fn last(&self) -> i64 {
        *self.indices.last().expect("empty mask")
    }
    pub fn min_array_size(&self) -> i64 {
        if self.is_empty() { 0 } else { self.last() + 1 }
    }
    pub fn as_slice(&self) -> &[i64] {
        &self.indices
    }
    pub fn get(&self, i: i64) -> i64 {
        self.indices[i as usize]
    }

    // --- Slicing / shifting (original `slice`, `slice_content`,
    // `slice_and_shift`, `shift`) ---
    pub fn slice(&self, start: i64, size: i64) -> Self {
        Self::from_sorted(self.indices[start as usize..(start + size) as usize].to_vec())
    }
    pub fn slice_content(&self, start: i64, size: i64) -> Self {
        Self::from_sorted(
            self.indices.iter().copied().filter(|&i| i >= start && i < start + size).collect(),
        )
    }
    pub fn shift(&self, offset: i64) -> Self {
        assert!(self.is_empty() || self.first() + offset >= 0);
        Self::from_sorted(self.indices.iter().map(|&i| i + offset).collect())
    }
    pub fn slice_and_shift(&self, start: i64, size: i64, offset: i64) -> Self {
        self.slice(start, size).shift(offset)
    }

    // --- Constructors ---
    /// Original: `from_segments` (segments ordered, non-overlapping;
    /// consolidated via `consolidate_index_mask_segments` upstream).
    pub fn from_segments(segments: &[IndexMaskSegment]) -> Self {
        Self::from_sorted(segments.iter().flat_map(|s| s.iter()).collect())
    }
    /// Original: `complement(universe)`.
    pub fn complement(&self, universe: &IndexMask) -> Self {
        Self::from_difference(universe, self)
    }
    /// Original: `from_indices(Span<T>)` — sorted unique input.
    pub fn from_indices(indices: &[i64]) -> Self {
        Self::from_sorted(indices.to_vec())
    }
    /// Original: `from_bits(BitSpan)`; LSB-first words over `[0, size)`.
    pub fn from_bits(bits: &[u64], size: i64) -> Self {
        Self::from_sorted(
            (0..size).filter(|&i| bits[(i / 64) as usize] >> (i % 64) & 1 == 1).collect(),
        )
    }
    /// Original: `from_bits(universe, bits)`.
    pub fn from_bits_in_universe(universe: &IndexMask, bits: &[u64]) -> Self {
        Self::from_sorted(
            universe
                .indices
                .iter()
                .enumerate()
                .filter(|(pos, _)| bits[pos / 64] >> (pos % 64) & 1 == 1)
                .map(|(_, &i)| i)
                .collect(),
        )
    }
    /// Original: `from_bools` / `from_bools_inverse` (span and universe forms).
    pub fn from_bools(bools: &[bool]) -> Self {
        Self::from_sorted(bools.iter().enumerate().filter(|(_, &b)| b).map(|(i, _)| i as i64).collect())
    }
    pub fn from_bools_inverse(bools: &[bool]) -> Self {
        Self::from_sorted(bools.iter().enumerate().filter(|(_, &b)| !b).map(|(i, _)| i as i64).collect())
    }
    pub fn from_bools_in_universe(universe: &IndexMask, bools: &[bool], inverse: bool) -> Self {
        Self::from_sorted(
            universe
                .indices
                .iter()
                .zip(bools)
                .filter(|(_, &b)| b != inverse)
                .map(|(&i, _)| i)
                .collect(),
        )
    }
    /// Original: `from_ranges(offsets, range_sizes)` as explicit ranges.
    pub fn from_ranges(ranges: &[IndexRange]) -> Self {
        let set: BTreeSet<i64> = ranges.iter().flat_map(|r| r.iter()).collect();
        Self::from_sorted(set.into_iter().collect())
    }
    /// Original: `from_grouped_indices(GroupedSpan)`.
    pub fn from_grouped_indices(groups: &[&[i64]]) -> Self {
        let set: BTreeSet<i64> = groups.iter().flat_map(|g| g.iter().copied()).collect();
        Self::from_sorted(set.into_iter().collect())
    }
    /// Original: `from_union(a, b)` / `from_union(Span<IndexMask>)`.
    pub fn from_union(a: &IndexMask, b: &IndexMask) -> Self {
        Self::set_op(a, b, |x, y| x || y)
    }
    pub fn from_union_many(masks: &[IndexMask]) -> Self {
        let set: BTreeSet<i64> = masks.iter().flat_map(|m| m.indices.iter().copied()).collect();
        Self::from_sorted(set.into_iter().collect())
    }
    /// Original: `from_difference(a, b)`.
    pub fn from_difference(a: &IndexMask, b: &IndexMask) -> Self {
        Self::set_op(a, b, |x, y| x && !y)
    }
    /// Original: `from_intersection(a, b)`.
    pub fn from_intersection(a: &IndexMask, b: &IndexMask) -> Self {
        Self::set_op(a, b, |x, y| x && y)
    }
    fn set_op(a: &IndexMask, b: &IndexMask, keep: impl Fn(bool, bool) -> bool) -> Self {
        let (mut i, mut j) = (0, 0);
        let mut out = Vec::new();
        while i < a.indices.len() || j < b.indices.len() {
            let (v, in_a, in_b) = match (a.indices.get(i), b.indices.get(j)) {
                (Some(&x), Some(&y)) if x < y => (x, true, false),
                (Some(&x), Some(&y)) if x > y => (y, false, true),
                (Some(&x), Some(_)) => (x, true, true),
                (Some(&x), None) => (x, true, false),
                (None, Some(&y)) => (y, false, true),
                (None, None) => break,
            };
            i += in_a as usize;
            j += in_b as usize;
            if keep(in_a, in_b) {
                out.push(v);
            }
        }
        Self::from_sorted(out)
    }
    /// Original: `from_initializers` (index or range items).
    pub fn from_initializers(items: &[Initializer]) -> Self {
        let mut set = BTreeSet::new();
        for item in items {
            match item {
                Initializer::Index(i) => {
                    set.insert(*i);
                }
                Initializer::Range(r) => set.extend(r.iter()),
            }
        }
        Self::from_sorted(set.into_iter().collect())
    }
    /// Original: `from_predicate(universe, pred)` and
    /// `from_batch_predicate` (batching is a performance detail).
    pub fn from_predicate(universe: &IndexMask, mut pred: impl FnMut(i64) -> bool) -> Self {
        Self::from_sorted(universe.indices.iter().copied().filter(|&i| pred(i)).collect())
    }
    /// Original: `from_repeating(mask, repetitions, stride, initial_offset)`.
    pub fn from_repeating(mask: &IndexMask, repetitions: i64, stride: i64, initial_offset: i64) -> Self {
        if mask.is_empty() || repetitions == 0 {
            return Self::new();
        }
        assert!(mask.last() < stride);
        let mut out = Vec::with_capacity(mask.indices.len() * repetitions as usize);
        for rep in 0..repetitions {
            out.extend(mask.indices.iter().map(|&i| initial_offset + rep * stride + i));
        }
        Self::from_sorted(out)
    }
    /// Original: `from_every_nth(n, indices_num, initial_offset)`.
    pub fn from_every_nth(n: i64, indices_num: i64, initial_offset: i64) -> Self {
        assert!(n >= 1);
        Self::from_repeating(&Self::with_size(1), indices_num, n, initial_offset)
    }
    /// Original: `from_group_ids(universe, group_ids)` — one mask per group
    /// id, groups in order of first appearance in the universe. (Upstream
    /// renumbers ids via `group_ids_to_indices` the same way.)
    pub fn from_group_ids(universe: &IndexMask, group_ids: &[i32]) -> Vec<IndexMask> {
        assert!(group_ids.len() as i64 >= universe.min_array_size());
        let mut order: Vec<i32> = Vec::new();
        let mut groups: Vec<Vec<i64>> = Vec::new();
        for &index in &universe.indices {
            let gid = group_ids[index as usize];
            match order.iter().position(|&g| g == gid) {
                Some(pos) => groups[pos].push(index),
                None => {
                    order.push(gid);
                    groups.push(vec![index]);
                }
            }
        }
        groups.into_iter().map(Self::from_sorted).collect()
    }
    /// Original: `from_group_ids(group_ids)` over the full range.
    pub fn from_group_ids_all(group_ids: &[i32]) -> Vec<IndexMask> {
        Self::from_group_ids(&Self::with_size(group_ids.len() as i64), group_ids)
    }

    // --- Conversions out ---
    /// Original: `to_indices<T>()`.
    pub fn to_indices(&self) -> Vec<i64> {
        self.indices.clone()
    }
    /// Original: `set_bits(bits, offset)` (keeps other bits).
    pub fn set_bits(&self, bits: &mut [u64], offset: i64) {
        for &i in &self.indices {
            let p = i + offset;
            bits[(p / 64) as usize] |= 1u64 << (p % 64);
        }
    }
    /// Original: `to_bits(bits, offset)` (clears first).
    pub fn to_bits(&self, bits: &mut [u64], offset: i64) {
        bits.iter_mut().for_each(|w| *w = 0);
        self.set_bits(bits, offset);
    }
    /// Original: `to_bools(bools)`.
    pub fn to_bools(&self, bools: &mut [bool]) {
        bools.iter_mut().for_each(|b| *b = false);
        for &i in &self.indices {
            bools[i as usize] = true;
        }
    }
    /// Original: `to_ranges()`.
    pub fn to_ranges(&self) -> Vec<IndexRange> {
        let mut ranges: Vec<IndexRange> = Vec::new();
        for &i in &self.indices {
            match ranges.last_mut() {
                Some(r) if r.one_after_last() == i => r.size += 1,
                _ => ranges.push(IndexRange::from_start_size(i, 1)),
            }
        }
        ranges
    }
    /// Original: `to_ranges_invert(universe)`.
    pub fn to_ranges_invert(&self, universe: IndexRange) -> Vec<IndexRange> {
        Self::from_difference(&Self::from_range(universe), self).to_ranges()
    }

    // --- Search (original `find`, `find_larger_equal`,
    // `find_smaller_equal`, `contains`; positions instead of RawMaskIterator) ---
    pub fn find(&self, query: i64) -> Option<i64> {
        self.indices.binary_search(&query).ok().map(|p| p as i64)
    }
    pub fn find_larger_equal(&self, query: i64) -> Option<i64> {
        let p = self.indices.binary_search(&query).unwrap_or_else(|e| e);
        (p < self.indices.len()).then_some(p as i64)
    }
    pub fn find_smaller_equal(&self, query: i64) -> Option<i64> {
        match self.indices.binary_search(&query) {
            Ok(p) => Some(p as i64),
            Err(0) => None,
            Err(p) => Some((p - 1) as i64),
        }
    }
    pub fn contains(&self, query: i64) -> bool {
        self.indices.binary_search(&query).is_ok()
    }

    pub fn foreach_index(&self, mut func: impl FnMut(i64, i64)) {
        for (pos, &i) in self.indices.iter().enumerate() {
            func(i, pos as i64);
        }
    }
    /// Segments aligned to `MAX_SEGMENT_SIZE` (original `segment(i)`).
    pub fn segments(&self) -> Vec<IndexMaskSegment> {
        let mut segments: Vec<IndexMaskSegment> = Vec::new();
        for &i in &self.indices {
            let offset = i & !(MAX_SEGMENT_SIZE - 1);
            match segments.last_mut() {
                Some(s) if s.offset == offset => s.indices.push((i - offset) as i16),
                _ => segments.push(IndexMaskSegment { offset, indices: vec![(i - offset) as i16] }),
            }
        }
        segments
    }
    /// Original: `foreach_segment_zipped(masks, fn)` — all masks same size;
    /// callback receives one segment per mask, returns false to stop.
    /// Segments are split at the finest common boundaries so positions align.
    pub fn foreach_segment_zipped(masks: &[IndexMask], mut func: impl FnMut(&[IndexMaskSegment]) -> bool) {
        assert!(!masks.is_empty());
        assert!(masks.iter().all(|m| m.size() == masks[0].size()));
        // Chunk positions by segment boundaries of every mask.
        let mut cuts: BTreeSet<i64> = BTreeSet::from([0, masks[0].size()]);
        for mask in masks {
            let mut pos = 0;
            for seg in mask.segments() {
                pos += seg.size();
                cuts.insert(pos);
            }
        }
        let cuts: Vec<i64> = cuts.into_iter().collect();
        for pair in cuts.windows(2) {
            let (start, end) = (pair[0], pair[1]);
            if start == end {
                continue;
            }
            let segs: Vec<IndexMaskSegment> = masks
                .iter()
                .map(|m| {
                    let slice = &m.indices[start as usize..end as usize];
                    let offset = slice[0] & !(MAX_SEGMENT_SIZE - 1);
                    IndexMaskSegment {
                        offset,
                        indices: slice.iter().map(|&i| (i - offset) as i16).collect(),
                    }
                })
                .collect();
            if !func(&segs) {
                break;
            }
        }
    }
}

impl std::fmt::Display for IndexMask {
    /// Original: `operator<<(ostream, IndexMask)`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "IndexMask(size={}, indices={:?})", self.size(), self.indices)
    }
}

/// Original: `IndexMask::Initializer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Initializer {
    Index(i64),
    Range(IndexRange),
}

/// Original: `index_mask::build_reverse_map(mask, r_map)` (-1 = absent).
pub fn build_reverse_map(mask: &IndexMask, r_map: &mut [i64]) {
    r_map.iter_mut().for_each(|v| *v = -1);
    for (pos, &i) in mask.indices.iter().enumerate() {
        r_map[i as usize] = pos as i64;
    }
}
/// Original: `build_static_indices_array()`.
pub fn build_static_indices_array() -> Vec<i16> {
    (0..MAX_SEGMENT_SIZE).map(|i| i as i16).collect()
}
/// Original: `get_static_index_mask_for_min_size(min_size)` — mask of
/// `[0, min_size)` (upstream caches static masks; here constructed).
pub fn get_static_index_mask_for_min_size(min_size: i64) -> IndexMask {
    IndexMask::with_size(min_size)
}
/// Original: `consolidate_index_mask_segments(segments, ...)` — merge
/// adjacent segments that fit one segment window; returns new count.
pub fn consolidate_index_mask_segments(segments: &mut Vec<IndexMaskSegment>) -> i64 {
    let mut out: Vec<IndexMaskSegment> = Vec::new();
    for seg in segments.drain(..) {
        match out.last_mut() {
            Some(prev)
                if prev.offset == seg.offset
                    && prev.indices.last().map_or(true, |&l| {
                        seg.indices.first().map_or(true, |&f| l < f)
                    }) =>
            {
                prev.indices.extend(seg.indices);
            }
            _ => out.push(seg),
        }
    }
    *segments = out;
    segments.len() as i64
}
/// Original: `foreach_group_with_indices(mask, group_ids-ish, fn)` —
/// groups consecutive mask indices sharing a group id; callback gets
/// `(group_id, indices)`. (Upstream signature takes offsets; ids here.)
pub fn foreach_group_with_indices(
    mask: &IndexMask,
    group_ids: &[i32],
    mut func: impl FnMut(i32, &[i64]),
) {
    let mut start = 0;
    while start < mask.indices.len() {
        let gid = group_ids[mask.indices[start] as usize];
        let mut end = start + 1;
        while end < mask.indices.len() && group_ids[mask.indices[end] as usize] == gid {
            end += 1;
        }
        func(gid, &mask.indices[start..end]);
        start = end;
    }
}
/// Original: `random_mask(mask, size, rng)` / `random_mask(universe_size,
/// size, rng)` — `size` distinct indices chosen uniformly. Seeded LCG +
/// partial Fisher-Yates (upstream RNG stream not reproduced).
pub fn random_mask(mask: &IndexMask, size: i64, seed: u64) -> IndexMask {
    assert!(size >= 0 && size <= mask.size());
    let mut pool = mask.indices.clone();
    let mut state = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut next = move || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 33) as usize
    };
    for i in 0..size as usize {
        let j = i + next() % (pool.len() - i);
        pool.swap(i, j);
    }
    let mut chosen: Vec<i64> = pool[..size as usize].to_vec();
    chosen.sort_unstable();
    IndexMask::from_sorted(chosen)
}
pub fn random_mask_universe(universe_size: i64, size: i64, seed: u64) -> IndexMask {
    random_mask(&IndexMask::with_size(universe_size), size, seed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constructors() {
        assert_eq!(IndexMask::from_bools(&[true, false, true]).to_indices(), vec![0, 2]);
        assert_eq!(IndexMask::from_bools_inverse(&[true, false, true]).to_indices(), vec![1]);
        assert_eq!(
            IndexMask::from_ranges(&[IndexRange::from_start_size(2, 3), IndexRange::new(1)])
                .to_indices(),
            vec![0, 2, 3, 4]
        );
        assert_eq!(IndexMask::from_every_nth(2, 3, 1).to_indices(), vec![1, 3, 5]);
        let groups = IndexMask::from_group_ids_all(&[10, 20, 10, 20, 10]);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].to_indices(), vec![0, 2, 4]);
        assert_eq!(groups[1].to_indices(), vec![1, 3]);
    }
    #[test]
    fn slice_find_random() {
        let m = IndexMask::from_indices(&[1, 4, 9, 16]);
        assert_eq!(m.slice(1, 2).to_indices(), vec![4, 9]);
        assert_eq!(m.slice_content(4, 6).to_indices(), vec![4, 9]);
        assert_eq!(m.find(9), Some(2));
        assert_eq!(m.find_larger_equal(5), Some(2));
        assert_eq!(m.find_smaller_equal(5), Some(1));
        assert_eq!(m.find_smaller_equal(0), None);
        let r = random_mask(&m, 2, 42);
        assert_eq!(r.size(), 2);
        assert!(r.as_slice().iter().all(|i| m.contains(*i)));
        let mut seen = Vec::new();
        IndexMask::foreach_segment_zipped(&[m.clone(), m.shift(100)], |segs| {
            seen.push((segs[0].size(), segs[1].offset));
            true
        });
        assert_eq!(seen.iter().map(|s| s.0).sum::<i64>(), 4);
    }
}
