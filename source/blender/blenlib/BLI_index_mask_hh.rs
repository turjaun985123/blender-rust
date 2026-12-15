// Conversion of `source/blender/blenlib/BLI_index_mask.hh`.
// Original: `blender::IndexMask` — sorted unique `int64_t` indices stored
// in segments of at most `max_segment_size` (16384) `int16_t` offsets plus
// an `int64_t` segment offset; non-owning, memory supplied by
// `IndexMaskMemory`/`LinearAllocator`. Constructors `from_indices`,
// `from_bits`, `from_bools(_inverse)`, `from_ranges`, `from_repeating`,
// `from_every_nth`, `from_segments`, `from_union/difference/intersection`,
// `from_predicate`, slicing/shifting/complement, `foreach_*`, conversions
// to indices/bits/bools/ranges.
// Rust: owning `Vec<i64>` with the same sorted-unique invariant; segments
// are derived views aligned to `max_segment_size`. No allocator parameter.
// Omissions (written-partial): non-owning segment storage + linear
// allocator lifetime model, parallel `exec_mode` foreach, batch-predicate
// and grouped-span/offset-indices typed overloads (slice equivalents
// provided), `VArray<bool>`/`BitSpan` typed overloads (bool-slice and
// bit-word equivalents), `to_spans_and_ranges`, SIMD detail helpers.

use std::cmp::Ordering;
use std::collections::BTreeSet;

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_index_mask.hh";
pub const ORIGINAL_LINES: u32 = 1541;
pub const STATUS: &str = "written-partial";

/// Original: `index_mask::max_segment_size_shift`.
pub const MAX_SEGMENT_SIZE_SHIFT: i64 = 14;
/// Original: `index_mask::max_segment_size` (16384).
pub const MAX_SEGMENT_SIZE: i64 = 1 << MAX_SEGMENT_SIZE_SHIFT;
/// Original: `index_mask::max_segment_size_mask_low`.
pub const MAX_SEGMENT_SIZE_MASK_LOW: i64 = MAX_SEGMENT_SIZE - 1;
/// Original: `index_mask::max_segment_size_mask_high`.
pub const MAX_SEGMENT_SIZE_MASK_HIGH: i64 = !MAX_SEGMENT_SIZE_MASK_LOW;

/// Minimal local `IndexRange` (original: `BLI_index_range.hh`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IndexRange {
    start: i64,
    size: i64,
}
impl IndexRange {
    pub fn new(size: i64) -> Self {
        Self::from_start_size(0, size)
    }
    pub fn from_start_size(start: i64, size: i64) -> Self {
        assert!(size >= 0);
        Self { start, size }
    }
    pub fn from_begin_end_inclusive(begin: i64, end: i64) -> Self {
        Self::from_start_size(begin, end - begin + 1)
    }
    pub fn start(&self) -> i64 {
        self.start
    }
    pub fn size(&self) -> i64 {
        self.size
    }
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
    pub fn first(&self) -> i64 {
        assert!(!self.is_empty());
        self.start
    }
    pub fn last(&self) -> i64 {
        assert!(!self.is_empty());
        self.start + self.size - 1
    }
    pub fn one_after_last(&self) -> i64 {
        self.start + self.size
    }
    pub fn contains(&self, i: i64) -> bool {
        i >= self.start && i < self.one_after_last()
    }
    pub fn iter(&self) -> impl Iterator<Item = i64> {
        self.start..self.one_after_last()
    }
}

/// Original: `index_mask::RawMaskIterator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawMaskIterator {
    pub segment_i: i64,
    pub index_in_segment: i16,
}

/// Original: `index_mask::IndexMaskMemory` (linear allocator wrapper).
/// Rust masks own their storage, so this is a no-op token kept for API shape.
#[derive(Debug, Default)]
pub struct IndexMaskMemory;
impl IndexMaskMemory {
    pub fn new() -> Self {
        Self
    }
}

