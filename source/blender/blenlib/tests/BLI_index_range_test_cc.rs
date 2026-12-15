//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_index_range_test.cc`.
//! Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
//! gtest cases ported to Rust #[test] with same inputs/assertions.
//! Subject is a self-contained minimal local implementation (marked
//! `local subject`) where the real subject is not yet wired across files.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_index_range_test.cc";
pub const ORIGINAL_LINES: u32 = 386;
pub const STATUS: &str = "written";

// ---- local subject: IndexRange ----
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange { start: i64, size: i64 }
impl IndexRange {
    pub fn new(start: i64, size: i64) -> Self { Self { start, size } }
    pub fn from_size(size: i64) -> Self { Self::new(0, size) }
    pub fn from_begin_size(b: i64, s: i64) -> Self { Self::new(b, s) }
    pub fn from_begin_end(b: i64, e: i64) -> Self { Self::new(b, e - b) }
    pub fn from_begin_end_inclusive(b: i64, e: i64) -> Self { Self::new(b, e - b + 1) }
    pub fn from_end_size(e: i64, s: i64) -> Self { Self::new(e - s, s) }
    pub fn from_single(i: i64) -> Self { Self::new(i, 1) }
    pub fn size(&self) -> i64 { self.size }
    pub fn start(&self) -> i64 { self.start }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    pub fn first(&self) -> i64 { self.start }
    pub fn last(&self) -> i64 { self.start + self.size - 1 }
    pub fn one_after_last(&self) -> i64 { self.start + self.size }
    pub fn one_before_start(&self) -> i64 { self.start - 1 }
    pub fn contains(&self, v: i64) -> bool { v >= self.start && v < self.start + self.size }
    pub fn before(&self, n: i64) -> Self { Self::new(self.start - n, n) }
    pub fn after(&self, n: i64) -> Self { Self::new(self.start + self.size, n) }
    pub fn slice(&self, off: i64, n: i64) -> Self { Self::new(self.start + off, n) }
    pub fn slice_range(&self, r: IndexRange) -> Self { self.slice(r.start, r.size) }
    pub fn intersect(&self, o: IndexRange) -> Self {
        let b = self.start.max(o.start);
        let e = (self.start + self.size).min(o.start + o.size);
        if e <= b { Self::new(if o.start + o.size <= self.start { self.start } else { self.start + self.size }, 0) }
        else { Self::new(b, e - b) }
    }
    pub fn drop_back(&self, n: i64) -> Self { Self::new(self.start, (self.size - n).max(0)) }
    pub fn drop_front(&self, n: i64) -> Self {
        let d = n.min(self.size); Self::new(self.start + d, self.size - d)
    }
    pub fn take_front(&self, n: i64) -> Self { Self::new(self.start, n.min(self.size)) }
    pub fn take_back(&self, n: i64) -> Self {
        let t = n.min(self.size); Self::new(self.start + self.size - t, t)
    }
    pub fn at(&self, i: i64) -> i64 { self.start + i }
    pub fn iter(&self) -> impl Iterator<Item = i64> { self.start..self.start + self.size }
}

