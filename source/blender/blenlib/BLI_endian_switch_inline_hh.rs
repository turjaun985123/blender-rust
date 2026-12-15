//! Rust port of upstream Blender file `source/blender/blenlib/BLI_endian_switch_inline.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_endian_switch_inline.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 83;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! In-place byte-order swapping for 16/32/64-bit integers and floats,
//! via `swap_bytes` (the `__builtin_bswap*` equivalent).

pub fn bli_endian_switch_uint16(val: &mut u16) {
    *val = val.swap_bytes();
}
pub fn bli_endian_switch_int16(val: &mut i16) {
    *val = val.swap_bytes();
}
pub fn bli_endian_switch_uint32(val: &mut u32) {
    *val = val.swap_bytes();
}
pub fn bli_endian_switch_int32(val: &mut i32) {
    *val = val.swap_bytes();
}
pub fn bli_endian_switch_float(val: &mut f32) {
    *val = f32::from_bits(val.to_bits().swap_bytes());
}
pub fn bli_endian_switch_uint64(val: &mut u64) {
    *val = val.swap_bytes();
}
pub fn bli_endian_switch_int64(val: &mut i64) {
    *val = val.swap_bytes();
}
pub fn bli_endian_switch_double(val: &mut f64) {
    *val = f64::from_bits(val.to_bits().swap_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swaps_and_round_trips() {
        let mut a = 0x1234u16;
        bli_endian_switch_uint16(&mut a);
        assert_eq!(a, 0x3412);
        let mut b = 0x1234_5678u32;
        bli_endian_switch_uint32(&mut b);
        assert_eq!(b, 0x7856_3412);
        let mut c = 1.0f32;
        bli_endian_switch_float(&mut c);
        assert_eq!(c.to_bits(), 0x0000_803f);
        bli_endian_switch_float(&mut c);
        assert_eq!(c, 1.0);
        let mut d = -2.5f64;
        bli_endian_switch_double(&mut d);
        bli_endian_switch_double(&mut d);
        assert_eq!(d, -2.5);
        let mut e = -1i64;
        bli_endian_switch_int64(&mut e);
        assert_eq!(e, -1);
    }
}
