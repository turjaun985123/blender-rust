//! Rust port of upstream Blender file `source/blender/blenlib/BLI_index_ranges_builder.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_index_ranges_builder.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 125;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Builds many index ranges in a fixed-capacity buffer. Indices/ranges are
//! added in ascending order; consecutive ones are joined automatically.

/// Signed integer usable as a range bound (upstream requires a signed type).
pub trait RangeInt: Copy + Ord + From<i8> + std::ops::Add<Output = Self> {
    fn to_i64(self) -> i64;
}
macro_rules! range_int { ($($t:ty),*) => {$( impl RangeInt for $t {
    fn to_i64(self) -> i64 { self as i64 } } )*} }
range_int!(i16, i32, i64, isize);

/// One collected range, as `[start, end)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange { pub start: i64, pub size: i64 }
impl IndexRange {
    pub fn from_begin_end(start: i64, end: i64) -> Self { Self { start, size: end - start } }
    pub fn one_after_last(&self) -> i64 { self.start + self.size }
    pub fn is_empty(&self) -> bool { self.size == 0 }
}

/// Fixed-capacity builder over caller-provided storage laid out as
/// `[-1, start, end, start, end, ...]`, exactly like upstream.
pub struct IndexRangesBuilder<'a, T: RangeInt> {
    data: &'a mut [T],
    /// Index of the last written slot (`c_` upstream); 0 before any range.
    c: usize,
}

impl<'a, T: RangeInt> IndexRangesBuilder<'a, T> {
    pub fn new(data: &'a mut [T]) -> Self {
        assert!(!data.is_empty(), "buffer must hold at least the dummy prefix");
        data[0] = T::from(-1);
        Self { data, c: 0 }
    }
    /// Add one index; it must be larger than any previously added index.
    /// Returns true when it started a new range.
    pub fn add(&mut self, index: T) -> bool { self.add_range(index, index + T::from(1)) }
    /// Add `[start, end)`; it must start at or after the previous end.
    /// Returns true when it started a new range (false when it extended one).
    pub fn add_range(&mut self, start: T, end: T) -> bool {
        assert!(start >= self.data[self.c], "indices must be ascending");
        assert!(start >= T::from(0));
        assert!(start < end);
        let is_new_range = start > self.data[self.c];
        assert!(!is_new_range || self.size() < self.capacity(), "builder capacity exceeded");
        // Branchless upstream: either overwrite the last end, or append a pair.
        if is_new_range { self.c += 1; }
        self.data[self.c] = start;
        if is_new_range { self.c += 1; }
        self.data[self.c] = end;
        is_new_range
    }
    /// Number of collected ranges.
    pub fn size(&self) -> i64 { (self.c / 2) as i64 }
    /// How many ranges this builder can hold at most.
    pub fn capacity(&self) -> i64 { (self.data.len() / 2) as i64 }
    pub fn is_empty(&self) -> bool { self.c == 0 }
    pub fn index_range(&self) -> IndexRange { IndexRange { start: 0, size: self.size() } }
    pub fn get(&self, i: i64) -> IndexRange {
        assert!(i >= 0 && i < self.size());
        let i = i as usize;
        IndexRange::from_begin_end(self.data[1 + 2 * i].to_i64(), self.data[2 + 2 * i].to_i64())
    }
    pub fn ranges(&self) -> Vec<IndexRange> { (0..self.size()).map(|i| self.get(i)).collect() }
    /// Storage slots needed to hold `ranges_num` ranges.
    pub const fn buffer_size_for_ranges_num(ranges_num: i64) -> i64 { ranges_num * 2 + 1 }
}

/// Owning fixed-size storage for an [`IndexRangesBuilder`].
pub struct IndexRangesBuilderBuffer<T: RangeInt, const MAX_RANGES: usize> {
    pub data: Vec<T>,
    _marker: std::marker::PhantomData<T>,
}
impl<T: RangeInt, const MAX_RANGES: usize> IndexRangesBuilderBuffer<T, MAX_RANGES> {
    pub fn new() -> Self {
        Self { data: vec![T::from(0); MAX_RANGES * 2 + 1], _marker: std::marker::PhantomData }
    }
    pub fn builder(&mut self) -> IndexRangesBuilder<'_, T> { IndexRangesBuilder::new(&mut self.data) }
}
impl<T: RangeInt, const MAX_RANGES: usize> Default for IndexRangesBuilderBuffer<T, MAX_RANGES> {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn joins_consecutive() {
        let mut buf = IndexRangesBuilderBuffer::<i32, 4>::new();
        let mut b = buf.builder();
        assert!(b.is_empty());
        assert!(b.add(2));
        assert!(!b.add(3));
        assert!(b.add_range(10, 13));
        assert!(!b.add_range(13, 14));
        assert_eq!(b.size(), 2);
        assert_eq!(b.get(0), IndexRange::from_begin_end(2, 4));
        assert_eq!(b.get(1), IndexRange::from_begin_end(10, 14));
        assert_eq!(IndexRangesBuilder::<i32>::buffer_size_for_ranges_num(4), 9);
    }
}
