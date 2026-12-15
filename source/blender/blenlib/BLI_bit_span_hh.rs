// Rust port of `source/blender/blenlib/BLI_bit_span.hh` (commit 7d892b4e).
// `blender::bits::BitSpan`/`MutableBitSpan` and bounded variants: views over
// packed bits (`BitInt` = `u64` here). A span is a word slice plus a bit
// range; bounded spans additionally guarantee the range fits the words so
// whole-word operations are safe. `set_all`/`reset_all`/`copy_from` mirror
// `intern/bit_span.cc` semantics including masking partial edge words.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_bit_span.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 488;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::ops::Range;

/// `blender::bits::BitInt`.
pub type BitInt = u64;
/// `blender::bits::BitsPerInt`.
pub const BITS_PER_INT: usize = 64;
/// `blender::bits::BitToIntIndexShift`.
pub const BIT_TO_INT_INDEX_SHIFT: u32 = 6;
/// `blender::bits::BitIndexMask`.
pub const BIT_INDEX_MASK: usize = BITS_PER_INT - 1;

fn word_mask(start: usize, end: usize) -> u64 {
    // Bits [start%64, end%64) within one word; end-start <= 64.
    let s = start & BIT_INDEX_MASK;
    let n = end - start;
    if n >= 64 { u64::MAX } else { ((1u64 << n) - 1) << s }
}

/// `blender::bits::BitSpan`.
#[derive(Debug)]
pub struct BitSpan<'a> {
    data: &'a [BitInt],
    start: usize,
    end: usize,
}

impl Clone for BitSpan<'_> {
    fn clone(&self) -> Self { *self }
}
impl Copy for BitSpan<'_> {}

/// `blender::bits::MutableBitSpan`.
#[derive(Debug)]
pub struct MutableBitSpan<'a> {
    data: &'a mut [BitInt],
    start: usize,
    end: usize,
}

/// `blender::bits::BoundedBitSpan` (range verified to fit `data`).
#[derive(Clone, Copy, Debug)]
pub struct BoundedBitSpan<'a>(BitSpan<'a>);
/// `blender::bits::MutableBoundedBitSpan`.
#[derive(Debug)]
pub struct MutableBoundedBitSpan<'a>(MutableBitSpan<'a>);

impl<'a> BitSpan<'a> {
    pub fn new(data: &'a [BitInt], size_in_bits: usize) -> Self {
        Self { data, start: 0, end: size_in_bits }
    }
    pub fn with_range(data: &'a [BitInt], bit_range: Range<usize>) -> Self {
        Self { data, start: bit_range.start, end: bit_range.end }
    }
    pub fn size(&self) -> usize { self.end - self.start }
    pub fn is_empty(&self) -> bool { self.size() == 0 }
    pub fn index_range(&self) -> Range<usize> { 0..self.size() }
    pub fn bit_range(&self) -> Range<usize> { self.start..self.end }
    pub fn data(&self) -> &[BitInt] { self.data }
    pub fn get(&self, index: usize) -> bool {
        assert!(index < self.size());
        let bit = self.start + index;
        (self.data[bit >> BIT_TO_INT_INDEX_SHIFT] >> (bit & BIT_INDEX_MASK)) & 1 == 1
    }
    fn sub(&self, start: usize, size: usize) -> Self {
        assert!(start + size <= self.size());
        Self { data: self.data, start: self.start + start, end: self.start + start + size }
    }
    pub fn take_front(&self, n: usize) -> Self { self.sub(0, n.min(self.size())) }
    pub fn take_back(&self, n: usize) -> Self {
        let n = n.min(self.size());
        self.sub(self.size() - n, n)
    }
    pub fn drop_front(&self, n: usize) -> Self {
        let n = n.min(self.size());
        self.sub(n, self.size() - n)
    }
    pub fn drop_back(&self, n: usize) -> Self { self.sub(0, self.size().saturating_sub(n)) }
    pub fn slice(&self, range: Range<usize>) -> Self {
        self.sub(range.start, range.end - range.start)
    }
    pub fn iter(&self) -> impl Iterator<Item = bool> + '_ {
        (0..self.size()).map(move |i| self.get(i))
    }
    /// Indices of set bits, relative to the span start.
    pub fn one_indices(&self) -> Vec<usize> {
        self.iter().enumerate().filter(|(_, b)| *b).map(|(i, _)| i).collect()
    }
    pub fn count_ones(&self) -> usize { self.iter().filter(|b| *b).count() }
}

