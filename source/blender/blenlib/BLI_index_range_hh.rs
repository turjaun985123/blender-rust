// Rust port of upstream Blender file `source/blender/blenlib/BLI_index_range.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_index_range.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 373;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// `IndexRange`: an interval of non-negative integers `[start, start+size)`,
// used to reference consecutive array elements and to iterate indices.

use std::fmt;

#[derive(Clone, Copy, Debug, Default)]
pub struct IndexRange {
    start: i64,
    size: i64,
}
impl PartialEq for IndexRange {
    /// Empty ranges are all equal, regardless of start (upstream rule).
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size && (self.start == other.start || self.size == 0)
    }
}
impl Eq for IndexRange {}

/// Const-compatible equivalent of `<i64 as Ord>::max`, which is not yet
/// callable from `const fn` (E0658).
const fn max_i64(a: i64, b: i64) -> i64 {
    if a > b { a } else { b }
}

/// Const-compatible equivalent of `<i64 as Ord>::min`, which is not yet
/// callable from `const fn` (E0658).
const fn min_i64(a: i64, b: i64) -> i64 {
    if a < b { a } else { b }
}

impl IndexRange {
    pub const fn new(size: i64) -> Self {
        assert!(size >= 0);
        Self { start: 0, size }
    }
    pub const fn from_begin_size(begin: i64, size: i64) -> Self {
        assert!(begin >= 0 && size >= 0);
        Self { start: begin, size }
    }
    pub const fn from_begin_end(begin: i64, end: i64) -> Self {
        Self::from_begin_size(begin, end - begin)
    }
    pub const fn from_begin_end_inclusive(begin: i64, last: i64) -> Self {
        Self::from_begin_size(begin, last - begin + 1)
    }
    pub const fn from_end_size(end: i64, size: i64) -> Self {
        Self::from_begin_size(end - size, size)
    }
    pub const fn from_single(index: i64) -> Self { Self::from_begin_size(index, 1) }

    pub const fn size(&self) -> i64 { self.size }
    pub const fn is_empty(&self) -> bool { self.size == 0 }
    pub const fn start(&self) -> i64 { self.start }
    pub const fn index_range(&self) -> IndexRange { IndexRange::new(self.size) }
    /// Element at position `index` within the range.
    pub const fn get(&self, index: i64) -> i64 {
        assert!(index >= 0 && index < self.size);
        self.start + index
    }
    pub const fn first(&self) -> i64 {
        assert!(self.size > 0);
        self.start
    }
    /// `n`-th element from the end.
    pub const fn last(&self, n: i64) -> i64 {
        assert!(n >= 0 && n < self.size);
        self.start + self.size - 1 - n
    }
    pub const fn one_before_start(&self) -> i64 {
        assert!(self.start > 0);
        self.start - 1
    }
    pub const fn one_after_last(&self) -> i64 { self.start + self.size }
    pub const fn contains_value(&self, value: i64) -> bool {
        value >= self.start && value < self.start + self.size
    }
    pub const fn contains_range(&self, range: IndexRange) -> bool {
        if range.is_empty() { return true; }
        range.start >= self.start && range.one_after_last() <= self.one_after_last()
    }
    pub const fn with_new_end(&self, new_end: i64) -> IndexRange {
        IndexRange::from_begin_end(self.start, new_end)
    }
    /// Range of `n` elements starting right after this one.
    pub const fn after(&self, n: i64) -> IndexRange {
        assert!(n >= 0);
        IndexRange::from_begin_size(self.one_after_last(), n)
    }
    /// Range of `n` elements ending right before this one.
    pub const fn before(&self, n: i64) -> IndexRange {
        assert!(n >= 0);
        IndexRange::from_begin_size(self.start - n, n)
    }
    pub const fn slice(&self, start: i64, size: i64) -> IndexRange {
        assert!(start >= 0 && size >= 0);
        let new_start = self.start + start;
        assert!(new_start + size <= self.one_after_last() || size == 0);
        IndexRange::from_begin_size(new_start, size)
    }
    pub const fn slice_range(&self, range: IndexRange) -> IndexRange {
        self.slice(range.start, range.size)
    }
    /// Intersection; empty (but a valid slice of `self`) when disjoint.
    pub const fn intersect(&self, other: IndexRange) -> IndexRange {
        let old_end = self.one_after_last();
        let new_start = min_i64(old_end, max_i64(other.start, self.start));
        let new_end = max_i64(new_start, min_i64(old_end, other.one_after_last()));
        IndexRange::from_begin_size(new_start, new_end - new_start)
    }
    pub const fn drop_front(&self, n: i64) -> IndexRange {
        assert!(n >= 0);
        IndexRange::from_begin_size(self.start + n, max_i64(self.size - n, 0))
    }
    pub const fn drop_back(&self, n: i64) -> IndexRange {
        assert!(n >= 0);
        IndexRange::from_begin_size(self.start, max_i64(self.size - n, 0))
    }
    pub const fn take_front(&self, n: i64) -> IndexRange {
        assert!(n >= 0);
        IndexRange::from_begin_size(self.start, min_i64(self.size, n))
    }
    pub const fn take_back(&self, n: i64) -> IndexRange {
        assert!(n >= 0);
        let new_size = min_i64(self.size, n);
        IndexRange::from_begin_size(self.start + self.size - new_size, new_size)
    }
    pub const fn shift(&self, n: i64) -> IndexRange {
        IndexRange::from_begin_size(self.start + n, self.size)
    }
    pub fn iter(&self) -> std::ops::Range<i64> { self.start..self.one_after_last() }
}
impl IntoIterator for IndexRange {
    type Item = i64;
    type IntoIter = std::ops::Range<i64>;
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}
impl fmt::Display for IndexRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}, {})", self.start, self.one_after_last())
    }
}

