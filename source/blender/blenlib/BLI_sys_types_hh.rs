//! Rust port of upstream Blender file `source/blender/blenlib/BLI_sys_types.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_sys_types.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 58;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Platform-independent integer type aliases. In Rust these are the
//! fixed-width primitives; the C typedefs are kept as aliases so ported
//! code can use the same names.

#[allow(non_camel_case_types)]
pub type int8_t = i8;
pub type int16_t = i16;
pub type int32_t = i32;
pub type int64_t = i64;
pub type uint8_t = u8;
pub type uint16_t = u16;
pub type uint32_t = u32;
pub type uint64_t = u64;

/// BSD-style aliases defined on some platforms upstream.
pub type u_int8_t = u8;
pub type u_int16_t = u16;
pub type u_int32_t = u32;
pub type u_int64_t = u64;

/// `typedef unsigned int uint` etc.
pub type uint = u32;
pub type ushort = u16;
pub type ulong = std::ffi::c_ulong;
pub type uchar = u8;

/// `UINT64_MAX`.
pub const UINT64_MAX: u64 = u64::MAX;
pub const UINT32_MAX: u32 = u32::MAX;
pub const INT32_MAX: i32 = i32::MAX;
pub const INT32_MIN: i32 = i32::MIN;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alias_sizes() {
        assert_eq!(std::mem::size_of::<uint>(), 4);
        assert_eq!(std::mem::size_of::<ushort>(), 2);
        assert_eq!(std::mem::size_of::<uchar>(), 1);
        assert_eq!(std::mem::size_of::<uint64_t>(), 8);
        assert_eq!(UINT64_MAX, 18446744073709551615);
        let v: u_int32_t = 7;
        assert_eq!(v as uint, 7);
    }
}
