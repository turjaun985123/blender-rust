//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_bit_span_test.cc`.
//! Upstream commit: 7d892b4e. Write-only, unverified (no cargo/CI run).
//! gtest cases ported to Rust #[test] with same inputs/assertions.
//! Subject is a self-contained minimal local implementation (marked
//! `local subject`) where the real subject is not yet wired across files.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_bit_span_test.cc";
pub const ORIGINAL_LINES: u32 = 486;
pub const STATUS: &str = "written";

// ---- local subject: BitSpan / MutableBitSpan over shared u64 words ----
use std::cell::RefCell;
use std::rc::Rc;
pub const BITS_PER_INT: usize = 64;
#[derive(Clone, Default)]
pub struct BitSpan {
    data: Rc<RefCell<Vec<u64>>>,
    start: usize,
    size: usize,
}
pub type MutableBitSpan = BitSpan;
impl BitSpan {
    pub fn new(words: Vec<u64>, size: usize) -> Self {
        Self { data: Rc::new(RefCell::new(words)), start: 0, size }
    }
    pub fn from_range(words: Vec<u64>, start: usize, size: usize) -> Self {
        Self { data: Rc::new(RefCell::new(words)), start, size }
    }
    pub fn sized(size: usize, value: bool) -> Self {
        let mut s = Self::new(vec![0; size.div_ceil(64)], size);
        if value { s.set_all(true); }
        s
    }
    pub fn size(&self) -> usize { self.size }
    pub fn is_empty(&self) -> bool { self.size == 0 }
    pub fn bit_range(&self) -> (usize, usize) { (self.start, self.size) }
    pub fn index_range(&self) -> std::ops::Range<usize> { 0..self.size }
    pub fn words(&self) -> Vec<u64> { self.data.borrow().clone() }
    pub fn test(&self, i: usize) -> bool {
        let bit = self.start + i;
        self.data.borrow()[bit / 64] >> (bit % 64) & 1 == 1
    }
    pub fn set(&self, i: usize, value: bool) {
        let bit = self.start + i;
        let mut d = self.data.borrow_mut();
        if value { d[bit / 64] |= 1 << (bit % 64); } else { d[bit / 64] &= !(1 << (bit % 64)); }
    }
    pub fn set_bit(&self, i: usize) { self.set(i, true); }
    pub fn reset(&self, i: usize) { self.set(i, false); }
    pub fn set_all(&self, value: bool) {
        for i in 0..self.size { self.set(i, value); }
    }
    pub fn slice(&self, start: usize, size: usize) -> Self {
        Self { data: self.data.clone(), start: self.start + start, size }
    }
    pub fn drop_front(&self, n: usize) -> Self { self.slice(n, self.size - n) }
    pub fn take_back(&self, n: usize) -> Self { self.slice(self.size - n, n) }
    pub fn copy_from(&self, src: &BitSpan) {
        for i in 0..self.size { self.set(i, src.test(i)); }
    }
    pub fn or_assign(&self, other: &BitSpan) {
        for i in 0..self.size { if other.test(i) { self.set(i, true); } }
    }
    pub fn and_assign(&self, other: &BitSpan) {
        for i in 0..self.size { if !other.test(i) { self.set(i, false); } }
    }
    pub fn iter_bits(&self) -> Vec<bool> { (0..self.size).map(|i| self.test(i)).collect() }
}
pub fn is_bounded_span(span: &BitSpan) -> bool {
    // Upstream: offset < 64, and small spans must end within the first word.
    if span.start >= 64 { return false; }
    if span.size < 64 && span.start + span.size > 64 { return false; }
    // size >= 64 with offset > 0 is also unbounded per test cases below:
    !(span.size >= 64 && span.start > 0)
}
pub fn iter_1_indices(word: u64) -> Vec<i32> {
    (0..64).filter(|&i| word >> i & 1 == 1).collect()
}
pub fn foreach_1_index(span: &BitSpan, mut f: impl FnMut(usize) -> bool) {
    for i in 0..span.size() {
        if span.test(i) && !f(i) { break; }
    }
}
pub fn find_first_1_index(span: &BitSpan) -> Option<usize> {
    (0..span.size()).find(|&i| span.test(i))
}
pub fn find_first_0_index(span: &BitSpan) -> Option<usize> {
    (0..span.size()).find(|&i| !span.test(i))
}
pub fn find_first_1_index_expr(f: impl Fn(u64, u64) -> u64, a: &BitSpan, b: &BitSpan) -> Option<usize> {
    let (aw, bw) = (a.words(), b.words());
    for (w, (&x, &y)) in aw.iter().zip(&bw).enumerate() {
        let v = f(x, y);
        if v != 0 { return Some(w * 64 + v.trailing_zeros() as usize); }
    }
    None
}
pub fn or_bools_into_bits(bools: &[bool], bits: &BitSpan) {
    for (i, &b) in bools.iter().enumerate() { if b { bits.set(i, true); } }
}
pub fn bits_to_index_ranges(bits: &BitSpan) -> Vec<(usize, usize)> {
    // (start, size) ranges of consecutive 1 bits.
    let mut ranges = Vec::new(); let mut i = 0;
    while i < bits.size() {
        if bits.test(i) {
            let start = i;
            while i < bits.size() && bits.test(i) { i += 1; }
            ranges.push((start, i - start));
        } else { i += 1; }
    }
    ranges
}
// Blender RandomNumberGenerator (48-bit LCG), exact port for test inputs.
pub struct Rng { x: u64 }
impl Rng {
    pub fn new(seed: u32) -> Self { Self { x: ((seed as u64) << 16) | 0x330e } }
    fn step(&mut self) { self.x = (0x5deece66d_u64.wrapping_mul(self.x) + 0xb) & 0xffff_ffff_ffff; }
    pub fn get_int32(&mut self) -> i32 { self.step(); (self.x >> 17) as i32 }
    pub fn get_int32_max(&mut self, max: i32) -> i32 { self.get_int32() % max }
    pub fn get_float(&mut self) -> f32 { self.get_int32() as f32 / 0x8000_0000u32 as f32 }
}
pub struct RankedBitSpan { offsets: Vec<i32>, total: usize }
impl RankedBitSpan {
    pub fn from_group_ends(offsets: Vec<i32>) -> Self {
        let total = *offsets.last().unwrap() as usize;
        Self { offsets, total }
    }
    pub fn size(&self) -> usize { self.offsets.len() - 1 }
    pub fn rank(&self, i: usize) -> i32 {
        // Group containing index i: largest g with offsets[g] <= i.
        let mut lo = 0usize; let mut hi = self.offsets.len() - 1;
        while lo < hi {
            let mid = (lo + hi + 1) / 2;
            if (self.offsets[mid] as usize) <= i { lo = mid; } else { hi = mid - 1; }
        }
        let _ = self.total;
        lo as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn default_constructor() {
        let span = BitSpan::default();
        assert!(span.is_empty()); assert_eq!(span.size(), 0);
        let span = MutableBitSpan::default();
        assert!(span.is_empty()); assert_eq!(span.size(), 0);
    }
    #[test] fn iteration() {
        let data: u64 = (1 << 2) | (1 << 3);
        let span = BitSpan::new(vec![data], 30);
        assert_eq!(span.size(), 30);
        for (index, bit) in span.iter_bits().iter().enumerate() {
            assert_eq!(*bit, index == 2 || index == 3);
        }
        assert_eq!(iter_1_indices(data), vec![2, 3]);
        assert_eq!(iter_1_indices(0xfb), vec![0, 1, 3, 4, 5, 6, 7]);
        let all = iter_1_indices(!0u64);
        assert_eq!(all.len(), 64);
        for (i, &bit_index) in all.iter().enumerate() { assert_eq!(i as i32, bit_index); }
        assert!(iter_1_indices(0).is_empty());
    }
    #[test] fn mutable_iteration() {
        let span = MutableBitSpan::new(vec![0], 40);
        assert_eq!(span.size(), 40);
        for index in 0..40 { span.set(index, index % 4 == 0); }
        assert_eq!(span.words()[0],
            0b0000_0000_0000_0000_0000_0000_0001_0001_0001_0001_0001_0001_0001_0001_0001_0001);
    }
    #[test] fn subscript_operator() {
        let mutable_span = MutableBitSpan::new(vec![0, 0], 128);
        let span = mutable_span.clone();
        assert_eq!(mutable_span.bit_range(), (0, 128));
        assert_eq!(span.bit_range(), (0, 128));
        assert!(!mutable_span.test(5)); assert!(!span.test(5));
        mutable_span.set(5, true);
        assert!(mutable_span.test(5)); assert!(span.test(5));
        assert!(!mutable_span.test(120)); assert!(!span.test(120));
        mutable_span.set(120, true);
        assert!(mutable_span.test(120)); assert!(span.test(120));
        assert_eq!(span.words()[0],
            0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0010_0000);
        assert_eq!(span.words()[1],
            0b0000_0001_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000);
    }
    #[test] fn range_constructor() {
        let mutable_span = MutableBitSpan::from_range(vec![0], 4, 3);
        let span = mutable_span.clone();
        assert!(!mutable_span.test(1)); assert!(!span.test(1));
        mutable_span.set(0, true); mutable_span.set(1, true); mutable_span.set(2, true);
        mutable_span.set(0, false); mutable_span.set(2, false);
        assert!(mutable_span.test(1)); assert!(span.test(1));
        assert_eq!(span.words()[0],
            0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0010_0000);
    }
    #[test] fn set() {
        let span = MutableBitSpan::new(vec![0], 64);
        span.set_all(true); assert_eq!(span.words()[0], u64::MAX);
        span.set_all(false); assert_eq!(span.words()[0], 0);
        span.slice(4, 8).set_all(true);
        assert_eq!(span.words()[0],
            0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_1111_1111_0000);
        span.slice(8, 30).set_all(false);
        assert_eq!(span.words()[0],
            0b0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_1111_0000);
    }
    #[test] fn set_empty() {
        MutableBitSpan::default().set_all(true);
        MutableBitSpan::default().set_all(false);
    }
    #[test] fn set_sliced() {
        let span = MutableBitSpan::new(vec![0; 10], 640);
        span.slice(5, 500).set_all(true);
        for i in 0..640 { assert_eq!(span.test(i), (5..505).contains(&i)); }
        span.slice(10, 190).set_all(false);
        for i in 0..640 {
            assert_eq!(span.test(i), (5..10).contains(&i) || (200..505).contains(&i));
        }
    }
    #[test] fn is_bounded() {
        for size in [0, 1, 50, 63, 64, 65, 100, 400] {
            assert!(is_bounded_span(&BitSpan::new(vec![0; 10], size)), "size {size}");
        }
        for (start, size) in [(0, 3), (1, 3), (10, 20), (63, 1), (10, 54)] {
            assert!(is_bounded_span(&BitSpan::from_range(vec![0; 10], start, size)));
        }
        for (start, size) in [(1, 64), (10, 64), (10, 200), (60, 5), (64, 0), (70, 5)] {
            assert!(!is_bounded_span(&BitSpan::from_range(vec![0; 10], start, size)));
        }
    }
    #[test] fn copy_from() {
        let mut src_data = vec![0u64; 30];
        let mut i: u64 = 0;
        for v in &mut src_data { *v = i; i += 234589766883; }
        let src = BitSpan::new(src_data, 30 * BITS_PER_INT);
        let dst = MutableBitSpan::new(vec![u64::MAX; 4], 100);
        dst.copy_from(&src.slice(401, 100));
        for i in dst.index_range() { assert_eq!(dst.test(i), src.test(401 + i)); }
    }
    #[test] fn in_place_or() {
        let span_1 = MutableBitSpan::new(vec![0; 100], 100 * BITS_PER_INT);
        for i in span_1.index_range() { span_1.set(i, i % 2 == 0); }
        let span_2 = MutableBitSpan::new(vec![0; 100], 100 * BITS_PER_INT);
        for i in span_2.index_range() { span_2.set(i, i % 2 != 0); }
        span_1.or_assign(&span_2);
        for i in span_1.index_range() { assert!(span_1.test(i)); }
    }
    #[test] fn in_place_and() {
        let span_1 = MutableBitSpan::new(vec![0; 100], 100 * BITS_PER_INT);
        for i in span_1.index_range() { span_1.set(i, i % 2 == 0); }
        let span_2 = MutableBitSpan::new(vec![0; 100], 100 * BITS_PER_INT);
        for i in span_2.index_range() { span_2.set(i, i % 2 != 0); }
        span_1.and_assign(&span_2);
        for i in span_1.index_range() { assert!(!span_1.test(i)); }
    }
    #[test] fn for_each_1() {
        let span = MutableBitSpan::new(vec![0; 2], 2 * BITS_PER_INT);
        for i in [1, 28, 37, 86] { span.set_bit(i); }
        let mut indices = Vec::new();
        foreach_1_index(&span.slice(4, span.size() - 4), |i| { indices.push(i); true });
        assert_eq!(indices, vec![24, 33, 82]);
    }
    #[test] fn for_each_1_cancel() {
        let vec_bits = BitSpan::sized(100, false);
        vec_bits.set_bit(4); vec_bits.set_bit(10); vec_bits.set_bit(20);
        let mut indices = Vec::new();
        foreach_1_index(&vec_bits, |i| { indices.push(i); i < 5 });
        assert_eq!(indices, vec![4, 10]);
        let mut indices = Vec::new();
        foreach_1_index(&vec_bits, |i| { indices.push(i); i < 15 });
        assert_eq!(indices, vec![4, 10, 20]);
        let mut indices = Vec::new();
        foreach_1_index(&vec_bits, |i| { indices.push(i); false });
        assert_eq!(indices, vec![4]);
        let mut indices = Vec::new();
        foreach_1_index(&vec_bits, |i| { indices.push(i); true });
        assert_eq!(indices, vec![4, 10, 20]);
    }
    #[test] fn find_first_1_index_test() {
        assert_eq!(find_first_1_index(&BitSpan::sized(0, false)), None);
        assert_eq!(find_first_1_index(&BitSpan::sized(10_000, false)), None);
        assert_eq!(find_first_1_index(&BitSpan::sized(10_000, true)), Some(0));
        let vec_bits = BitSpan::sized(10, false); vec_bits.set_bit(6);
        assert_eq!(find_first_1_index(&vec_bits), Some(6));
        let vec_bits = BitSpan::sized(10_000, false); vec_bits.set_bit(2_500);
        assert_eq!(find_first_1_index(&vec_bits), Some(2_500));
        assert_eq!(find_first_1_index(&vec_bits.drop_front(100)), Some(2_400));
        let a = BitSpan::sized(10_000, false);
        let b = BitSpan::sized(10_000, false);
        for i in [2_000, 2_400, 2_500] { a.set_bit(i); }
        for i in [2_000, 2_400, 2_600] { b.set_bit(i); }
        assert_eq!(find_first_1_index_expr(|x, y| x ^ y, &a, &b), Some(2_500));
    }
    #[test] fn find_first_0_index_test() {
        assert_eq!(find_first_0_index(&BitSpan::sized(0, false)), None);
        assert_eq!(find_first_0_index(&BitSpan::sized(10_000, true)), None);
        assert_eq!(find_first_0_index(&BitSpan::sized(10_000, false)), Some(0));
        let vec_bits = BitSpan::sized(10_000, true); vec_bits.reset(2_500);
        assert_eq!(find_first_0_index(&vec_bits), Some(2_500));
        assert_eq!(find_first_0_index(&vec_bits.drop_front(100)), Some(2_400));
    }
    #[test] fn or_bools_into_bits_test() {
        let mut bools = vec![false; 5]; bools[2] = true;
        let bits = BitSpan::sized(bools.len(), false); bits.set_bit(0);
        or_bools_into_bits(&bools, &bits);
        assert!(bits.test(0)); assert!(!bits.test(1)); assert!(bits.test(2));
        assert!(!bits.test(3)); assert!(!bits.test(4));
        let bools = vec![true; 100];
        let bits = BitSpan::sized(1000, false);
        or_bools_into_bits(&bools, &bits.slice(100, 500));
        assert!(!bits.test(99)); assert!(bits.test(100)); assert!(bits.test(101));
        assert!(bits.test(199)); assert!(!bits.test(200));
    }
    #[test] fn to_index_ranges_small() {
        let bits = BitSpan::sized(10, false);
        for i in [2, 3, 4, 6, 7] { bits.set_bit(i); }
        let ranges = bits_to_index_ranges(&bits);
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0], (2, 3)); // from_begin_end_inclusive(2, 4)
        assert_eq!(ranges[1], (6, 2)); // from_begin_end_inclusive(6, 7)
    }
    #[test] fn to_index_ranges_all_ones() {
        let bits = BitSpan::sized(10000, true);
        let ranges = bits_to_index_ranges(&bits.take_back(8765));
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0], (0, 8765));
    }
    #[test] fn ranked_from_group_ends() {
        let mut rng = Rng::new(0);
        let mut offsets: Vec<i32> = vec![0];
        for _ in 0..20000 {
            let size = if rng.get_float() < 0.1 { rng.get_int32_max(200) + 1 } else { rng.get_int32_max(8) + 1 };
            offsets.push(offsets.last().unwrap() + size);
        }
        let total = *offsets.last().unwrap() as usize;
        let mut expected = vec![0i32; total];
        for g in 0..offsets.len() - 1 {
            for i in offsets[g]..offsets[g + 1] { expected[i as usize] = g as i32; }
        }
        let map = RankedBitSpan::from_group_ends(offsets.clone());
        assert_eq!(map.size(), offsets.len() - 1);
        for (i, &e) in expected.iter().enumerate() { assert_eq!(map.rank(i), e); }
    }
    #[test] fn ranked_from_group_ends_single_element_groups() {
        let offsets: Vec<i32> = (0..130).collect();
        let map = RankedBitSpan::from_group_ends(offsets);
        for i in 0..129 { assert_eq!(map.rank(i), i as i32); }
    }
}
