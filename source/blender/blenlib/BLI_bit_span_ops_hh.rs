//! Rust port of upstream Blender file `source/blender/blenlib/BLI_bit_span_ops.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_bit_span_ops.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 371;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Whole-span bit operations. Bounded spans are processed a machine word
//! at a time (with the final partial word masked); arbitrary spans fall
//! back to per-bit evaluation, matching upstream's two paths.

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

/// Evaluate `expr` on corresponding words of the spans and store the
/// result into `first`. All spans must have the same size; `args` are the
/// remaining operands (possibly none, e.g. for invert).
pub fn mix_into_first_expr<F>(
    expr: F, first: &mut MutableBoundedBitSpan, args: &[BoundedBitSpan],
) where F: Fn(&[BitInt]) -> BitInt {
    let size = first.size();
    assert!(args.iter().all(|a| a.size() == size));
    if size == 0 { return; }
    let full = first.full_ints_num() as usize;
    let first_offset = first.offset();
    for i in 0..full {
        let mut words = Vec::with_capacity(args.len() + 1);
        words.push(first.data()[i]);
        words.extend(args.iter().map(|a| a.data()[i]));
        let result = expr(&words);
        first.data_mut()[i] = result;
    }
    let final_bits = first.final_bits_num();
    if final_bits != 0 {
        let mut words = Vec::with_capacity(args.len() + 1);
        words.push(first.data()[full] >> first_offset);
        words.extend(args.iter().map(|a| a.data()[full] >> a.offset()));
        let result = expr(&words);
        let mask = mask_range_bits(first_offset, final_bits);
        let slot = &mut first.data_mut()[full];
        *slot = ((result << first_offset) & mask) | (*slot & !mask);
    }
}
/// Per-bit fallback for non-bounded spans: `expr` sees 0/1 values.
pub fn mix_into_first_expr_unbounded<F>(
    expr: F, first: &mut MutableBitSpan, args: &[BitSpan],
) where F: Fn(&[BitInt]) -> BitInt {
    let size = first.size();
    assert!(args.iter().all(|a| a.size() == size));
    for i in 0..size {
        let mut words = Vec::with_capacity(args.len() + 1);
        words.push(first.test(i) as BitInt);
        words.extend(args.iter().map(|a| a.test(i) as BitInt));
        let result = expr(&words) != 0;
        first.set(i, result);
    }
}

/// True when `expr` over the spans yields a 1 anywhere.
pub fn any_set_expr<F>(expr: F, first: BoundedBitSpan, args: &[BoundedBitSpan]) -> bool
where F: Fn(&[BitInt]) -> BitInt {
    let size = first.size();
    assert!(args.iter().all(|a| a.size() == size));
    if size == 0 { return false; }
    let full = first.full_ints_num() as usize;
    for i in 0..full {
        let mut words = Vec::with_capacity(args.len() + 1);
        words.push(first.data()[i]);
        words.extend(args.iter().map(|a| a.data()[i]));
        if expr(&words) != 0 { return true; }
    }
    let final_bits = first.final_bits_num();
    if final_bits != 0 {
        let mut words = Vec::with_capacity(args.len() + 1);
        words.push(first.data()[full] >> first.offset());
        words.extend(args.iter().map(|a| a.data()[full] >> a.offset()));
        if expr(&words) & mask_first_n_bits(final_bits) != 0 { return true; }
    }
    false
}

/// Call `handle` for each index where `expr` yields 1. Returning false
/// from `handle` stops early (cancellable upstream variant).
pub fn foreach_1_index_expr<F, H>(
    expr: F, mut handle: H, first: BoundedBitSpan, args: &[BoundedBitSpan],
) where F: Fn(&[BitInt]) -> BitInt, H: FnMut(i64) -> bool {
    let size = first.size();
    assert!(args.iter().all(|a| a.size() == size));
    if size == 0 { return; }
    let full = first.full_ints_num() as usize;
    for int_i in 0..full {
        let mut words = Vec::with_capacity(args.len() + 1);
        words.push(first.data()[int_i]);
        words.extend(args.iter().map(|a| a.data()[int_i]));
        let mut tmp = expr(&words);
        let offset = (int_i as i64) << BIT_TO_INT_INDEX_SHIFT;
        while tmp != 0 {
            let index = tmp.trailing_zeros() as i64 + offset;
            if !handle(index) { return; }
            tmp &= tmp - 1;
        }
    }
    let final_bits = first.final_bits_num();
    if final_bits != 0 {
        let mut words = Vec::with_capacity(args.len() + 1);
        words.push(first.data()[full] >> first.offset());
        words.extend(args.iter().map(|a| a.data()[full] >> a.offset()));
        let mut tmp = expr(&words) & mask_first_n_bits(final_bits);
        let offset = (full as i64) << BIT_TO_INT_INDEX_SHIFT;
        while tmp != 0 {
            let index = tmp.trailing_zeros() as i64 + offset;
            if !handle(index) { return; }
            tmp &= tmp - 1;
        }
    }
}
pub fn find_first_1_index_expr<F>(
    expr: F, first: BoundedBitSpan, args: &[BoundedBitSpan],
) -> Option<i64>
where F: Fn(&[BitInt]) -> BitInt {
    let mut result = None;
    foreach_1_index_expr(expr, |i| { result = Some(i); false }, first, args);
    result
}

