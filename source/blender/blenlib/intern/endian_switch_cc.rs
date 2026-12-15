//! Rust port of upstream Blender file `source/blender/blenlib/intern/endian_switch.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/endian_switch.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 94;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Array forms of the endian switch: swap every element in place.
//! Upstream takes pointer + `int size` and does nothing for size <= 0;
//! slices make the empty case the only no-op.

macro_rules! array_fn {
    ($name:ident, $t:ty) => {
        pub fn $name(values: &mut [$t]) {
            for v in values.iter_mut() {
                *v = v.swap_bytes();
            }
        }
    };
}
array_fn!(bli_endian_switch_int16_array, i16);
array_fn!(bli_endian_switch_uint16_array, u16);
array_fn!(bli_endian_switch_int32_array, i32);
array_fn!(bli_endian_switch_uint32_array, u32);
array_fn!(bli_endian_switch_int64_array, i64);
array_fn!(bli_endian_switch_uint64_array, u64);

pub fn bli_endian_switch_float_array(values: &mut [f32]) {
    for v in values.iter_mut() {
        *v = f32::from_bits(v.to_bits().swap_bytes());
    }
}
pub fn bli_endian_switch_double_array(values: &mut [f64]) {
    for v in values.iter_mut() {
        *v = f64::from_bits(v.to_bits().swap_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swaps_all_element_types() {
        let mut a = [1i16, -2];
        bli_endian_switch_int16_array(&mut a);
        assert_eq!(a, [256, -257]);
        let mut b = [0x0102_0304u32];
        bli_endian_switch_uint32_array(&mut b);
        assert_eq!(b, [0x0403_0201]);
        let mut c = [1.5f64];
        bli_endian_switch_double_array(&mut c);
        bli_endian_switch_double_array(&mut c);
        assert_eq!(c, [1.5]);
        let mut d: [u64; 0] = [];
        bli_endian_switch_uint64_array(&mut d);
    }
}
