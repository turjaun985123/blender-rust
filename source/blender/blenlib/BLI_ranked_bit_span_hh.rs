//! Rust port of upstream Blender file `source/blender/blenlib/BLI_ranked_bit_span.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_ranked_bit_span.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 189;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Ranked bit span: bits plus per-integer prefix counts of set bits, so
//! the position ("rank") of any index in the subset is O(1). View type;
//! storage is owned by the caller (often an allocator).

/// Bits are indexed LSB-first within each 64-bit integer; integers are in
/// address order (see `BLI_bit_ref.hh`).
pub type BitInt = u64;
pub const BITS_PER_INT: i64 = 64;
pub const BIT_TO_INT_INDEX_SHIFT: i64 = 6;
pub const BIT_INDEX_MASK: BitInt = (1 << BIT_TO_INT_INDEX_SHIFT) - 1;

pub const fn required_ints_for_bits(number_of_bits: i64) -> i64 {
    (number_of_bits + BITS_PER_INT - 1) >> BIT_TO_INT_INDEX_SHIFT
}
pub fn mask_first_n_bits(n: i64) -> BitInt {
    assert!(n >= 0 && n <= BITS_PER_INT);
    if n == BITS_PER_INT { BitInt::MAX } else { (1u64 << n) - 1 }
}
pub fn mask_last_n_bits(n: i64) -> BitInt { !mask_first_n_bits(BITS_PER_INT - n) }
pub fn mask_range_bits(start: i64, size: i64) -> BitInt {
    assert!(start >= 0 && size >= 0 && start + size <= BITS_PER_INT);
    let end = start + size;
    if end == BITS_PER_INT { return mask_last_n_bits(size); }
    ((1u64 << end) - 1) & !((1u64 << start) - 1)
}
pub fn mask_single_bit(bit_index: i64) -> BitInt {
    assert!(bit_index >= 0 && bit_index < BITS_PER_INT);
    1u64 << bit_index
}

/// Half-open bit range `[start, start+size)` inside a buffer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BitRange { pub start: i64, pub size: i64 }
impl BitRange {
    pub fn new(size: i64) -> Self { Self { start: 0, size } }
    pub fn from_begin_size(start: i64, size: i64) -> Self { Self { start, size } }
    pub fn one_after_last(&self) -> i64 { self.start + self.size }
    pub fn is_empty(&self) -> bool { self.size == 0 }
}

