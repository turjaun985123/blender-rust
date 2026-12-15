// Rust port of upstream Blender file `source/blender/blenlib/BLI_bit_vector.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_bit_vector.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 401;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Dynamically growing contiguous array of bits with inline storage for
// small sizes (`BitVector<InlineBufferCapacity>`).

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

pub struct BitVector<const INLINE_BUFFER_CAPACITY: i64 = 64> {
    /// Inline ints when small; heap ints (in `heap`) once grown.
    inline: Vec<BitInt>,
    heap: Option<Vec<BitInt>>,
    size_in_bits: i64,
    capacity_in_bits: i64,
}
impl<const N: i64> Default for BitVector<N> { fn default() -> Self { Self::new() } }

impl<const INLINE_BUFFER_CAPACITY: i64> BitVector<INLINE_BUFFER_CAPACITY> {
    const INTS_IN_INLINE_BUFFER: i64 = required_ints_for_bits(INLINE_BUFFER_CAPACITY);
    const BITS_IN_INLINE_BUFFER: i64 = Self::INTS_IN_INLINE_BUFFER * BITS_PER_INT;

    pub fn new() -> Self {
        Self {
            inline: vec![0; Self::INTS_IN_INLINE_BUFFER as usize],
            heap: None,
            size_in_bits: 0,
            capacity_in_bits: Self::BITS_IN_INLINE_BUFFER,
        }
    }
    pub fn from_span(span: BoundedBitSpan) -> Self {
        let ints_to_copy = required_ints_for_bits(span.size()) as usize;
        let mut vector = Self::new();
        if span.size() > Self::BITS_IN_INLINE_BUFFER {
            vector.heap = Some(vec![0; ints_to_copy]);
            vector.capacity_in_bits = ints_to_copy as i64 * BITS_PER_INT;
        }
        vector.size_in_bits = span.size();
        vector.data_mut()[..ints_to_copy].copy_from_slice(&span.data()[..ints_to_copy]);
        vector
    }
    pub fn with_size(size_in_bits: i64, value: bool) -> Self {
        let mut vector = Self::new();
        vector.resize(size_in_bits, value);
        vector
    }
    /// One bit per input bool.
    pub fn from_bools(values: &[bool]) -> Self {
        let mut vector = Self::with_size(values.len() as i64, false);
        for (i, &value) in values.iter().enumerate() {
            if value { vector.set(i as i64, true); }
        }
        vector
    }
    pub fn size(&self) -> i64 { self.size_in_bits }
    pub fn capacity(&self) -> i64 { self.capacity_in_bits }
    pub fn is_empty(&self) -> bool { self.size_in_bits == 0 }
    pub fn data(&self) -> &[BitInt] {
        match &self.heap { Some(heap) => heap, None => &self.inline }
    }
    pub fn data_mut(&mut self) -> &mut [BitInt] {
        match &mut self.heap { Some(heap) => heap, None => &mut self.inline }
    }
    pub fn test(&self, index: i64) -> bool {
        assert!(index >= 0 && index < self.size_in_bits);
        self.as_span().test(index)
    }
    pub fn set(&mut self, index: i64, value: bool) {
        assert!(index >= 0 && index < self.size_in_bits);
        self.as_mutable_span().set(index, value);
    }
    pub fn index_range(&self) -> std::ops::Range<i64> { 0..self.size_in_bits }
    pub fn append(&mut self, value: bool) {
        self.ensure_space_for_one();
        let index = self.size_in_bits;
        // Write the bit before growing size, as upstream.
        let int = &mut self.data_mut()[(index >> BIT_TO_INT_INDEX_SHIFT) as usize];
        let mask = mask_single_bit(index & BIT_INDEX_MASK as i64);
        if value { *int |= mask; } else { *int &= !mask; }
        self.size_in_bits += 1;
    }
    pub fn iter(&self) -> impl Iterator<Item = bool> + '_ {
        let span = self.as_span();
        (0..span.size()).map(move |i| span.test(i))
    }
    pub fn resize(&mut self, new_size_in_bits: i64, value: bool) {
        assert!(new_size_in_bits >= 0);
        let old_size = self.size_in_bits;
        if new_size_in_bits > old_size {
            self.reserve(new_size_in_bits);
        }
        self.size_in_bits = new_size_in_bits;
        if old_size < new_size_in_bits {
            for i in old_size..new_size_in_bits {
                self.set(i, value);
            }
        }
    }
    pub fn fill(&mut self, value: bool) {
        for i in 0..self.size_in_bits { self.set(i, value); }
    }
    pub fn reserve(&mut self, new_capacity_in_bits: i64) {
        self.realloc_to_at_least(new_capacity_in_bits, 0);
    }
    pub fn clear(&mut self) { self.size_in_bits = 0; }
    pub fn clear_and_shrink(&mut self) {
        self.size_in_bits = 0;
        self.capacity_in_bits = 0;
        self.heap = None;
        // Inline buffer remains as backing store with zero capacity,
        // matching upstream; next append reallocates.
    }
    pub fn as_span(&self) -> BoundedBitSpan<'_> {
        BoundedBitSpan::new(self.data(), self.size_in_bits)
    }
    pub fn as_mutable_span(&mut self) -> MutableBoundedBitSpan<'_> {
        // Hoist the size read: `data_mut()` mutably borrows all of `self`,
        // so reading `self.size_in_bits` afterwards in the same call fails.
        let size_in_bits = self.size_in_bits;
        MutableBoundedBitSpan::new(self.data_mut(), size_in_bits)
    }
    fn ensure_space_for_one(&mut self) {
        if self.size_in_bits >= self.capacity_in_bits {
            self.realloc_to_at_least(self.size_in_bits + 1, 0);
        }
    }
    fn realloc_to_at_least(&mut self, min_capacity_in_bits: i64, initial_value: BitInt) {
        if self.capacity_in_bits >= min_capacity_in_bits { return; }
        let min_capacity_in_ints = required_ints_for_bits(min_capacity_in_bits);
        let min_new_capacity_in_ints = 2 * required_ints_for_bits(self.capacity_in_bits);
        let new_capacity_in_ints = min_capacity_in_ints.max(min_new_capacity_in_ints);
        let ints_to_copy = self.used_ints_amount() as usize;
        let mut new_data = vec![initial_value; new_capacity_in_ints as usize];
        new_data[..ints_to_copy].copy_from_slice(&self.data()[..ints_to_copy]);
        self.heap = Some(new_data);
        self.capacity_in_bits = new_capacity_in_ints * BITS_PER_INT;
    }
    fn used_ints_amount(&self) -> i64 { required_ints_for_bits(self.size_in_bits) }
}
impl<const N: i64> Clone for BitVector<N> {
    fn clone(&self) -> Self { Self::from_span(self.as_span()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn append_grow_resize() {
        let mut v: BitVector<64> = BitVector::new();
        assert_eq!(v.capacity(), 64);
        for i in 0..100 { v.append(i % 3 == 0); }
        assert_eq!(v.size(), 100);
        assert!(v.capacity() >= 128);
        assert!(v.test(99));
        assert!(!v.test(98));
        v.resize(10, false);
        assert_eq!(v.size(), 10);
        v.resize(20, true);
        assert!(v.test(19));
        v.fill(false);
        assert!(v.iter().all(|b| !b));
        let from_bools = BitVector::<64>::from_bools(&[true, false, true]);
        assert_eq!(from_bools.iter().collect::<Vec<_>>(), vec![true, false, true]);
        v.clear_and_shrink();
        assert_eq!(v.capacity(), 0);
        v.append(true);
        assert!(v.test(0));
    }
}
