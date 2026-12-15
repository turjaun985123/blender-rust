//! Rust port of upstream Blender file `source/blender/blenlib/intern/bit_span.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/bit_span.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 223;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Out-of-line bit-span operations: set/reset all, copy-from, printing,
//! and the `RankedBitSpan` constructors (parallel upstream; sequential
//! here with identical results).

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

/// Split `[start, end)` into prefix/aligned/suffix by 64-bit alignment.
fn split_by_alignment(start: i64, end: i64) -> (BitRange, BitRange, BitRange) {
    let mask = BITS_PER_INT - 1;
    let start_chunk = start & !mask;
    let end_chunk = end & !mask;
    if start_chunk == end_chunk {
        return (BitRange::from_begin_size(start, end - start),
                BitRange::default(), BitRange::default());
    }
    let prefix_size = if start != start_chunk { BITS_PER_INT - (start & mask) } else { 0 };
    let suffix_size = if end != end_chunk { end - end_chunk } else { 0 };
    (
        BitRange::from_begin_size(start, prefix_size),
        BitRange::from_begin_size(start + prefix_size, end - start - prefix_size - suffix_size),
        BitRange::from_begin_size(end_chunk, suffix_size),
    )
}

impl MutableBitSpan<'_> {
    pub fn set_all(&mut self) { self.set_all_value(true) }
    pub fn reset_all(&mut self) { self.set_all_value(false) }
    pub fn set_all_value(&mut self, value: bool) {
        if self.is_empty() { return; }
        let range = self.bit_range();
        let (prefix, aligned, suffix) = split_by_alignment(range.start, range.one_after_last());
        // First partial integer.
        {
            let mask = mask_range_bits(prefix.start & BIT_INDEX_MASK as i64, prefix.size);
            let int = &mut self.data_mut()[(prefix.start >> BIT_TO_INT_INDEX_SHIFT) as usize];
            if value { *int |= mask; } else { *int &= !mask; }
        }
        // Whole integers.
        let first_aligned = (aligned.start >> BIT_TO_INT_INDEX_SHIFT) as usize;
        let ints_to_fill = (aligned.size / BITS_PER_INT) as usize;
        for int in &mut self.data_mut()[first_aligned..first_aligned + ints_to_fill] {
            *int = if value { BitInt::MAX } else { 0 };
        }
        // Last partial integer (may be the same as the first when the span
        // fits in one integer; masks are disjoint then, as upstream).
        if suffix.size > 0 || aligned.size == 0 {
            let last_bit = range.one_after_last() - 1;
            let mask = if suffix.size > 0 {
                mask_first_n_bits(suffix.size)
            } else {
                // Whole span inside the prefix integer; already handled.
                return;
            };
            let int = &mut self.data_mut()[(last_bit >> BIT_TO_INT_INDEX_SHIFT) as usize];
            if value { *int |= mask; } else { *int &= !mask; }
        }
    }
    pub fn fill(&mut self, value: bool) { self.set_all_value(value) }
    /// Copy bits from `other` (same size), preserving bits outside the span.
    pub fn copy_from(&mut self, other: BitSpan) {
        assert_eq!(self.size(), other.size());
        for i in 0..self.size() {
            let value = other.test(i);
            self.set(i, value);
        }
    }
    pub fn copy_from_bounded(&mut self, other: BoundedBitSpan) {
        self.copy_from(other.as_span());
    }
}
impl MutableBoundedBitSpan<'_> {
    pub fn copy_from(&mut self, other: BitSpan) {
        self.as_mutable_span().copy_from(other);
    }
    pub fn copy_from_bounded(&mut self, other: BoundedBitSpan) {
        self.as_mutable_span().copy_from(other.as_span());
    }
    pub fn set_all(&mut self) { self.as_mutable_span().set_all() }
    pub fn reset_all(&mut self) { self.as_mutable_span().reset_all() }
}

/// `(Size: N, 0101...)` formatting, as upstream stream output.
pub fn format_bit_span(span: BitSpan) -> String {
    let mut out = format!("(Size: {}, ", span.size());
    for bit in span.iter() {
        out.push(if bit { '1' } else { '0' });
    }
    out.push(')');
    out
}