/// Read-only bit span over a slice of integers.
#[derive(Clone, Copy, Debug)]
pub struct BitSpan<'a> { data: &'a [BitInt], bit_range: BitRange }
impl<'a> BitSpan<'a> {
    pub fn new(data: &'a [BitInt], size_in_bits: i64) -> Self {
        Self { data, bit_range: BitRange::new(size_in_bits) }
    }
    pub fn with_range(data: &'a [BitInt], bit_range: BitRange) -> Self {
        Self { data, bit_range }
    }
    pub fn size(&self) -> i64 { self.bit_range.size }
    pub fn is_empty(&self) -> bool { self.bit_range.is_empty() }
    pub fn data(&self) -> &'a [BitInt] { self.data }
    pub fn bit_range(&self) -> BitRange { self.bit_range }
    pub fn test(&self, index: i64) -> bool {
        assert!(index >= 0 && index < self.size());
        let bit = self.bit_range.start + index;
        self.data[(bit >> BIT_TO_INT_INDEX_SHIFT) as usize]
            & mask_single_bit(bit & BIT_INDEX_MASK as i64) != 0
    }
    pub fn slice(&self, range: BitRange) -> Self {
        Self::with_range(self.data, BitRange::from_begin_size(
            self.bit_range.start + range.start, range.size))
    }
    pub fn take_front(&self, n: i64) -> Self {
        Self::with_range(self.data, BitRange::from_begin_size(
            self.bit_range.start, self.size().min(n).max(0)))
    }
    pub fn drop_front(&self, n: i64) -> Self {
        Self::with_range(self.data, BitRange::from_begin_size(
            self.bit_range.start + n, (self.size() - n).max(0)))
    }
    pub fn iter(&self) -> impl Iterator<Item = bool> + 'a {
        let span = *self;
        (0..span.size()).map(move |i| span.test(i))
    }
}
/// Bounded span: starts within the first integer and, when larger than one
/// integer, starts at its beginning. Enables whole-integer operations.
#[derive(Clone, Copy, Debug)]
pub struct BoundedBitSpan<'a>(BitSpan<'a>);
impl<'a> BoundedBitSpan<'a> {
    pub fn new(data: &'a [BitInt], size_in_bits: i64) -> Self {
        let span = BitSpan::new(data, size_in_bits);
        debug_assert!(is_bounded_span(span));
        Self(span)
    }
    pub fn with_range(data: &'a [BitInt], bit_range: BitRange) -> Self {
        let span = BitSpan::with_range(data, bit_range);
        debug_assert!(is_bounded_span(span));
        Self(span)
    }
    pub fn as_span(&self) -> BitSpan<'a> { self.0 }
    pub fn size(&self) -> i64 { self.0.size() }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn data(&self) -> &'a [BitInt] { self.0.data() }
    pub fn offset(&self) -> i64 { self.0.bit_range.start }
    pub fn full_ints_num(&self) -> i64 { self.size() >> BIT_TO_INT_INDEX_SHIFT }
    pub fn final_bits_num(&self) -> i64 { self.size() & BIT_INDEX_MASK as i64 }
    pub fn test(&self, index: i64) -> bool { self.0.test(index) }
}
pub fn is_bounded_span(span: BitSpan) -> bool {
    let offset = span.bit_range.start;
    if offset >= BITS_PER_INT { return false; }
    if span.size() < BITS_PER_INT { return true; }
    offset == 0
}
/// Mutable bit span.
pub struct MutableBitSpan<'a> { data: &'a mut [BitInt], bit_range: BitRange }
impl<'a> MutableBitSpan<'a> {
    pub fn new(data: &'a mut [BitInt], size_in_bits: i64) -> Self {
        Self { data, bit_range: BitRange::new(size_in_bits) }
    }
    pub fn with_range(data: &'a mut [BitInt], bit_range: BitRange) -> Self {
        Self { data, bit_range }
    }
    pub fn size(&self) -> i64 { self.bit_range.size }
    pub fn is_empty(&self) -> bool { self.bit_range.is_empty() }
    pub fn data(&self) -> &[BitInt] { self.data }
    pub fn data_mut(&mut self) -> &mut [BitInt] { self.data }
    pub fn bit_range(&self) -> BitRange { self.bit_range }
    pub fn test(&self, index: i64) -> bool {
        BitSpan::with_range(self.data, self.bit_range).test(index)
    }
    pub fn set(&mut self, index: i64, value: bool) {
        assert!(index >= 0 && index < self.size());
        let bit = self.bit_range.start + index;
        let int = &mut self.data[(bit >> BIT_TO_INT_INDEX_SHIFT) as usize];
        let mask = mask_single_bit(bit & BIT_INDEX_MASK as i64);
        if value { *int |= mask; } else { *int &= !mask; }
    }
    pub fn as_span(&self) -> BitSpan<'_> { BitSpan::with_range(self.data, self.bit_range) }
}
/// Mutable bounded span.
pub struct MutableBoundedBitSpan<'a>(MutableBitSpan<'a>);
impl<'a> MutableBoundedBitSpan<'a> {
    pub fn new(data: &'a mut [BitInt], size_in_bits: i64) -> Self {
        Self(MutableBitSpan::new(data, size_in_bits))
    }
    pub fn with_range(data: &'a mut [BitInt], bit_range: BitRange) -> Self {
        debug_assert!(is_bounded_span(BitSpan::with_range(data, bit_range)));
        Self(MutableBitSpan::with_range(data, bit_range))
    }
    pub fn size(&self) -> i64 { self.0.size() }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn data(&self) -> &[BitInt] { self.0.data() }
    pub fn data_mut(&mut self) -> &mut [BitInt] { self.0.data_mut() }
    pub fn offset(&self) -> i64 { self.0.bit_range.start }
    pub fn full_ints_num(&self) -> i64 { self.size() >> BIT_TO_INT_INDEX_SHIFT }
    pub fn final_bits_num(&self) -> i64 { self.size() & BIT_INDEX_MASK as i64 }
    pub fn test(&self, index: i64) -> bool { self.0.test(index) }
    pub fn set(&mut self, index: i64, value: bool) { self.0.set(index, value) }
    pub fn as_span(&self) -> BoundedBitSpan<'_> {
        BoundedBitSpan::with_range(self.0.data, self.0.bit_range)
    }
    pub fn as_mutable_span(&mut self) -> MutableBitSpan<'_> {
        MutableBitSpan::with_range(self.0.data, self.0.bit_range)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RankedBitSpan<'a> {
    bits: Option<BoundedBitSpan<'a>>,
    int_offsets: &'a [i32],
}

