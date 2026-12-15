//! Rust port of upstream Blender file `intern/cycles/test/util_simd_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_simd_test.cpp";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial: x86 bit-scan intrinsics expressed with trailing/leading zero counts";

//! Bit scan helpers (util/simd.h).
pub fn bsf32(x: u32) -> u32 { x.trailing_zeros() }
pub fn bsf64(x: u64) -> u32 { x.trailing_zeros() }
pub fn bsr32(x: u32) -> u32 { 31 - x.leading_zeros() }
pub fn bsr64(x: u64) -> u32 { 63 - x.leading_zeros() }
pub fn btc32(x: u32, bit: u32) -> u32 { x ^ (1u32 << bit) }
pub fn btc64(x: u64, bit: u32) -> u64 { x ^ (1u64 << bit) }
pub fn bitscan32(x: u32) -> u32 { x.trailing_zeros() }
pub fn bitscan64(x: u64) -> u32 { x.trailing_zeros() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bsf() {
        assert_eq!(bsf32(1), 0); assert_eq!(bsf32(2), 1);
        assert_eq!(bsf32(4), 2); assert_eq!(bsf32(0x80000000), 31);
        assert_eq!(bsf64(1), 0); assert_eq!(bsf64(2), 1);
        assert_eq!(bsf64(0x8000000000000000), 63);
    }
    #[test] fn bsr() {
        assert_eq!(bsr32(1), 0); assert_eq!(bsr32(2), 1);
        assert_eq!(bsr32(3), 1); assert_eq!(bsr32(4), 2);
        assert_eq!(bsr32(0x80000000), 31);
        assert_eq!(bsr64(1), 0); assert_eq!(bsr64(2), 1);
        assert_eq!(bsr64(3), 1); assert_eq!(bsr64(0x8000000000000000), 63);
    }
    #[test] fn btc() {
        assert_eq!(btc32(0, 0), 1); assert_eq!(btc32(1, 0), 0);
        assert_eq!(btc32(0, 1), 2); assert_eq!(btc32(2, 1), 0);
        assert_eq!(btc32(0, 31), 0x80000000);
        assert_eq!(btc32(0x80000000, 31), 0);
        assert_eq!(btc32(0xFFFFFFFF, 0), 0xFFFFFFFE);
        assert_eq!(btc64(0, 0), 1); assert_eq!(btc64(1, 0), 0);
        assert_eq!(btc64(0, 63), 0x8000000000000000);
        assert_eq!(btc64(0x8000000000000000, 63), 0);
    }
    #[test] fn bitscan() {
        assert_eq!(bitscan32(1), 0); assert_eq!(bitscan32(2), 1);
        assert_eq!(bitscan32(4), 2); assert_eq!(bitscan32(0x80000000), 31);
        assert_eq!(bitscan32(3), 0); assert_eq!(bitscan32(6), 1);
        assert_eq!(bitscan64(1), 0); assert_eq!(bitscan64(2), 1);
        assert_eq!(bitscan64(0x8000000000000000), 63);
        assert_eq!(bitscan64(3), 0); assert_eq!(bitscan64(6), 1);
    }
}