/// Original: `index_mask::IndexMaskSegment` (`OffsetSpan<int64_t, int16_t>`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IndexMaskSegment {
    offset: i64,
    indices: Vec<i16>,
}
impl IndexMaskSegment {
    pub fn new(offset: i64, indices: Vec<i16>) -> Self {
        debug_assert!(indices.windows(2).all(|w| w[0] < w[1]));
        Self { offset, indices }
    }
    pub fn offset(&self) -> i64 {
        self.offset
    }
    /// Original: `base_span()`.
    pub fn base_span(&self) -> &[i16] {
        &self.indices
    }
    pub fn size(&self) -> i64 {
        self.indices.len() as i64
    }
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }
    pub fn get(&self, i: i64) -> i64 {
        self.offset + self.indices[i as usize] as i64
    }
    pub fn first(&self) -> i64 {
        self.get(0)
    }
    pub fn last(&self) -> i64 {
        self.get(self.size() - 1)
    }
    pub fn iter(&self) -> impl Iterator<Item = i64> + '_ {
        self.indices.iter().map(move |&i| self.offset + i as i64)
    }
    /// Original: `slice(range)` / `slice(start, size)` (positions).
    pub fn slice(&self, start: i64, size: i64) -> Self {
        Self {
            offset: self.offset,
            indices: self.indices[start as usize..(start + size) as usize].to_vec(),
        }
    }
    /// Original: `shift(shift)`.
    pub fn shift(&self, shift: i64) -> Self {
        assert!(self.is_empty() || self.first() + shift >= 0);
        Self { offset: self.offset + shift, indices: self.indices.clone() }
    }
}

/// Original: `blender::IndexMask`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IndexMask {
    indices: Vec<i64>, // sorted, unique, >= 0
}

fn check_sorted_unique(indices: &[i64]) {
    debug_assert!(indices.iter().all(|&i| i >= 0));
    debug_assert!(indices.windows(2).all(|w| w[0] < w[1]));
}