impl<'a> MutableBitSpan<'a> {
    pub fn new(data: &'a mut [BitInt], size_in_bits: usize) -> Self {
        Self { data, start: 0, end: size_in_bits }
    }
    pub fn with_range(data: &'a mut [BitInt], bit_range: Range<usize>) -> Self {
        Self { data, start: bit_range.start, end: bit_range.end }
    }
    pub fn size(&self) -> usize { self.end - self.start }
    pub fn is_empty(&self) -> bool { self.size() == 0 }
    pub fn index_range(&self) -> Range<usize> { 0..self.size() }
    pub fn bit_range(&self) -> Range<usize> { self.start..self.end }
    pub fn get(&self, index: usize) -> bool {
        assert!(index < self.size());
        let bit = self.start + index;
        (self.data[bit >> BIT_TO_INT_INDEX_SHIFT] >> (bit & BIT_INDEX_MASK)) & 1 == 1
    }
    pub fn set(&mut self, index: usize, value: bool) {
        assert!(index < self.size());
        let bit = self.start + index;
        let word = &mut self.data[bit >> BIT_TO_INT_INDEX_SHIFT];
        let mask = 1u64 << (bit & BIT_INDEX_MASK);
        if value { *word |= mask; } else { *word &= !mask; }
    }
    pub fn slice(&mut self, range: Range<usize>) -> MutableBitSpan<'_> {
        assert!(range.end <= self.size());
        MutableBitSpan {
            data: self.data,
            start: self.start + range.start,
            end: self.start + range.end,
        }
    }
    pub fn take_front(&mut self, n: usize) -> MutableBitSpan<'_> {
        let n = n.min(self.size());
        self.slice(0..n)
    }
    pub fn take_back(&mut self, n: usize) -> MutableBitSpan<'_> {
        let n = n.min(self.size());
        let s = self.size() - n;
        self.slice(s..s + n)
    }
    pub fn as_span(&self) -> BitSpan<'_> {
        BitSpan { data: self.data, start: self.start, end: self.end }
    }
    fn fill_words(&mut self, value: bool) {
        if self.is_empty() { return; }
        let (start, end) = (self.start, self.end);
        let first = start >> BIT_TO_INT_INDEX_SHIFT;
        let last = (end - 1) >> BIT_TO_INT_INDEX_SHIFT;
        for w in first..=last {
            let ws = (w << BIT_TO_INT_INDEX_SHIFT).max(start);
            let we = ((w + 1) << BIT_TO_INT_INDEX_SHIFT).min(end);
            let mask = word_mask(ws, we);
            if value { self.data[w] |= mask; } else { self.data[w] &= !mask; }
        }
    }
    /// `MutableBitSpan::set_all` / `reset_all` / `fill` / `set_all(bool)`.
    pub fn set_all(&mut self) { self.fill_words(true); }
    pub fn reset_all(&mut self) { self.fill_words(false); }
    pub fn fill(&mut self, value: bool) { self.fill_words(value); }
    /// `MutableBitSpan::copy_from`.
    pub fn copy_from(&mut self, other: BitSpan<'_>) {
        assert_eq!(self.size(), other.size());
        for i in 0..self.size() {
            let v = other.get(i);
            self.set(i, v);
        }
    }
    pub fn iter(&self) -> impl Iterator<Item = bool> + '_ {
        let span = self.as_span();
        (0..span.size()).map(move |i| span.get(i))
    }
}

fn is_bounded(data_len: usize, range: &Range<usize>) -> bool {
    // Upstream `is_bounded_span`, plus this port's check that the range
    // actually fits the supplied word slice.
    if range.end > data_len * BITS_PER_INT {
        return false;
    }
    let offset = range.start;
    let size = range.end - range.start;
    if offset >= BITS_PER_INT {
        return false;
    }
    if size < BITS_PER_INT {
        return offset + size <= BITS_PER_INT;
    }
    offset == 0
}