impl<'a> RankedBitSpan<'a> {
    pub fn new(bits: BoundedBitSpan<'a>, int_offsets: &'a [i32]) -> Self {
        assert_eq!(bits.offset(), 0);
        assert_eq!(int_offsets.len() as i64, Self::int_offsets_num(bits.size()));
        Self { bits: Some(bits), int_offsets }
    }
    pub fn empty() -> Self { Self { bits: None, int_offsets: &[] } }
    /// Offsets needed for a universe of `universe_size` indices.
    pub const fn int_offsets_num(universe_size: i64) -> i64 {
        required_ints_for_bits(universe_size) + 1
    }
    /// Compute offsets for existing bits into `r_int_offsets`.
    pub fn from_bits(bits: BoundedBitSpan<'a>, r_int_offsets: &'a mut [i32]) -> Self {
        assert_eq!(bits.offset(), 0);
        Self::build(bits.data(), bits.size(), r_int_offsets)
    }
    /// Build from a sorted index mask over `universe_size`, writing bits
    /// and offsets into caller storage.
    pub fn from_mask(
        mask: &[i32], universe_size: i64,
        r_ints: &'a mut [BitInt], r_int_offsets: &'a mut [i32],
    ) -> Self {
        for int in r_ints.iter_mut() { *int = 0; }
        for &index in mask {
            assert!(index >= 0 && (index as i64) < universe_size);
            r_ints[(index >> BIT_TO_INT_INDEX_SHIFT) as usize]
                |= mask_single_bit(index as i64 & BIT_INDEX_MASK as i64);
        }
        Self::build(r_ints, universe_size, r_int_offsets)
    }
    /// Bits set at the last index of every group; groups must be non-empty
    /// and the first offset zero. `groups` are the group offsets.
    pub fn from_group_ends(
        groups: &[i32], r_ints: &'a mut [BitInt], r_int_offsets: &'a mut [i32],
    ) -> Self {
        let universe_size = if groups.len() > 1 { *groups.last().unwrap() as i64 } else { 0 };
        assert!(groups.is_empty() || groups[0] == 0);
        for int in r_ints.iter_mut() { *int = 0; }
        for group in 0..groups.len().saturating_sub(1) {
            let last = groups[group + 1] as i64 - 1;
            assert!(last >= groups[group] as i64, "groups must not be empty");
            r_ints[(last >> BIT_TO_INT_INDEX_SHIFT) as usize]
                |= mask_single_bit(last & BIT_INDEX_MASK as i64);
        }
        Self::build(r_ints, universe_size, r_int_offsets)
    }
    /// Build directly from a predicate over universe indices.
    pub fn from_predicate<F: Fn(i64) -> bool>(
        universe_size: i64, r_ints: &'a mut [BitInt], r_int_offsets: &'a mut [i32],
        predicate: F,
    ) -> Self {
        for (int_i, int) in r_ints.iter_mut().enumerate() {
            let start = int_i as i64 * BITS_PER_INT;
            let end = (start + BITS_PER_INT).min(universe_size);
            let mut value = 0 as BitInt;
            for i in start..end {
                value |= (predicate(i) as BitInt) << (i - start);
            }
            *int = value;
        }
        Self::build(r_ints, universe_size, r_int_offsets)
    }
    fn build(ints: &'a [BitInt], universe_size: i64, int_offsets: &'a mut [i32]) -> Self {
        assert!(universe_size <= i32::MAX as i64);
        assert_eq!(int_offsets.len() as i64, Self::int_offsets_num(universe_size));
        let ints_num = int_offsets.len() - 1;
        for i in 0..ints_num {
            int_offsets[i] = ints[i].count_ones() as i32;
        }
        // Bits past the universe in the last integer may be garbage.
        let final_bits = universe_size & BIT_INDEX_MASK as i64;
        if final_bits != 0 && ints_num > 0 {
            int_offsets[ints_num - 1] =
                (ints[ints_num - 1] & mask_first_n_bits(final_bits)).count_ones() as i32;
        }
        // Accumulate counts into offsets; total goes in the last slot.
        let mut offset = 0i32;
        for slot in &mut int_offsets[..ints_num] {
            let count = *slot;
            *slot = offset;
            offset += count;
        }
        int_offsets[ints_num] = offset;
        Self::new(BoundedBitSpan::new(ints, universe_size), int_offsets)
    }
    pub fn bits(&self) -> BoundedBitSpan<'a> {
        self.bits.unwrap_or_else(|| BoundedBitSpan::new(&[], 0))
    }
    /// Number of indices in the subset.
    pub fn size(&self) -> i32 {
        self.int_offsets.last().copied().unwrap_or(0)
    }
    fn rank_in_int(&self, int_i: usize, value: BitInt, bit_mask: BitInt) -> i32 {
        self.int_offsets[int_i] + (value & (bit_mask - 1)).count_ones() as i32
    }
    /// Set bits before `index`: its position in the subset, or where it
    /// would be inserted.
    pub fn rank(&self, index: i32) -> i32 {
        let bits = self.bits();
        assert!(index >= 0 && (index as i64) < bits.size());
        let int_i = (index >> BIT_TO_INT_INDEX_SHIFT) as usize;
        self.rank_in_int(int_i, bits.data()[int_i],
                         mask_single_bit(index as i64 & BIT_INDEX_MASK as i64))
    }
    /// Position of an index known to be in the subset.
    pub fn index_of(&self, index: i32) -> i32 {
        debug_assert!(self.bits().test(index as i64));
        self.rank(index)
    }
    /// Position in the subset, or -1 when absent.
    pub fn index_of_try(&self, index: i32) -> i32 {
        let bits = self.bits();
        assert!(index >= 0 && (index as i64) < bits.size());
        let int_i = (index >> BIT_TO_INT_INDEX_SHIFT) as usize;
        let value = bits.data()[int_i];
        let bit_mask = mask_single_bit(index as i64 & BIT_INDEX_MASK as i64);
        if value & bit_mask == 0 { return -1; }
        self.rank_in_int(int_i, value, bit_mask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rank_queries() {
        let mut ints = [0u64; 2];
        let mut offsets = [0i32; 3];
        let ranked = RankedBitSpan::from_mask(&[1, 64, 65, 99], 100, &mut ints, &mut offsets);
        assert_eq!(ranked.size(), 4);
        assert_eq!(ranked.index_of(1), 0);
        assert_eq!(ranked.index_of(64), 1);
        assert_eq!(ranked.index_of(99), 3);
        assert_eq!(ranked.index_of_try(2), -1);
        assert_eq!(ranked.rank(2), 1);
        assert_eq!(ranked.rank(99), 3);
    }
    #[test]
    fn group_ends_and_predicate() {
        let mut ints = [0u64; 1];
        let mut offsets = [0i32; 2];
        let ranked = RankedBitSpan::from_group_ends(&[0, 3, 3 + 2], &mut ints, &mut offsets);
        // Group ends at indices 2 and 4.
        assert_eq!(ranked.size(), 2);
        assert_eq!(ranked.index_of(4), 1);
        let mut ints2 = [0u64; 1];
        let mut offsets2 = [0i32; 2];
        let even = RankedBitSpan::from_predicate(10, &mut ints2, &mut offsets2, |i| i % 2 == 0);
        assert_eq!(even.size(), 5);
        assert_eq!(even.index_of(8), 4);
    }
}
