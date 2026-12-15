//! Rust port of upstream Blender file `source/blender/blenlib/BLI_bit_span_to_index_ranges.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_bit_span_to_index_ranges.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 155;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Extract index ranges of set bits: `00111011` -> `[2,5), [6,8)`.
//! Whole integers are processed at once; runs of ones are found by
//! trailing-zero scans. (Upstream also has an SSE fast path for skipping
//! all-zero/all-one 128-bit groups; the scalar path here is equivalent.)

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange { pub start: i64, pub size: i64 }
impl IndexRange {
    pub fn from_begin_end(start: i64, end: i64) -> Self { Self { start, size: end - start } }
    pub fn from_begin_size(start: i64, size: i64) -> Self { Self { start, size } }
    pub fn one_after_last(&self) -> i64 { self.start + self.size }
    pub fn last(&self) -> i64 { self.start + self.size - 1 }
    pub fn shift(&self, n: i64) -> Self { Self::from_begin_size(self.start + n, self.size) }
}

/// Minimal ranges builder (see `BLI_index_ranges_builder.hh`): consecutive
/// ranges are joined.
#[derive(Default, Debug)]
pub struct IndexRangesBuilder {
    ranges: Vec<IndexRange>,
}
impl IndexRangesBuilder {
    pub fn new() -> Self { Self::default() }
    pub fn add_range(&mut self, start: i64, end: i64) -> bool {
        assert!(start >= 0 && start < end);
        if let Some(last) = self.ranges.last_mut() {
            assert!(start >= last.one_after_last());
            if start == last.one_after_last() {
                last.size = end - last.start;
                return false;
            }
        }
        self.ranges.push(IndexRange::from_begin_end(start, end));
        true
    }
    pub fn size(&self) -> i64 { self.ranges.len() as i64 }
    pub fn ranges(&self) -> &[IndexRange] { &self.ranges }
}

/// Append the ranges of set bits in `bits` to `builder`. Indices are
/// relative to the start of the span.
pub fn bits_to_index_ranges(bits: BitSpan, builder: &mut IndexRangesBuilder) {
    if bits.is_empty() { return; }
    let bit_range = bits.bit_range();
    // Split into prefix (to next integer boundary), aligned ints, suffix.
    let start = bit_range.start;
    let end = bit_range.one_after_last();
    let aligned_start = (start + BITS_PER_INT - 1) & !(BITS_PER_INT - 1);
    let aligned_end = end & !(BITS_PER_INT - 1);

    let mut process = |value: BitInt, start_bit: i64, bits_num: i64, out_start: i64,
                       builder: &mut IndexRangesBuilder| {
        let mask = mask_range_bits(start_bit, bits_num);
        let masked = mask & value;
        if masked == 0 { return; }
        if masked == mask {
            builder.add_range(out_start, out_start + bits_num);
            return;
        }
        let offset = out_start - start_bit;
        let mut current = masked;
        while current != 0 {
            let first = current.trailing_zeros() as i64;
            let find_unset = !(current | mask_first_n_bits(first) | !mask);
            if find_unset == 0 {
                let range = IndexRange::from_begin_end(first, start_bit + bits_num);
                let range = range.shift(offset);
                builder.add_range(range.start, range.one_after_last());
                break;
            }
            let next_unset = find_unset.trailing_zeros() as i64;
            let range = IndexRange::from_begin_end(first, next_unset).shift(offset);
            builder.add_range(range.start, range.one_after_last());
            current &= !mask_first_n_bits(next_unset);
        }
    };

    let data = bits.data();
    if start < aligned_start.min(end) {
        // First partial integer (also covers spans inside one integer).
        let prefix_end = aligned_start.min(end);
        let int = data[(start >> BIT_TO_INT_INDEX_SHIFT) as usize];
        process(int, start & BIT_INDEX_MASK as i64, prefix_end - start, 0, builder);
        if prefix_end == end { return; }
    }
    if aligned_start < aligned_end {
        let prefix_size = aligned_start - start;
        let ints = (aligned_end - aligned_start) / BITS_PER_INT;
        let first_int = (aligned_start >> BIT_TO_INT_INDEX_SHIFT) as usize;
        let mut int_i = 0i64;
        while int_i < ints {
            // Skip/merge runs of all-zero and all-one integers quickly.
            let value = data[first_int + int_i as usize];
            if value == 0 {
                int_i += 1;
                continue;
            }
            if value == BitInt::MAX {
                let range_start = int_i;
                while int_i < ints && data[first_int + int_i as usize] == BitInt::MAX {
                    int_i += 1;
                }
                builder.add_range(
                    prefix_size + range_start * BITS_PER_INT,
                    prefix_size + int_i * BITS_PER_INT);
                continue;
            }
            process(value, 0, BITS_PER_INT, prefix_size + int_i * BITS_PER_INT, builder);
            int_i += 1;
        }
    }
    if aligned_end < end {
        let suffix_start = aligned_end.max(start);
        let int = data[(suffix_start >> BIT_TO_INT_INDEX_SHIFT) as usize];
        process(int, 0, end - suffix_start, suffix_start - start, builder);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extracts_ranges() {
        // Bits 2,3,4 and 6,7 set.
        let data = [0b11011100u64];
        let mut builder = IndexRangesBuilder::new();
        bits_to_index_ranges(BitSpan::new(&data, 8), &mut builder);
        assert_eq!(builder.ranges(), &[
            IndexRange::from_begin_end(2, 5),
            IndexRange::from_begin_end(6, 8),
        ]);
    }
    #[test]
    fn unaligned_and_long_runs() {
        let data = [u64::MAX, u64::MAX, 0b1];
        let mut builder = IndexRangesBuilder::new();
        // Start at bit 60, length 70: ones from 0..68 relative, then bit 68.
        bits_to_index_ranges(
            BitSpan::with_range(&data, BitRange::from_begin_size(60, 70)), &mut builder);
        assert_eq!(builder.ranges(), &[IndexRange::from_begin_end(0, 69)]);
        let mut empty = IndexRangesBuilder::new();
        bits_to_index_ranges(BitSpan::new(&data, 0), &mut empty);
        assert_eq!(empty.size(), 0);
    }
}