impl IndexMask {
    /// Original: `IndexMask()`.
    pub fn new() -> Self {
        Self::default()
    }
    /// Original: `explicit IndexMask(int64_t size)` — range `[0, size)`.
    pub fn with_size(size: i64) -> Self {
        Self::from_range(IndexRange::new(size))
    }
    /// Original: `IndexMask(IndexRange)`.
    pub fn from_range(range: IndexRange) -> Self {
        Self { indices: range.iter().collect() }
    }
    fn from_sorted(indices: Vec<i64>) -> Self {
        check_sorted_unique(&indices);
        Self { indices }
    }
    /// Original: `from_indices(Span<T>, memory)` — asserts sorted unique.
    pub fn from_indices(indices: &[i64]) -> Self {
        check_sorted_unique(indices);
        Self { indices: indices.to_vec() }
    }
    /// Original: `from_bits(BitSpan, memory)`; bits are LSB-first words.
    pub fn from_bits(bits: &[u64], size: i64) -> Self {
        Self::from_sorted(
            (0..size).filter(|&i| bits[(i / 64) as usize] >> (i % 64) & 1 == 1).collect(),
        )
    }
    /// Original: `from_bits(universe, bits, memory)` — bit `pos` selects
    /// `universe[pos]`.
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
    /// Original: `from_bools(Span<bool>, memory)`.
    pub fn from_bools(bools: &[bool]) -> Self {
        Self::from_sorted(
            bools.iter().enumerate().filter(|(_, &b)| b).map(|(i, _)| i as i64).collect(),
        )
    }
    /// Original: `from_bools_inverse(Span<bool>, memory)`.
    pub fn from_bools_inverse(bools: &[bool]) -> Self {
        Self::from_sorted(
            bools.iter().enumerate().filter(|(_, &b)| !b).map(|(i, _)| i as i64).collect(),
        )
    }
    /// Original: `from_bools(universe, bools, memory)` (bool per universe pos).
    pub fn from_bools_in_universe(universe: &IndexMask, bools: &[bool]) -> Self {
        Self::from_sorted(
            universe
                .indices
                .iter()
                .zip(bools)
                .filter(|(_, &b)| b)
                .map(|(&i, _)| i)
                .collect(),
        )
    }
    pub fn from_bools_inverse_in_universe(universe: &IndexMask, bools: &[bool]) -> Self {
        Self::from_sorted(
            universe
                .indices
                .iter()
                .zip(bools)
                .filter(|(_, &b)| !b)
                .map(|(&i, _)| i)
                .collect(),
        )
    }
    /// Original: `from_ranges(offsets, range_sizes, memory)` approximated by
    /// explicit ranges.
    pub fn from_ranges(ranges: &[IndexRange]) -> Self {
        let set: BTreeSet<i64> = ranges.iter().flat_map(|r| r.iter()).collect();
        Self::from_sorted(set.into_iter().collect())
    }
    /// Original: `from_grouped_indices(GroupedSpan, memory)`.
    pub fn from_grouped_indices(groups: &[&[i64]]) -> Self {
        let set: BTreeSet<i64> = groups.iter().flat_map(|g| g.iter().copied()).collect();
        Self::from_sorted(set.into_iter().collect())
    }
    /// Original: `from_repeating(mask, repetitions, stride, initial_offset)`.
    pub fn from_repeating(
        mask: &IndexMask,
        repetitions: i64,
        stride: i64,
        initial_offset: i64,
    ) -> Self {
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
    /// Original: `from_every_nth(n, indices_num, initial_offset, memory)`.
    pub fn from_every_nth(n: i64, indices_num: i64, initial_offset: i64) -> Self {
        assert!(n >= 1);
        Self::from_repeating(&Self::with_size(1), indices_num, n, initial_offset)
    }
    /// Original: `from_segments(Span<IndexMaskSegment>, memory)` — segments
    /// must be ordered and non-overlapping.
    pub fn from_segments(segments: &[IndexMaskSegment]) -> Self {
        Self::from_sorted(segments.iter().flat_map(|s| s.iter()).collect())
    }
    /// Original: `from_union(a, b, memory)`.
    pub fn from_union(a: &IndexMask, b: &IndexMask) -> Self {
        Self::merge_op(a, b, |x, y| x || y)
    }
    /// Original: `from_union(Span<IndexMask>, memory)`.
    pub fn from_union_many(masks: &[IndexMask]) -> Self {
        let set: BTreeSet<i64> = masks.iter().flat_map(|m| m.indices.iter().copied()).collect();
        Self::from_sorted(set.into_iter().collect())
    }
    /// Original: `from_difference(a, b, memory)` — in `a`, not in `b`.
    pub fn from_difference(a: &IndexMask, b: &IndexMask) -> Self {
        Self::merge_op(a, b, |x, y| x && !y)
    }
    /// Original: `from_intersection(a, b, memory)`.
    pub fn from_intersection(a: &IndexMask, b: &IndexMask) -> Self {
        Self::merge_op(a, b, |x, y| x && y)
    }
    fn merge_op(a: &IndexMask, b: &IndexMask, keep: impl Fn(bool, bool) -> bool) -> Self {
        let (mut i, mut j) = (0, 0);
        let mut out = Vec::new();
        while i < a.indices.len() || j < b.indices.len() {
            let (val, in_a, in_b) = match (a.indices.get(i), b.indices.get(j)) {
                (Some(&x), Some(&y)) => match x.cmp(&y) {
                    Ordering::Less => (x, true, false),
                    Ordering::Greater => (y, false, true),
                    Ordering::Equal => (x, true, true),
                },
                (Some(&x), None) => (x, true, false),
                (None, Some(&y)) => (y, false, true),
                (None, None) => break,
            };
            if in_a {
                i += 1;
            }
            if in_b {
                j += 1;
            }
            if keep(in_a, in_b) {
                out.push(val);
            }
        }
        Self::from_sorted(out)
    }
    /// Original: `from_predicate(universe, predicate, memory)`.
    pub fn from_predicate(universe: &IndexMask, mut pred: impl FnMut(i64) -> bool) -> Self {
        Self::from_sorted(universe.indices.iter().copied().filter(|&i| pred(i)).collect())
    }
    /// Original: `from_initializers(Span<Initializer>, memory)` — each item
    /// is a single index or a range.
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

    pub fn size(&self) -> i64 {
        self.indices.len() as i64
    }
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }
    /// Original: `index_range()` — `[0, size)`.
    pub fn index_range(&self) -> IndexRange {
        IndexRange::new(self.size())
    }
    pub fn first(&self) -> i64 {
        *self.indices.first().expect("IndexMask::first on empty")
    }
    pub fn last(&self) -> i64 {
        *self.indices.last().expect("IndexMask::last on empty")
    }
    /// Original: `bounds()`.
    pub fn bounds(&self) -> IndexRange {
        if self.is_empty() {
            IndexRange::default()
        } else {
            IndexRange::from_begin_end_inclusive(self.first(), self.last())
        }
    }
    /// Original: `min_array_size()`.
    pub fn min_array_size(&self) -> i64 {
        if self.is_empty() {
            0
        } else {
            self.last() + 1
        }
    }
    pub fn as_slice(&self) -> &[i64] {
        &self.indices
    }
    /// Original: `operator[](i)`.
    pub fn get(&self, i: i64) -> i64 {
        self.indices[i as usize]
    }
    fn pos_of(&self, query: i64) -> Result<usize, usize> {
        self.indices.binary_search(&query)
    }
    /// Original: `find(query)`.
    pub fn find(&self, query: i64) -> Option<RawMaskIterator> {
        self.pos_of(query).ok().map(|p| self.index_to_iterator(p as i64))
    }
    /// Original: `find_larger_equal(query)`.
    pub fn find_larger_equal(&self, query: i64) -> Option<RawMaskIterator> {
        let p = self.pos_of(query).unwrap_or_else(|e| e);
        (p < self.indices.len()).then(|| self.index_to_iterator(p as i64))
    }
    /// Original: `find_smaller_equal(query)`.
    pub fn find_smaller_equal(&self, query: i64) -> Option<RawMaskIterator> {
        match self.pos_of(query) {
            Ok(p) => Some(self.index_to_iterator(p as i64)),
            Err(0) => None,
            Err(p) => Some(self.index_to_iterator((p - 1) as i64)),
        }
    }
    /// Original: `contains(query)`.
    pub fn contains(&self, query: i64) -> bool {
        self.pos_of(query).is_ok()
    }
    /// Segments are maximal runs sharing `index & MAX_SEGMENT_SIZE_MASK_HIGH`.
    fn segment_bounds(&self) -> Vec<(usize, usize)> {
        let mut bounds = Vec::new();
        let mut start = 0;
        for i in 1..=self.indices.len() {
            if i == self.indices.len()
                || self.indices[i] & MAX_SEGMENT_SIZE_MASK_HIGH
                    != self.indices[start] & MAX_SEGMENT_SIZE_MASK_HIGH
            {
                bounds.push((start, i));
                start = i;
            }
        }
        bounds
    }
    /// Original: `segments_num()`.
    pub fn segments_num(&self) -> i64 {
        self.segment_bounds().len() as i64
    }
    /// Original: `segment(segment_i)`.
    pub fn segment(&self, segment_i: i64) -> IndexMaskSegment {
        let (s, e) = self.segment_bounds()[segment_i as usize];
        let offset = self.indices[s] & MAX_SEGMENT_SIZE_MASK_HIGH;
        IndexMaskSegment::new(
            offset,
            self.indices[s..e].iter().map(|&i| (i - offset) as i16).collect(),
        )
    }
    pub fn segments(&self) -> Vec<IndexMaskSegment> {
        (0..self.segments_num()).map(|i| self.segment(i)).collect()
    }
    /// Original: `index_to_iterator(index)` (position -> raw iterator).
    pub fn index_to_iterator(&self, index: i64) -> RawMaskIterator {
        assert!(index >= 0 && index < self.size());
        for (seg_i, (s, e)) in self.segment_bounds().into_iter().enumerate() {
            if (index as usize) < e {
                return RawMaskIterator {
                    segment_i: seg_i as i64,
                    index_in_segment: (index as usize - s) as i16,
                };
            }
        }
        unreachable!()
    }
    /// Original: `iterator_to_index(it)`.
    pub fn iterator_to_index(&self, it: &RawMaskIterator) -> i64 {
        let (s, _) = self.segment_bounds()[it.segment_i as usize];
        (s + it.index_in_segment as usize) as i64
    }
    /// Original: `operator[](RawMaskIterator)`.
    pub fn get_at_iterator(&self, it: &RawMaskIterator) -> i64 {
        self.indices[self.iterator_to_index(it) as usize]
    }
    /// Original: `slice(start, size)` — by position.
    pub fn slice(&self, start: i64, size: i64) -> Self {
        Self::from_sorted(self.indices[start as usize..(start + size) as usize].to_vec())
    }
    pub fn slice_range(&self, range: IndexRange) -> Self {
        self.slice(range.start(), range.size())
    }
    /// Original: `slice_content(start, size)` — indices in `[start, start+size)`.
    pub fn slice_content(&self, start: i64, size: i64) -> Self {
        Self::from_sorted(
            self.indices.iter().copied().filter(|&i| i >= start && i < start + size).collect(),
        )
    }
    /// Original: `slice_and_shift(start, size, offset, memory)`.
    pub fn slice_and_shift(&self, start: i64, size: i64, offset: i64) -> Self {
        self.slice(start, size).shift(offset)
    }
    /// Original: `shift(offset, memory)`.
    pub fn shift(&self, offset: i64) -> Self {
        assert!(self.is_empty() || self.first() + offset >= 0);
        Self::from_sorted(self.indices.iter().map(|&i| i + offset).collect())
    }
    /// Original: `complement(universe, memory)`.
    pub fn complement(&self, universe: &IndexMask) -> Self {
        Self::from_difference(universe, self)
    }
    /// Original: `foreach_index(fn)` — `fn(index)`; serial only.
    pub fn foreach_index(&self, mut func: impl FnMut(i64)) {
        for &i in &self.indices {
            func(i);
        }
    }
    /// Original: `foreach_index` with position overload.
    pub fn foreach_index_with_pos(&self, mut func: impl FnMut(i64, i64)) {
        for (pos, &i) in self.indices.iter().enumerate() {
            func(i, pos as i64);
        }
    }
    /// Original: `foreach_segment(fn)`.
    pub fn foreach_segment(&self, mut func: impl FnMut(IndexMaskSegment)) {
        for seg in self.segments() {
            func(seg);
        }
    }
    /// Original: `foreach_range(fn)` — consecutive runs.
    pub fn foreach_range(&self, mut func: impl FnMut(IndexRange)) {
        for range in self.to_ranges() {
            func(range);
        }
    }
    /// Original: `to_indices<T>(MutableSpan<T>)` / `Vector<T> to_indices()`.
    pub fn to_indices(&self) -> Vec<i64> {
        self.indices.clone()
    }
    pub fn to_indices_i32(&self) -> Vec<i32> {
        self.indices.iter().map(|&i| i as i32).collect()
    }
    /// Original: `set_bits(MutableBitSpan, offset)` — sets bits, keeps others.
    pub fn set_bits(&self, bits: &mut [u64], offset: i64) {
        for &i in &self.indices {
            let p = i + offset;
            bits[(p / 64) as usize] |= 1u64 << (p % 64);
        }
    }
    /// Original: `to_bits(MutableBitSpan, offset)` — clears then sets.
    pub fn to_bits(&self, bits: &mut [u64], offset: i64) {
        bits.iter_mut().for_each(|w| *w = 0);
        self.set_bits(bits, offset);
    }
    /// Original: `to_bools(MutableSpan<bool>)`.
    pub fn to_bools(&self, bools: &mut [bool]) {
        bools.iter_mut().for_each(|b| *b = false);
        for &i in &self.indices {
            bools[i as usize] = true;
        }
    }
    /// Original: `to_range()` — Some iff consecutive.
    pub fn to_range(&self) -> Option<IndexRange> {
        if self.is_empty() {
            return Some(IndexRange::default());
        }
        (self.last() - self.first() + 1 == self.size())
            .then(|| IndexRange::from_start_size(self.first(), self.size()))
    }
    /// Original: `to_ranges()`.
    pub fn to_ranges(&self) -> Vec<IndexRange> {
        let mut ranges: Vec<IndexRange> = Vec::new();
        for &i in &self.indices {
            match ranges.last_mut() {
                Some(r) if r.one_after_last() == i => *r = IndexRange::from_start_size(r.start(), r.size() + 1),
                _ => ranges.push(IndexRange::from_start_size(i, 1)),
            }
        }
        ranges
    }
    /// Original: `to_ranges_invert(universe)`.
    pub fn to_ranges_invert(&self, universe: IndexRange) -> Vec<IndexRange> {
        Self::from_difference(&Self::from_range(universe), self).to_ranges()
    }
}

