//! Rust port of upstream Blender file `intern/libmv/third_party/msinttypes/stdint.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! BSD-3-Clause third-party header by Alexander Chemeris (2006-2008), for MSVC; no upstream code copied.
//! ISO C99 stdint types for MSVC mapped to Rust primitives: exact/
//! least/fast width aliases (least=fast=exact width upstream),
//! intptr/uintptr pointer-sized, intmax/uintmax 64-bit, and the
//! INT*_MIN/MAX, UINT*_MAX, SIG_ATOMIC and WINT limits.

pub const ORIGINAL_PATH: &str = "intern/libmv/third_party/msinttypes/stdint.h";
pub const ORIGINAL_LINES: u32 = 247;
pub const STATUS: &str = "written";

pub type Int8 = i8;
pub type Int16 = i16;
pub type Int32 = i32;
pub type Int64 = i64;
pub type Uint8 = u8;
pub type Uint16 = u16;
pub type Uint32 = u32;
pub type Uint64 = u64;
// Least-width types (upstream: identical to exact width).
pub type IntLeast8 = i8;
pub type IntLeast16 = i16;
pub type IntLeast32 = i32;
pub type IntLeast64 = i64;
pub type UintLeast8 = u8;
pub type UintLeast16 = u16;
pub type UintLeast32 = u32;
pub type UintLeast64 = u64;
// Fastest minimum-width types (upstream: identical to exact width).
pub type IntFast8 = i8;
pub type IntFast16 = i16;
pub type IntFast32 = i32;
pub type IntFast64 = i64;
pub type UintFast8 = u8;
pub type UintFast16 = u16;
pub type UintFast32 = u32;
pub type UintFast64 = u64;
// Pointer-sized (upstream __int64 on Win64, _W64 int on Win32).
pub type Intptr = isize;
pub type Uintptr = usize;
// Maximum-width types.
pub type Intmax = i64;
pub type Uintmax = u64;

pub const INT8_MIN: i8 = i8::MIN;
pub const INT8_MAX: i8 = i8::MAX;
pub const INT16_MIN: i16 = i16::MIN;
pub const INT16_MAX: i16 = i16::MAX;
pub const INT32_MIN: i32 = i32::MIN;
pub const INT32_MAX: i32 = i32::MAX;
pub const INT64_MIN: i64 = i64::MIN;
pub const INT64_MAX: i64 = i64::MAX;
pub const UINT8_MAX: u8 = u8::MAX;
pub const UINT16_MAX: u16 = u16::MAX;
pub const UINT32_MAX: u32 = u32::MAX;
pub const UINT64_MAX: u64 = u64::MAX;
pub const INT_LEAST8_MIN: i8 = INT8_MIN;
pub const INT_LEAST8_MAX: i8 = INT8_MAX;
pub const INT_LEAST16_MIN: i16 = INT16_MIN;
pub const INT_LEAST16_MAX: i16 = INT16_MAX;
pub const INT_LEAST32_MIN: i32 = INT32_MIN;
pub const INT_LEAST32_MAX: i32 = INT32_MAX;
pub const INT_LEAST64_MIN: i64 = INT64_MIN;
pub const INT_LEAST64_MAX: i64 = INT64_MAX;
pub const UINT_LEAST8_MAX: u8 = UINT8_MAX;
pub const UINT_LEAST16_MAX: u16 = UINT16_MAX;
pub const UINT_LEAST32_MAX: u32 = UINT32_MAX;
pub const UINT_LEAST64_MAX: u64 = UINT64_MAX;
pub const INT_FAST8_MIN: i8 = INT8_MIN;
pub const INT_FAST8_MAX: i8 = INT8_MAX;
pub const INT_FAST16_MIN: i16 = INT16_MIN;
pub const INT_FAST16_MAX: i16 = INT16_MAX;
pub const INT_FAST32_MIN: i32 = INT32_MIN;
pub const INT_FAST32_MAX: i32 = INT32_MAX;
pub const INT_FAST64_MIN: i64 = INT64_MIN;
pub const INT_FAST64_MAX: i64 = INT64_MAX;
pub const UINT_FAST8_MAX: u8 = UINT8_MAX;
pub const UINT_FAST16_MAX: u16 = UINT16_MAX;
pub const UINT_FAST32_MAX: u32 = UINT32_MAX;
pub const UINT_FAST64_MAX: u64 = UINT64_MAX;
pub const INTPTR_MIN: isize = isize::MIN;
pub const INTPTR_MAX: isize = isize::MAX;
pub const UINTPTR_MAX: usize = usize::MAX;
pub const INTMAX_MIN: i64 = INT64_MIN;
pub const INTMAX_MAX: i64 = INT64_MAX;
pub const UINTMAX_MAX: u64 = UINT64_MAX;
// Upstream: SIG_ATOMIC_MIN/MAX = INT_MIN/INT_MAX, WINT_MIN 0,
// WINT_MAX _UI16_MAX (65535).
pub const SIG_ATOMIC_MIN: i32 = i32::MIN;
pub const SIG_ATOMIC_MAX: i32 = i32::MAX;
pub const WINT_MIN: u16 = 0;
pub const WINT_MAX: u16 = u16::MAX;
pub const SIZE_MAX: usize = usize::MAX;
pub const PTRDIFF_MIN: isize = isize::MIN;
pub const PTRDIFF_MAX: isize = isize::MAX;

/// INT8_C / INT16_C / ... constant macros as typed constructors.
pub const fn int8_c(v: i8) -> i8 { v }
pub const fn int16_c(v: i16) -> i16 { v }
pub const fn int32_c(v: i32) -> i32 { v }
pub const fn int64_c(v: i64) -> i64 { v }
pub const fn uint8_c(v: u8) -> u8 { v }
pub const fn uint16_c(v: u16) -> u16 { v }
pub const fn uint32_c(v: u32) -> u32 { v }
pub const fn uint64_c(v: u64) -> u64 { v }
pub const fn intmax_c(v: i64) -> i64 { v }
pub const fn uintmax_c(v: u64) -> u64 { v }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits_match_c99() {
        assert_eq!(INT8_MIN,-128);
        assert_eq!(UINT16_MAX,65535);
        assert_eq!(INT64_MAX,9223372036854775807);
        assert_eq!(WINT_MAX,65535);
        assert_eq!(int64_c(-5),-5);
    }
}