impl<'a> BoundedBitSpan<'a> {
    pub fn new(data: &'a [BitInt], size_in_bits: usize) -> Self {
        Self::from_span(BitSpan::new(data, size_in_bits))
    }
    pub fn from_span(span: BitSpan<'a>) -> Self {
        assert!(is_bounded(span.data.len(), &span.bit_range()), "not a bounded bit span");
        Self(span)
    }
    pub fn offset(&self) -> usize { self.0.start & BIT_INDEX_MASK }
    pub fn full_ints_num(&self) -> usize { self.0.size() >> BIT_TO_INT_INDEX_SHIFT }
    pub fn final_bits_num(&self) -> usize { self.0.size() & BIT_INDEX_MASK }
    pub fn take_front(&self, n: usize) -> Self { Self(self.0.take_front(n)) }
    pub fn as_span(&self) -> BitSpan<'a> { self.0 }
}
impl<'a> std::ops::Deref for BoundedBitSpan<'a> {
    type Target = BitSpan<'a>;
    fn deref(&self) -> &BitSpan<'a> { &self.0 }
}

impl<'a> MutableBoundedBitSpan<'a> {
    pub fn new(data: &'a mut [BitInt], size_in_bits: usize) -> Self {
        Self::from_span(MutableBitSpan::new(data, size_in_bits))
    }
    pub fn from_span(span: MutableBitSpan<'a>) -> Self {
        assert!(is_bounded(span.data.len(), &span.bit_range()), "not a bounded bit span");
        Self(span)
    }
    pub fn offset(&self) -> usize { self.0.start & BIT_INDEX_MASK }
    pub fn full_ints_num(&self) -> usize { self.0.size() >> BIT_TO_INT_INDEX_SHIFT }
    pub fn final_bits_num(&self) -> usize { self.0.size() & BIT_INDEX_MASK }
    pub fn as_span(&self) -> BoundedBitSpan<'_> { BoundedBitSpan(self.0.as_span()) }
    pub fn copy_from(&mut self, other: BitSpan<'_>) { self.0.copy_from(other); }
}
impl<'a> std::ops::Deref for MutableBoundedBitSpan<'a> {
    type Target = MutableBitSpan<'a>;
    fn deref(&self) -> &MutableBitSpan<'a> { &self.0 }
}
impl<'a> std::ops::DerefMut for MutableBoundedBitSpan<'a> {
    fn deref_mut(&mut self) -> &mut MutableBitSpan<'a> { &mut self.0 }
}

/// `blender::bits::OneBitIterator`: yields indices of set bits in a word.
pub struct OneBitIterator { data: BitInt }
impl OneBitIterator {
    pub fn new(data: BitInt) -> Self { Self { data } }
}
impl Iterator for OneBitIterator {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        if self.data == 0 { return None; }
        let i = self.data.trailing_zeros() as usize;
        self.data &= self.data - 1;
        Some(i)
    }
}
/// `blender::bits::iter_1_indices` / `OneBitIteratorRange`.
pub fn iter_1_indices(value: BitInt) -> OneBitIterator { OneBitIterator::new(value) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn set_get_slice() {
        let mut words = [0u64; 3];
        let mut m = MutableBitSpan::with_range(&mut words, 60..130);
        m.set(0, true);
        m.set(69, true);
        m.set(5, true);
        assert!(m.get(0) && m.get(5) && m.get(69) && !m.get(6));
        assert_eq!(m.as_span().one_indices(), vec![0, 5, 69]);
        m.reset_all();
        assert_eq!(m.as_span().count_ones(), 0);
        m.set_all();
        assert_eq!(m.as_span().count_ones(), 70);
    }
    #[test]
    fn copy_and_bounded() {
        let src = [0b1010u64];
        let mut dst = [0u64; 1];
        MutableBoundedBitSpan::new(&mut dst, 4).copy_from(BitSpan::new(&src, 4));
        assert_eq!(dst[0] & 0b1111, 0b1010);
        assert_eq!(iter_1_indices(0b1010).collect::<Vec<_>>(), vec![1, 3]);
    }
}