impl std::fmt::Display for IndexMask {
    /// Original: `operator<<(ostream, IndexMask)`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "IndexMask(size={}, indices={:?})", self.size(), self.indices)
    }
}
impl IntoIterator for IndexMask {
    type Item = i64;
    type IntoIter = std::vec::IntoIter<i64>;
    fn into_iter(self) -> Self::IntoIter {
        self.indices.into_iter()
    }
}
impl<'a> IntoIterator for &'a IndexMask {
    type Item = i64;
    type IntoIter = std::iter::Copied<std::slice::Iter<'a, i64>>;
    fn into_iter(self) -> Self::IntoIter {
        self.indices.iter().copied()
    }
}

/// Original: `IndexMask::Initializer` variant (index or range).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Initializer {
    Index(i64),
    Range(IndexRange),
}

/// Original: `index_mask::IndexMaskFromSegment` — reusable mask view over one
/// segment, updated in place.
#[derive(Debug, Default)]
pub struct IndexMaskFromSegment {
    mask: IndexMask,
}
impl IndexMaskFromSegment {
    pub fn new() -> Self {
        Self::default()
    }
    /// Original: `update(segment) -> const IndexMask&`.
    pub fn update(&mut self, segment: &IndexMaskSegment) -> &IndexMask {
        assert!(!segment.is_empty());
        self.mask = IndexMask::from_sorted(segment.iter().collect());
        &self.mask
    }
}

