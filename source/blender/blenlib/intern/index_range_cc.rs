// Rust port of upstream Blender file `source/blender/blenlib/intern/index_range.cc`.
// Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/index_range.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Index range splitting by alignment and formatting.
use std::fmt;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange { start: i64, size: i64 }
impl IndexRange {
    pub fn new(start: i64, size: i64) -> Self {
        assert!(size >= 0);
        Self { start, size }
    }
    pub fn from_range(range: std::ops::Range<i64>) -> Self {
        Self::new(range.start, range.end - range.start)
    }
    pub fn start(&self) -> i64 { self.start }
    pub fn size(&self) -> i64 { self.size }
    pub fn one_after_last(&self) -> i64 { self.start + self.size }
    pub fn is_empty(&self) -> bool { self.size == 0 }
}
impl fmt::Display for IndexRange {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}, {})", self.start, self.one_after_last())
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AlignedIndexRanges {
    pub prefix: IndexRange,
    pub aligned: IndexRange,
    pub suffix: IndexRange,
}
/// Split into unaligned prefix, alignment-sized middle, and suffix.
pub fn split_index_range_by_alignment(range: IndexRange, alignment: i64)
    -> AlignedIndexRanges {
    assert!(alignment > 0 && (alignment as u64).is_power_of_two());
    let mask = alignment - 1;
    let start_chunk = range.start() & !mask;
    let end_chunk = range.one_after_last() & !mask;
    let mut out = AlignedIndexRanges::default();
    if start_chunk == end_chunk {
        out.prefix = range;
    } else {
        let prefix_size = if range.start() != start_chunk {
            alignment - (range.start() & mask)
        } else { 0 };
        let suffix_size = if range.one_after_last() != end_chunk {
            range.one_after_last() - end_chunk
        } else { 0 };
        out.prefix = IndexRange::new(range.start(), prefix_size);
        out.suffix = IndexRange::new(end_chunk, suffix_size);
        out.aligned = IndexRange::new(out.prefix.one_after_last(),
                                      range.size() - prefix_size - suffix_size);
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn split() {
        let r = split_index_range_by_alignment(IndexRange::new(3, 20), 8);
        assert_eq!(r.prefix, IndexRange::new(3, 5));
        assert_eq!(r.aligned, IndexRange::new(8, 8));
        assert_eq!(r.suffix, IndexRange::new(16, 7));
        assert_eq!(format!("{}", IndexRange::new(2, 3)), "[2, 5)");
        let small = split_index_range_by_alignment(IndexRange::new(1, 2), 8);
        assert_eq!(small.prefix, IndexRange::new(1, 2));
    }
}
