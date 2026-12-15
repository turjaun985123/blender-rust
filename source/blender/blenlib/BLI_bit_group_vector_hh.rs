//! Rust port of upstream Blender file `source/blender/blenlib/BLI_bit_group_vector.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_bit_group_vector.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 166;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Fixed number of bits per element, laid out so each group is a bounded
//! span (groups never straddle integers awkwardly): group size is aligned
//! to a power of two below 64, to a multiple of 64 above.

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

fn power_of_2_max(x: i64) -> i64 {
    if x <= 1 { 1 } else { 1i64 << (64 - (x - 1).leading_zeros()) }
}
fn align_group_size(group_size: i64) -> i64 {
    if group_size < 64 {
        power_of_2_max(group_size)
    } else {
        (group_size + BITS_PER_INT - 1) & !(BITS_PER_INT - 1)
    }
}

#[derive(Clone, Debug, Default)]
pub struct BitGroupVector {
    group_size: i64,
    aligned_group_size: i64,
    data: Vec<BitInt>,
    size_in_groups: i64,
}

impl BitGroupVector {
    pub fn new() -> Self { Self::default() }
    pub fn with_size(size_in_groups: i64, group_size: i64, value: bool) -> Self {
        assert!(group_size >= 0 && size_in_groups >= 0);
        let aligned_group_size = align_group_size(group_size);
        let total_bits = size_in_groups * aligned_group_size;
        let fill = if value { BitInt::MAX } else { 0 };
        Self {
            group_size,
            aligned_group_size,
            data: vec![fill; required_ints_for_bits(total_bits) as usize],
            size_in_groups,
        }
    }
    /// Bits of group `i`.
    pub fn get(&self, i: i64) -> BoundedBitSpan<'_> {
        assert!(i >= 0 && i < self.size());
        let offset = self.aligned_group_size * i;
        let int_start = (offset >> BIT_TO_INT_INDEX_SHIFT) as usize;
        BoundedBitSpan::with_range(
            &self.data[int_start..],
            BitRange::from_begin_size(offset & BIT_INDEX_MASK as i64, self.group_size))
    }
    pub fn get_mut(&mut self, i: i64) -> MutableBoundedBitSpan<'_> {
        assert!(i >= 0 && i < self.size());
        let offset = self.aligned_group_size * i;
        let int_start = (offset >> BIT_TO_INT_INDEX_SHIFT) as usize;
        MutableBoundedBitSpan::with_range(
            &mut self.data[int_start..],
            BitRange::from_begin_size(offset & BIT_INDEX_MASK as i64, self.group_size))
    }
    /// Number of groups.
    pub fn size(&self) -> i64 {
        if self.aligned_group_size == 0 { 0 } else { self.size_in_groups }
    }
    pub fn is_empty(&self) -> bool { self.size() == 0 }
    pub fn group_size(&self) -> i64 { self.group_size }
    pub fn aligned_group_size(&self) -> i64 { self.aligned_group_size }
    pub fn index_range(&self) -> std::ops::Range<i64> { 0..self.size() }
    /// All stored bits, including padding between groups.
    pub fn all_bits(&self) -> BoundedBitSpan<'_> {
        BoundedBitSpan::new(&self.data, self.size_in_groups * self.aligned_group_size)
    }
    pub fn all_bits_mut(&mut self) -> MutableBoundedBitSpan<'_> {
        let total = self.size_in_groups * self.aligned_group_size;
        MutableBoundedBitSpan::new(&mut self.data, total)
    }
    /// Bitwise-AND every group with `bits` (size must equal group size).
    pub fn foreach_and(&mut self, bits: BoundedBitSpan) {
        assert_eq!(bits.size(), self.group_size);
        for i in 0..self.size() {
            for j in 0..self.group_size {
                if !bits.test(j) {
                    self.get_mut(i).set(j, false);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_are_bounded() {
        let mut v = BitGroupVector::with_size(3, 5, false);
        assert_eq!(v.aligned_group_size(), 8);
        v.get_mut(1).set(4, true);
        assert!(v.get(1).test(4));
        assert!(!v.get(0).test(4));
        assert_eq!(v.all_bits().size(), 24);
        let mask_data = [0b10101u64];
        v.foreach_and(BoundedBitSpan::new(&mask_data, 5));
        assert!(v.get(1).test(4));
        let big = BitGroupVector::with_size(2, 100, true);
        assert_eq!(big.aligned_group_size(), 128);
        assert!(big.get(1).test(99));
    }
}
