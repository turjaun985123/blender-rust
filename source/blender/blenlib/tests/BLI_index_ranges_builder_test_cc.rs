//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_index_ranges_builder_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (IndexRangesBuilder) below the header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_index_ranges_builder_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 80;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IndexRange {
    pub start: i64,
    pub size: i64,
}
impl IndexRange {
    pub fn from_begin_size(begin: i64, size: i64) -> Self {
        Self { start: begin, size }
    }
    pub fn from_begin_end(begin: i64, end: i64) -> Self {
        Self { start: begin, size: end - begin }
    }
    pub fn from_begin_end_inclusive(begin: i64, end: i64) -> Self {
        Self { start: begin, size: end - begin + 1 }
    }
    fn end_exclusive(&self) -> i64 {
        self.start + self.size
    }
}

/// Inline buffer token; `N` is the inline capacity from upstream.
pub struct IndexRangesBuilderBuffer<const N: usize>;

pub struct IndexRangesBuilder {
    ranges: Vec<IndexRange>,
    #[allow(dead_code)]
    inline_capacity: usize,
}
impl IndexRangesBuilder {
    pub fn new<const N: usize>(_buffer: &IndexRangesBuilderBuffer<N>) -> Self {
        Self { ranges: Vec::new(), inline_capacity: N }
    }
    pub fn size(&self) -> i64 {
        self.ranges.len() as i64
    }
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }
    pub fn add(&mut self, index: i64) {
        self.add_range(index, index + 1);
    }
    /// Adds `[begin, end)`; merges with the last range when adjacent to its end.
    pub fn add_range(&mut self, begin: i64, end: i64) {
        if let Some(last) = self.ranges.last_mut() {
            if begin <= last.end_exclusive() {
                let new_end = end.max(last.end_exclusive());
                last.size = new_end - last.start;
                return;
            }
        }
        self.ranges.push(IndexRange::from_begin_end(begin, end));
    }
}
impl std::ops::Index<usize> for IndexRangesBuilder {
    type Output = IndexRange;
    fn index(&self, index: usize) -> &IndexRange {
        &self.ranges[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty() {
        let builder_buffer = IndexRangesBuilderBuffer::<10>;
        let builder = IndexRangesBuilder::new(&builder_buffer);
        assert_eq!(builder.size(), 0);
        assert!(builder.is_empty());
    }

    #[test]
    fn single() {
        {
            let builder_buffer = IndexRangesBuilderBuffer::<10>;
            let mut builder = IndexRangesBuilder::new(&builder_buffer);
            builder.add(0);
            assert_eq!(builder.size(), 1);
            assert_eq!(builder[0], IndexRange::from_begin_size(0, 1));
        }
        {
            let builder_buffer = IndexRangesBuilderBuffer::<10>;
            let mut builder = IndexRangesBuilder::new(&builder_buffer);
            builder.add(10);
            assert_eq!(builder.size(), 1);
            assert_eq!(builder[0], IndexRange::from_begin_size(10, 1));
        }
    }

    #[test]
    fn multiple() {
        let builder_buffer = IndexRangesBuilderBuffer::<10>;
        let mut builder = IndexRangesBuilder::new(&builder_buffer);
        builder.add(3);
        builder.add(4);
        builder.add(5);
        builder.add(8);
        builder.add(9);
        builder.add_range(20, 100);
        builder.add_range(100, 130);
        assert_eq!(builder.size(), 3);
        assert_eq!(builder[0], IndexRange::from_begin_end_inclusive(3, 5));
        assert_eq!(builder[1], IndexRange::from_begin_end_inclusive(8, 9));
        assert_eq!(builder[2], IndexRange::from_begin_end(20, 130));
    }

    #[test]
    fn full() {
        {
            let builder_buffer = IndexRangesBuilderBuffer::<1>;
            let mut builder = IndexRangesBuilder::new(&builder_buffer);
            builder.add(10);
            builder.add(11);
            builder.add(12);
            assert_eq!(builder.size(), 1);
            assert_eq!(builder[0], IndexRange::from_begin_end_inclusive(10, 12));
        }
        {
            let builder_buffer = IndexRangesBuilderBuffer::<3>;
            let mut builder = IndexRangesBuilder::new(&builder_buffer);
            builder.add(100);
            builder.add(200);
            builder.add(300);
            assert_eq!(builder.size(), 3);
            assert_eq!(builder[0], IndexRange::from_begin_size(100, 1));
            assert_eq!(builder[1], IndexRange::from_begin_size(200, 1));
            assert_eq!(builder[2], IndexRange::from_begin_size(300, 1));
        }
    }
}