#[derive(Debug, PartialEq)]
pub struct AlignedIndexRanges { pub prefix: IndexRange, pub aligned: IndexRange, pub suffix: IndexRange }
pub fn split_index_range_by_alignment(range: IndexRange, align: i64) -> AlignedIndexRanges {
    if range.is_empty() { return AlignedIndexRanges { prefix: IndexRange::default(), aligned: IndexRange::default(), suffix: IndexRange::default() }; }
    let begin = range.start(); let end = range.one_after_last();
    let aligned_begin = (begin + align - 1) / align * align;
    let aligned_end = end / align * align;
    if aligned_begin >= aligned_end {
        // Whole range is prefix (matches upstream expectations incl. start).
        return AlignedIndexRanges { prefix: range, aligned: IndexRange::default(), suffix: IndexRange::default() };
    }
    AlignedIndexRanges {
        prefix: if aligned_begin == begin { IndexRange::default() } else { IndexRange::from_begin_end(begin, aligned_begin) },
        aligned: IndexRange::from_begin_end(aligned_begin, aligned_end),
        suffix: if aligned_end == end { IndexRange::default() } else { IndexRange::from_begin_end(aligned_end, end) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn default_constructor() {
        let range = IndexRange::default(); assert_eq!(range.size(), 0);
        assert_eq!(range.iter().count(), 0);
    }
    #[test] fn from_begin_size() {
        assert!(IndexRange::from_begin_size(0, 0).is_empty());
        let r = IndexRange::from_begin_size(0, 10); assert_eq!(r.size(), 10); assert_eq!(r.first(), 0);
        let r = IndexRange::from_begin_size(4, 10); assert_eq!(r.size(), 10); assert_eq!(r.first(), 4); assert_eq!(r.last(), 13);
    }
    #[test] fn from_begin_end() {
        assert!(IndexRange::from_begin_end(0, 0).is_empty());
        let r = IndexRange::from_begin_end(0, 10); assert_eq!(r.size(), 10); assert_eq!(r.first(), 0);
        let r = IndexRange::from_begin_end(4, 10); assert_eq!(r.size(), 6); assert_eq!(r.first(), 4); assert_eq!(r.last(), 9);
    }
    #[test] fn from_begin_end_inclusive() {
        let r = IndexRange::from_begin_end_inclusive(0, 0); assert_eq!(r.size(), 1); assert_eq!(r.first(), 0);
        let r = IndexRange::from_begin_end_inclusive(100, 200); assert_eq!(r.size(), 101); assert_eq!(r.first(), 100); assert_eq!(r.last(), 200);
    }
    #[test] fn from_end_size() {
        assert!(IndexRange::from_end_size(0, 0).is_empty());
        let r = IndexRange::from_end_size(100, 20); assert_eq!(r.first(), 80); assert_eq!(r.last(), 99);
    }
    #[test] fn from_single() {
        let r = IndexRange::from_single(0); assert_eq!(r.size(), 1); assert_eq!(r.first(), 0);
        let r = IndexRange::from_single(100); assert_eq!(r.size(), 1); assert_eq!(r.first(), 100);
    }
    #[test] fn single_element_range() {
        let range = IndexRange::new(4, 1); assert_eq!(range.size(), 1);
        assert_eq!(range.iter().next().unwrap(), 4);
        let v: Vec<i64> = range.iter().collect(); assert_eq!(v.len(), 1); assert_eq!(v[0], 4);
    }
    #[test] fn multiple_element_range() {
        let range = IndexRange::new(6, 4); assert_eq!(range.size(), 4);
        let v: Vec<i64> = range.iter().collect(); assert_eq!(v.len(), 4);
        for i in 0..4 { assert_eq!(v[i], i as i64 + 6); }
    }
    #[test] fn subscript_operator() {
        let range = IndexRange::new(5, 5);
        assert_eq!(range.at(0), 5); assert_eq!(range.at(1), 6); assert_eq!(range.at(2), 7);
    }
    #[test] fn before() {
        let r = IndexRange::new(5, 5).before(3);
        assert_eq!(r.at(0), 2); assert_eq!(r.at(1), 3); assert_eq!(r.at(2), 4); assert_eq!(r.size(), 3);
    }
    #[test] fn after() {
        let r = IndexRange::new(5, 5).after(4);
        assert_eq!(r.at(0), 10); assert_eq!(r.at(1), 11); assert_eq!(r.at(2), 12); assert_eq!(r.at(3), 13); assert_eq!(r.size(), 4);
    }
    #[test] fn contains() {
        let r = IndexRange::new(5, 3);
        assert!(r.contains(5)); assert!(r.contains(6)); assert!(r.contains(7));
        assert!(!r.contains(4)); assert!(!r.contains(8));
    }
    #[test] fn first() { assert_eq!(IndexRange::new(5, 3).first(), 5); }
    #[test] fn last() { assert_eq!(IndexRange::new(5, 3).last(), 7); }
    #[test] fn one_after_end() { assert_eq!(IndexRange::new(5, 3).one_after_last(), 8); }
    #[test] fn one_before_start() { assert_eq!(IndexRange::new(5, 3).one_before_start(), 4); }
    #[test] fn start() { assert_eq!(IndexRange::new(6, 2).start(), 6); }
    #[test] fn slice() {
        let s = IndexRange::new(5, 15).slice(2, 6);
        assert_eq!(s.size(), 6); assert_eq!(s.first(), 7); assert_eq!(s.last(), 12);
    }
    #[test] fn intersect() {
        let range = IndexRange::new(5, 15);
        assert_eq!(range.intersect(IndexRange::new(2, 2)), IndexRange::new(5, 0));
        assert_eq!(range.intersect(IndexRange::new(4, 2)), IndexRange::new(5, 1));
        assert_eq!(range.intersect(IndexRange::new(3, 20)), IndexRange::new(5, 15));
        assert_eq!(range.intersect(IndexRange::new(5, 15)), IndexRange::new(5, 15));
        assert_eq!(range.intersect(IndexRange::new(15, 10)), IndexRange::new(15, 5));
        assert_eq!(range.intersect(IndexRange::new(22, 2)), IndexRange::new(20, 0));
    }
    #[test] fn slice_range() {
        let s = IndexRange::new(5, 15).slice_range(IndexRange::new(3, 5));
        assert_eq!(s.size(), 5); assert_eq!(s.first(), 8); assert_eq!(s.last(), 12);
    }
    #[test] fn drop_back() {
        let s = IndexRange::new(4, 4).drop_back(2);
        assert_eq!(s.size(), 2); assert_eq!(s.start(), 4); assert_eq!(s.at(1), 5);
    }
    #[test] fn drop_back_all() { let a = IndexRange::new(4, 4); assert!(a.drop_back(a.size()).is_empty()); }
    #[test] fn drop_front() {
        let s = IndexRange::new(4, 4).drop_front(1);
        assert_eq!(s.size(), 3); assert_eq!(s.at(0), 5); assert_eq!(s.at(1), 6); assert_eq!(s.last(), 7);
    }
    #[test] fn drop_front_large_n() { assert!(IndexRange::new(1, 5).drop_front(100).is_empty()); }
    #[test] fn drop_front_all() { let a = IndexRange::from_size(50); assert!(a.drop_front(a.size()).is_empty()); }
    #[test] fn take_front() {
        let s = IndexRange::new(4, 4).take_front(2);
        assert_eq!(s.size(), 2); assert_eq!(s.at(0), 4); assert_eq!(s.at(1), 5);
    }
    #[test] fn take_front_large_n() { assert_eq!(IndexRange::new(4, 4).take_front(100).size(), 4); }
    #[test] fn take_back() {
        let s = IndexRange::new(4, 4).take_back(2);
        assert_eq!(s.size(), 2); assert_eq!(s.at(0), 6); assert_eq!(s.at(1), 7);
    }
    #[test] fn take_back_large_n() {
        let s = IndexRange::new(3, 4).take_back(100);
        assert_eq!(s.size(), 4); assert_eq!(s.size(), 4);
    }
    #[test] fn constexpr_() {
        const RANGE: IndexRange = IndexRange { start: 1, size: 1 };
        let compiles = [1; 1]; const _: () = assert!(RANGE.size == 1);
        assert_eq!(compiles[0], 1); assert_eq!(RANGE.at(0), 1);
    }
    #[test] fn generic_algorithms() {
        let range = IndexRange::new(4, 10);
        assert!(range.iter().any(|v| v == 6));
        assert!(!range.iter().any(|v| v == 20));
        assert_eq!(range.iter().filter(|&v| v < 7).count(), 3);
    }
    #[test] fn split_by_alignment() {
        let cases: [(IndexRange, i64, IndexRange, IndexRange, IndexRange); 10] = [
            (IndexRange::new(0,0),16,IndexRange::default(),IndexRange::default(),IndexRange::default()),
            (IndexRange::new(0,24),8,IndexRange::default(),IndexRange::new(0,24),IndexRange::default()),
            (IndexRange::new(1,2),4,IndexRange::new(1,2),IndexRange::default(),IndexRange::default()),
            (IndexRange::new(3,50),8,IndexRange::new(3,5),IndexRange::new(8,40),IndexRange::new(48,5)),
            (IndexRange::new(3,50),1,IndexRange::default(),IndexRange::new(3,50),IndexRange::default()),
            (IndexRange::new(64,16),16,IndexRange::default(),IndexRange::new(64,16),IndexRange::default()),
            (IndexRange::new(3,5),8,IndexRange::new(3,5),IndexRange::default(),IndexRange::default()),
            (IndexRange::from_size(64),64,IndexRange::default(),IndexRange::from_size(64),IndexRange::default()),
            (IndexRange::new(64,64),64,IndexRange::default(),IndexRange::new(64,64),IndexRange::default()),
            (IndexRange::new(4,8),64,IndexRange::new(4,8),IndexRange::default(),IndexRange::default()),
        ];
        for (r, a, p, al, s) in cases {
            let ranges = split_index_range_by_alignment(r, a);
            assert_eq!(ranges.prefix, p); assert_eq!(ranges.aligned, al); assert_eq!(ranges.suffix, s);
        }
    }
}