/// A range split into unaligned prefix, aligned middle, unaligned suffix.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AlignedIndexRanges {
    pub prefix: IndexRange,
    pub aligned: IndexRange,
    pub suffix: IndexRange,
}

/// Split `range` so the middle part's boundaries are aligned to
/// `alignment` (a power of two).
pub fn split_index_range_by_alignment(range: IndexRange, alignment: i64) -> AlignedIndexRanges {
    assert!(alignment > 0 && (alignment & (alignment - 1)) == 0);
    let mask = alignment - 1;
    let start_chunk = range.start() & !mask;
    let end_chunk = range.one_after_last() & !mask;
    if start_chunk == end_chunk {
        return AlignedIndexRanges { prefix: range, ..Default::default() };
    }
    let prefix_size = if range.start() != start_chunk {
        alignment - (range.start() & mask)
    } else { 0 };
    let suffix_size = if range.one_after_last() != end_chunk {
        range.one_after_last() - end_chunk
    } else { 0 };
    let prefix = IndexRange::from_begin_size(range.start(), prefix_size);
    AlignedIndexRanges {
        prefix,
        suffix: IndexRange::from_begin_size(end_chunk, suffix_size),
        aligned: IndexRange::from_begin_size(
            prefix.one_after_last(), range.size() - prefix_size - suffix_size),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn range_ops() {
        let r = IndexRange::from_begin_end(3, 10);
        assert_eq!(r.size(), 7);
        assert_eq!(r.first(), 3);
        assert_eq!(r.last(0), 9);
        assert!(r.contains_value(9) && !r.contains_value(10));
        assert_eq!(r.slice(2, 3), IndexRange::from_begin_end(5, 8));
        assert_eq!(r.intersect(IndexRange::from_begin_end(8, 20)),
                   IndexRange::from_begin_end(8, 10));
        assert_eq!(r.drop_front(2).take_front(2), IndexRange::from_begin_end(5, 7));
        assert_eq!(r.iter().collect::<Vec<_>>(), vec![3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(format!("{r}"), "[3, 10)");
        assert_eq!(IndexRange::from_begin_size(5, 0), IndexRange::new(0));
    }
    #[test]
    fn alignment_split() {
        let parts = split_index_range_by_alignment(IndexRange::from_begin_end(3, 130), 64);
        assert_eq!(parts.prefix, IndexRange::from_begin_end(3, 64));
        assert_eq!(parts.aligned, IndexRange::from_begin_end(64, 128));
        assert_eq!(parts.suffix, IndexRange::from_begin_end(128, 130));
        let small = split_index_range_by_alignment(IndexRange::from_begin_end(3, 10), 64);
        assert_eq!(small.prefix, IndexRange::from_begin_end(3, 10));
        assert!(small.aligned.is_empty() && small.suffix.is_empty());
    }
}
