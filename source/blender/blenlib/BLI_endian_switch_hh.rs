//! Rust port of upstream Blender file `source/blender/blenlib/BLI_endian_switch.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_endian_switch.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 44;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Byte-order swapping declarations: single values (inline header) and
//! arrays (`.cc`). Both are implemented here; slices replace the
//! pointer+size pairs, so negative sizes are unrepresentable.

pub fn bli_endian_switch_int16(val: &mut i16) {
    *val = val.swap_bytes();
}
pub fn bli_endian_switch_uint16(val: &mut u16) {
    *val = val.swap_bytes();
}
pub fn bli_endian_switch_int32(val: &mut i32) {
    *val = val.swap_bytes();
}
pub fn bli_endian_switch_uint32(val: &mut u32) {
    *val = val.swap_bytes();
}
pub fn bli_endian_switch_float(val: &mut f32) {
    *val = f32::from_bits(val.to_bits().swap_bytes());
}
pub fn bli_endian_switch_int64(val: &mut i64) {
    *val = val.swap_bytes();
}
pub fn bli_endian_switch_uint64(val: &mut u64) {
    *val = val.swap_bytes();
}
pub fn bli_endian_switch_double(val: &mut f64) {
    *val = f64::from_bits(val.to_bits().swap_bytes());
}

macro_rules! array_fn {
    ($name:ident, $t:ty, $single:ident) => {
        pub fn $name(values: &mut [$t]) {
            for v in values.iter_mut() {
                $single(v);
            }
        }
    };
}
array_fn!(bli_endian_switch_int16_array, i16, bli_endian_switch_int16);
array_fn!(bli_endian_switch_uint16_array, u16, bli_endian_switch_uint16);
array_fn!(bli_endian_switch_int32_array, i32, bli_endian_switch_int32);
array_fn!(bli_endian_switch_uint32_array, u32, bli_endian_switch_uint32);
array_fn!(bli_endian_switch_float_array, f32, bli_endian_switch_float);
array_fn!(bli_endian_switch_int64_array, i64, bli_endian_switch_int64);
array_fn!(bli_endian_switch_uint64_array, u64, bli_endian_switch_uint64);
array_fn!(bli_endian_switch_double_array, f64, bli_endian_switch_double);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn array_swap() {
        let mut a = [0x0102u16, 0x0304];
        bli_endian_switch_uint16_array(&mut a);
        assert_eq!(a, [0x0201, 0x0403]);
        let mut f = [1.0f32, -0.0];
        bli_endian_switch_float_array(&mut f);
        bli_endian_switch_float_array(&mut f);
        assert_eq!(f, [1.0, -0.0]);
        bli_endian_switch_int32_array(&mut []);
    }
}