pub fn invert(data: &mut MutableBoundedBitSpan) {
    mix_into_first_expr(|w| !w[0], data, &[]);
}
pub fn inplace_or(first: &mut MutableBoundedBitSpan, args: &[BoundedBitSpan]) {
    mix_into_first_expr(|w| w.iter().fold(0, |acc, x| acc | x), first, args);
}
pub fn inplace_or_masked(
    first: &mut MutableBoundedBitSpan, mask: BoundedBitSpan, args: &[BoundedBitSpan],
) {
    let mut all = vec![mask];
    all.extend_from_slice(args);
    mix_into_first_expr(
        |w| w[0] | (w[2..].iter().fold(0, |acc, x| acc | x) & w[1]), first, &all);
}
pub fn copy_from_or(first: &mut MutableBoundedBitSpan, args: &[BoundedBitSpan]) {
    mix_into_first_expr(|w| w[1..].iter().fold(0, |acc, x| acc | x), first, args);
}
pub fn inplace_and(first: &mut MutableBoundedBitSpan, args: &[BoundedBitSpan]) {
    mix_into_first_expr(|w| w.iter().fold(BitInt::MAX, |acc, x| acc & x), first, args);
}
pub fn has_common_set_bits(first: BoundedBitSpan, args: &[BoundedBitSpan]) -> bool {
    any_set_expr(|w| w.iter().fold(BitInt::MAX, |acc, x| acc & x), first, args)
}
pub fn any_bit_set(arg: BoundedBitSpan) -> bool { has_common_set_bits(arg, &[]) }
pub fn has_common_unset_bits(first: BoundedBitSpan, args: &[BoundedBitSpan]) -> bool {
    any_set_expr(|w| !w.iter().fold(0, |acc, x| acc | x), first, args)
}
pub fn any_bit_unset(arg: BoundedBitSpan) -> bool { has_common_unset_bits(arg, &[]) }
pub fn foreach_1_index<H: FnMut(i64) -> bool>(data: BoundedBitSpan, handle: H) {
    foreach_1_index_expr(|w| w[0], handle, data, &[]);
}
pub fn foreach_0_index<H: FnMut(i64) -> bool>(data: BoundedBitSpan, handle: H) {
    foreach_1_index_expr(|w| !w[0], handle, data, &[]);
}
pub fn find_first_1_index(data: BoundedBitSpan) -> Option<i64> {
    find_first_1_index_expr(|w| w[0], data, &[])
}
pub fn find_first_0_index(data: BoundedBitSpan) -> Option<i64> {
    find_first_1_index_expr(|w| !w[0], data, &[])
}
pub fn spans_equal(a: BoundedBitSpan, b: BoundedBitSpan) -> bool {
    if a.size() != b.size() { return false; }
    !any_set_expr(|w| w[0] ^ w[1], a, &[b])
}
pub fn spans_equal_masked(a: BoundedBitSpan, b: BoundedBitSpan, mask: BoundedBitSpan) -> bool {
    assert_eq!(mask.size(), a.size());
    assert_eq!(mask.size(), b.size());
    !any_set_expr(|w| (w[0] ^ w[1]) & w[2], a, &[b, mask])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn word_ops() {
        let mut a = [0b1010u64, 0xFF];
        let b = [0b1100u64, 0x0F];
        {
            let mut first = MutableBoundedBitSpan::new(&mut a, 70);
            inplace_or(&mut first, &[BoundedBitSpan::new(&b, 70)]);
        }
        assert_eq!(a[0], 0b1110);
        assert_eq!(a[1] & 0x3F, 0x3F); // only 6 final bits touched
        let span = BoundedBitSpan::new(&a, 70);
        assert!(any_bit_set(span));
        assert_eq!(find_first_1_index(span), Some(1));
        let mut ones = Vec::new();
        foreach_1_index(span, |i| { ones.push(i); true });
        assert_eq!(&ones[..3], &[1, 2, 3]);
        assert!(spans_equal(span, BoundedBitSpan::new(&a, 70)));
    }
    #[test]
    fn invert_masks_tail() {
        let mut a = [0u64];
        invert(&mut MutableBoundedBitSpan::new(&mut a, 4));
        assert_eq!(a[0], 0b1111);
    }
}
