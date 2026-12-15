//! Rust port of the PBVH shared-buffer range allocator.
//!
//! Nodes acquire sub-ranges of one growing GPU buffer. Released ranges
//! are kept for reuse; adjacent free ranges are merged lazily, on the
//! first acquisition after a batch of releases. Growth is the expensive
//! event callers watch for by comparing `size` between frames.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_pbvh_allocator.hh";
pub const ORIGINAL_LINES: u32 = 159;
pub const STATUS: &str = "written";

/// Half-open index range `[start, start + size)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange {
    pub start: i64,
    pub size: i64,
}

impl IndexRange {
    pub fn from_begin_size(start: i64, size: i64) -> Self {
        Self { start, size }
    }
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
    pub fn first(&self) -> i64 {
        self.start
    }
    pub fn last(&self) -> i64 {
        self.start + self.size - 1
    }
    pub fn drop_front(&self, n: i64) -> Self {
        Self { start: self.start + n, size: self.size - n }
    }
    pub fn contains(&self, index: i64) -> bool {
        index >= self.start && index < self.start + self.size
    }
}

#[derive(Clone, Debug, Default)]
pub struct RangeAllocator {
    size: i64,
    should_optimize: bool,
    released_ranges: Vec<IndexRange>,
}

impl RangeAllocator {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
    pub fn size(&self) -> i64 {
        self.size
    }
    /// Free ranges as currently tracked (before any pending merge).
    pub fn released_ranges(&self) -> &[IndexRange] {
        &self.released_ranges
    }

    /// Acquire `len` elements: first fit in released space, otherwise
    /// grow the virtual buffer. Returns the start offset.
    pub fn acquire(&mut self, len: i64) -> i64 {
        if len <= 0 {
            return 0;
        }
        if self.should_optimize {
            self.optimize();
            self.should_optimize = false;
        }
        for index in 0..self.released_ranges.len() {
            let range = self.released_ranges[index];
            if range.size >= len {
                let offset = range.start;
                let rest = range.drop_front(len);
                if rest.is_empty() {
                    self.released_ranges.remove(index);
                } else {
                    self.released_ranges[index] = rest;
                }
                return offset;
            }
        }
        let offset = self.size;
        self.size += len;
        offset
    }

    /// Return a previously acquired range to the free pool.
    pub fn release(&mut self, offset: i64, len: i64) {
        if len <= 0 {
            return;
        }
        self.released_ranges.push(IndexRange::from_begin_size(offset, len));
        self.should_optimize = true;
    }

    fn optimize(&mut self) {
        self.optimize_sort();
        self.optimize_merge();
        self.optimize_remove_empty();
        debug_assert!(self.validate());
    }

    fn optimize_sort(&mut self) {
        self.released_ranges.sort_by_key(|range| range.start);
    }

    fn optimize_merge(&mut self) {
        // Walk in start order, folding each range into its predecessor
        // when they touch; folded predecessors become empty and are
        // removed by the next step.
        let mut last_value: i64 = -2;
        let mut last_index: Option<usize> = None;
        for index in 0..self.released_ranges.len() {
            let range = self.released_ranges[index];
            if range.is_empty() {
                continue;
            }
            let mut merged = range;
            if range.first() == last_value + 1 {
                if let Some(prev_index) = last_index {
                    let prev = self.released_ranges[prev_index];
                    merged = IndexRange::from_begin_size(prev.first(), prev.size + range.size);
                    self.released_ranges[prev_index] =
                        IndexRange::from_begin_size(prev.first(), 0);
                }
            }
            self.released_ranges[index] = merged;
            last_value = merged.last();
            last_index = Some(index);
        }
    }

    fn optimize_remove_empty(&mut self) {
        self.released_ranges.retain(|range| !range.is_empty());
    }

    /// Debug invariant: free ranges are sorted, disjoint, non-adjacent.
    fn validate(&self) -> bool {
        let mut last_value: i64 = -2;
        for range in &self.released_ranges {
            if range.start == last_value + 1 || range.start <= last_value || range.is_empty() {
                return false;
            }
            last_value = range.last();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_then_reuses_released_space() {
        let mut alloc = RangeAllocator::new();
        assert!(alloc.is_empty());
        assert_eq!(alloc.acquire(10), 0);
        assert_eq!(alloc.acquire(5), 10);
        assert_eq!(alloc.size(), 15);
        alloc.release(0, 10);
        // First fit reuses the freed block and splits it.
        assert_eq!(alloc.acquire(4), 0);
        assert_eq!(alloc.size(), 15);
        assert_eq!(alloc.released_ranges(), &[IndexRange::from_begin_size(4, 6)]);
    }

    #[test]
    fn adjacent_releases_merge_before_reuse() {
        let mut alloc = RangeAllocator::new();
        let a = alloc.acquire(3);
        let b = alloc.acquire(3);
        let c = alloc.acquire(3);
        alloc.release(a, 3);
        alloc.release(c, 3);
        alloc.release(b, 3);
        // No single released range fits 9 until the merge runs.
        assert_eq!(alloc.acquire(9), 0);
        assert_eq!(alloc.size(), 9);
    }

    #[test]
    fn non_positive_requests_are_noops() {
        let mut alloc = RangeAllocator::new();
        assert_eq!(alloc.acquire(0), 0);
        assert_eq!(alloc.acquire(-2), 0);
        alloc.release(0, 0);
        assert!(alloc.is_empty());
        assert!(alloc.released_ranges().is_empty());
    }

    #[test]
    fn too_large_request_grows_past_free_space() {
        let mut alloc = RangeAllocator::new();
        alloc.acquire(4);
        alloc.release(0, 4);
        assert_eq!(alloc.acquire(6), 4);
        assert_eq!(alloc.size(), 10);
    }
}
