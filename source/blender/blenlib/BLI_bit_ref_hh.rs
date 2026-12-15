//! Rust port of upstream Blender file `source/blender/blenlib/BLI_bit_ref.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_bit_ref.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 252;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Basis for indexed bits: bit order definition, masks, and read-only /
//! mutable references to a single bit.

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

/// Index of the integer containing `bit_index`.
pub const fn int_index_containing_bit(bit_index: i64) -> i64 {
    bit_index >> BIT_TO_INT_INDEX_SHIFT
}

/// Read-only reference to one bit in a buffer.
#[derive(Clone, Copy, Debug)]
pub struct BitRef<'a> {
    int: &'a BitInt,
    mask: BitInt,
}
impl<'a> BitRef<'a> {
    /// Reference bit `bit_index` of `data` (data need not start at that bit).
    pub fn new(data: &'a [BitInt], bit_index: i64) -> Self {
        Self {
            int: &data[int_index_containing_bit(bit_index) as usize],
            mask: mask_single_bit(bit_index & BIT_INDEX_MASK as i64),
        }
    }
    pub fn test(&self) -> bool { *self.int & self.mask != 0 }
}
impl From<BitRef<'_>> for bool {
    fn from(bit: BitRef<'_>) -> bool { bit.test() }
}
impl std::fmt::Display for BitRef<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.test() as u8)
    }
}

/// Mutable reference to one bit in a buffer.
#[derive(Debug)]
pub struct MutableBitRef<'a> {
    int: &'a mut BitInt,
    mask: BitInt,
}
impl<'a> MutableBitRef<'a> {
    pub fn new(data: &'a mut [BitInt], bit_index: i64) -> Self {
        Self {
            int: &mut data[int_index_containing_bit(bit_index) as usize],
            mask: mask_single_bit(bit_index & BIT_INDEX_MASK as i64),
        }
    }
    pub fn as_ref(&self) -> BitRef<'_> { BitRef { int: self.int, mask: self.mask } }
    pub fn test(&self) -> bool { *self.int & self.mask != 0 }
    pub fn set(&mut self) { *self.int |= self.mask; }
    pub fn reset(&mut self) { *self.int &= !self.mask; }
    pub fn set_value(&mut self, value: bool) {
        if value { self.set() } else { self.reset() }
    }
    /// Branchless variant for unpredictable values.
    pub fn set_branchless(&mut self, value: bool) {
        let value_int = value as BitInt;
        let old = *self.int;
        *self.int = (!self.mask & old) | (self.mask & !(value_int.wrapping_sub(1)));
    }
    pub fn or_assign(&mut self, value: bool) {
        if value { self.set() }
    }
    pub fn and_assign(&mut self, value: bool) {
        if !value { self.reset() }
    }
}
impl From<MutableBitRef<'_>> for bool {
    fn from(bit: MutableBitRef<'_>) -> bool { bit.test() }
}
impl std::fmt::Display for MutableBitRef<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.test() as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn masks_and_refs() {
        assert_eq!(BITS_PER_INT, 64);
        assert_eq!(required_ints_for_bits(65), 2);
        assert_eq!(mask_first_n_bits(64), u64::MAX);
        assert_eq!(mask_range_bits(2, 3), 0b11100);
        assert_eq!(mask_last_n_bits(2), 0xC000_0000_0000_0000);
        let mut data = [0u64; 2];
        MutableBitRef::new(&mut data, 65).set();
        assert!(BitRef::new(&data, 65).test());
        assert!(!BitRef::new(&data, 64).test());
        let mut bit = MutableBitRef::new(&mut data, 65);
        bit.set_branchless(false);
        assert!(!bit.test());
        bit.or_assign(true);
        assert!(bit.test());
        bit.and_assign(false);
        assert!(!bit.test());
    }
}