/// Ranked lookup built by this file's constructors; see
/// `BLI_ranked_bit_span.hh` for the query side.
#[derive(Debug)]
pub struct RankedBits {
    pub ints: Vec<BitInt>,
    pub int_offsets: Vec<i32>,
    pub universe_size: i64,
}
impl RankedBits {
    pub fn size(&self) -> i32 { *self.int_offsets.last().unwrap_or(&0) }
    pub fn rank(&self, index: i32) -> i32 {
        assert!(index >= 0 && (index as i64) < self.universe_size);
        let int_i = (index >> BIT_TO_INT_INDEX_SHIFT) as usize;
        let bit_mask = mask_single_bit(index as i64 & BIT_INDEX_MASK as i64);
        self.int_offsets[int_i] + (self.ints[int_i] & (bit_mask - 1)).count_ones() as i32
    }
    pub fn index_of_try(&self, index: i32) -> i32 {
        let int_i = (index >> BIT_TO_INT_INDEX_SHIFT) as usize;
        let bit_mask = mask_single_bit(index as i64 & BIT_INDEX_MASK as i64);
        if self.ints[int_i] & bit_mask == 0 { return -1; }
        self.rank(index)
    }
}

fn build_ranked(ints: Vec<BitInt>, universe_size: i64) -> RankedBits {
    assert!(universe_size <= i32::MAX as i64);
    let ints_num = required_ints_for_bits(universe_size) as usize;
    let mut int_offsets = vec![0i32; ints_num + 1];
    for i in 0..ints_num {
        int_offsets[i] = ints[i].count_ones() as i32;
    }
    let final_bits = universe_size & BIT_INDEX_MASK as i64;
    if final_bits != 0 && ints_num > 0 {
        int_offsets[ints_num - 1] =
            (ints[ints_num - 1] & mask_first_n_bits(final_bits)).count_ones() as i32;
    }
    let mut offset = 0i32;
    for slot in &mut int_offsets[..ints_num] {
        let count = *slot;
        *slot = offset;
        offset += count;
    }
    int_offsets[ints_num] = offset;
    RankedBits { ints, int_offsets, universe_size }
}

/// `RankedBitSpan::from_bits`: offsets for existing bits (copied here).
pub fn ranked_from_bits(bits: BoundedBitSpan) -> RankedBits {
    assert_eq!(bits.offset(), 0);
    let ints_num = required_ints_for_bits(bits.size()) as usize;
    build_ranked(bits.data()[..ints_num].to_vec(), bits.size())
}
/// `RankedBitSpan::from_mask`.
pub fn ranked_from_mask(mask: &[i32], universe_size: i64) -> RankedBits {
    let mut ints = vec![0 as BitInt; required_ints_for_bits(universe_size) as usize];
    for &index in mask {
        ints[(index >> BIT_TO_INT_INDEX_SHIFT) as usize]
            |= mask_single_bit(index as i64 & BIT_INDEX_MASK as i64);
    }
    build_ranked(ints, universe_size)
}
/// `RankedBitSpan::from_group_ends`: bit at each group's last index.
pub fn ranked_from_group_ends(groups: &[i32]) -> RankedBits {
    let universe_size = if groups.len() > 1 { *groups.last().unwrap() as i64 } else { 0 };
    assert!(groups.is_empty() || groups[0] == 0);
    let mut ints = vec![0 as BitInt; required_ints_for_bits(universe_size) as usize];
    for group in 0..groups.len().saturating_sub(1) {
        let last = groups[group + 1] as i64 - 1;
        ints[(last >> BIT_TO_INT_INDEX_SHIFT) as usize]
            |= mask_single_bit(last & BIT_INDEX_MASK as i64);
    }
    build_ranked(ints, universe_size)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn set_reset_unaligned() {
        let mut data = [0u64; 3];
        {
            let mut span = MutableBitSpan::with_range(
                &mut data, BitRange::from_begin_size(60, 70));
            span.set_all();
        }
        // Bits 60..130 set.
        assert_eq!(data[0], 0xF000_0000_0000_0000);
        assert_eq!(data[1], u64::MAX);
        assert_eq!(data[2], 0b11);
        {
            let mut span = MutableBitSpan::with_range(
                &mut data, BitRange::from_begin_size(62, 4));
            span.reset_all();
        }
        assert_eq!(data[0], 0x3000_0000_0000_0000);
        assert_eq!(data[1] & 0b11, 0);
    }
    #[test]
    fn copy_and_format_and_ranked() {
        let src = [0b1010u64];
        let mut dst = [0u64; 1];
        MutableBitSpan::new(&mut dst, 4).copy_from(BitSpan::new(&src, 4));
        assert_eq!(dst[0], 0b1010);
        assert_eq!(format_bit_span(BitSpan::new(&src, 4)), "(Size: 4, 0101)");
        let ranked = ranked_from_mask(&[0, 65], 100);
        assert_eq!(ranked.size(), 2);
        assert_eq!(ranked.rank(65), 1);
        assert_eq!(ranked.index_of_try(64), -1);
        let grouped = ranked_from_group_ends(&[0, 2, 5]);
        assert_eq!(grouped.size(), 2);
        assert_eq!(grouped.rank(4), 1);
    }
}