/// Original: `index_mask::build_static_indices_array()` / `get_static_indices_array()`.
pub fn build_static_indices_array() -> Vec<i16> {
    (0..MAX_SEGMENT_SIZE).map(|i| i as i16).collect()
}
pub fn get_static_indices_array() -> &'static [i16] {
    use std::sync::OnceLock;
    static DATA: OnceLock<Vec<i16>> = OnceLock::new();
    DATA.get_or_init(build_static_indices_array)
}

/// Original: `index_mask::build_reverse_map(mask, r_map)` — position of each
/// index in the mask, -1 for absent (caller pre-fills upstream; here filled).
pub fn build_reverse_map(mask: &IndexMask, r_map: &mut [i64]) {
    r_map.iter_mut().for_each(|v| *v = -1);
    for (pos, &i) in mask.indices.iter().enumerate() {
        r_map[i as usize] = pos as i64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constructors_and_ops() {
        let a = IndexMask::from_indices(&[1, 3, 5, 20000]);
        let b = IndexMask::from_bools(&[true, false, true, true]);
        assert_eq!(IndexMask::from_union(&a, &b).to_indices(), vec![0, 1, 2, 3, 5, 20000]);
        assert_eq!(IndexMask::from_intersection(&a, &b).to_indices(), vec![3]);
        assert_eq!(IndexMask::from_difference(&a, &b).to_indices(), vec![1, 5, 20000]);
        assert_eq!(a.segments_num(), 2);
        assert_eq!(a.segment(1).first(), 20000);
        assert!(a.contains(5) && !a.contains(4));
        assert_eq!(a.get_at_iterator(&a.find(5).unwrap()), 5);
        assert_eq!(a.slice(1, 2).to_indices(), vec![3, 5]);
        assert_eq!(a.slice_content(3, 10).to_indices(), vec![3, 5]);
        assert_eq!(a.shift(10).first(), 11);
        assert_eq!(IndexMask::from_every_nth(3, 4, 1).to_indices(), vec![1, 4, 7, 10]);
        assert_eq!(IndexMask::with_size(3).complement(&IndexMask::with_size(5)).to_indices(), vec![3, 4]);
        assert_eq!(IndexMask::from_indices(&[0, 1, 2, 5]).to_ranges().len(), 2);
        assert_eq!(IndexMask::from_indices(&[0, 1, 2]).to_range().unwrap().size(), 3);
    }
    #[test]
    fn bits_bools() {
        let m = IndexMask::from_bits(&[0b1011], 4);
        assert_eq!(m.to_indices(), vec![0, 1, 3]);
        let mut bools = [true; 4];
        m.to_bools(&mut bools);
        assert_eq!(bools, [true, true, false, true]);
        let mut rev = [0i64; 4];
        build_reverse_map(&m, &mut rev);
        assert_eq!(rev, [0, 1, -1, 2]);
    }
}
