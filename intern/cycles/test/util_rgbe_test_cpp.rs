//! Rust port of upstream Blender file `intern/cycles/test/util_rgbe_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_rgbe_test.cpp";
pub const ORIGINAL_LINES: u32 = 65;
pub const STATUS: &str = "written";

//! RGBE shared-exponent packing (util/types_rgbe.h): 8-bit mantissas,
//! 5-bit exponent biased by 15, 3 sign bits in the exponent byte.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 { pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rgbe { pub r: u8, pub g: u8, pub b: u8, pub e: u8 }
pub const RGBE_EXP_BIAS: i32 = 15;
pub const RGBE_MANTISSA_BITS: i32 = 8;
pub const RGBE_EXPONENT_BITS: i32 = 5;
pub const RGBE_MAX: f32 = 65280.0;
fn floor_log2f(x: f32) -> i32 {
    // Exponent of the float representation (x > 0, finite here).
    ((x.to_bits() >> 23) & 0xff) as i32 - 127
}
pub fn rgb_to_rgbe(rgb: Float3) -> Rgbe {
    let max_v = rgb.x.abs().max(rgb.y.abs()).max(rgb.z.abs()).min(RGBE_MAX);
    if max_v < 0.5f32 * 2f32.powi(-RGBE_EXP_BIAS - RGBE_MANTISSA_BITS) {
        return Rgbe::default();
    }
    let mut e = (-RGBE_EXP_BIAS - 1).max(floor_log2f(max_v)) + 1;
    let mut v = 2f32.powi(RGBE_MANTISSA_BITS - e);
    if (max_v * v).round() as i32 == (1 << RGBE_MANTISSA_BITS) {
        e += 1;
        v *= 0.5;
    }
    let sign_bits = (((rgb.x.to_bits() >> 31) << 7)
        | ((rgb.y.to_bits() >> 31) << 6)
        | ((rgb.z.to_bits() >> 31) << 5)) as u8;
    let q = |c: f32| (c.abs() * v).round().min(255.0) as u8;
    Rgbe { r: q(rgb.x), g: q(rgb.y), b: q(rgb.z),
           e: (((e + RGBE_EXP_BIAS) & 0x1f) as u8) | sign_bits }
}
pub fn rgbe_to_rgb(rgbe: Rgbe) -> Float3 {
    if rgbe == Rgbe::default() { return Float3::new(0.0, 0.0, 0.0); }
    let e = (rgbe.e & 0x1f) as i32;
    let f = 2f32.powi(e - (RGBE_EXP_BIAS + RGBE_MANTISSA_BITS));
    let apply_sign = |v: f32, mask: u32, shift: u32| {
        f32::from_bits(v.to_bits() | ((rgbe.e as u32 & mask) << shift))
    };
    Float3::new(apply_sign(rgbe.r as f32 * f, 0x80, 24),
                apply_sign(rgbe.g as f32 * f, 0x40, 25),
                apply_sign(rgbe.b as f32 * f, 0x20, 26))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn round_trip() {
        for (input, want) in [
            (Float3::new(7.334898, 5.811583, 2.414717), Float3::new(7.34375, 5.8125, 2.40625)),
            (Float3::new(0.08750992, 0.05150064, 0.24991725),
             Float3::new(0.087890625, 0.05078125, 0.25)),
            (Float3::new(4e-6, 30257.0, 1.0), Float3::new(0.0, 30208.0, 0.0)),
            (Float3::new(0.0, 0.0, 0.0), Float3::new(0.0, 0.0, 0.0)),
            (Float3::new(5.9e-8, 0.0, 0.0), Float3::new(0.0, 0.0, 0.0)),
            (Float3::new(6.0e-8, 0.0, 0.0), Float3::new(1.1920928955078125e-7, 0.0, 0.0)),
            (Float3::new(-0.863880, 0.558654, -0.223357),
             Float3::new(-0.86328125, 0.55859375, -0.22265625)),
            (Float3::new(-f32::MAX, f32::MAX, 0.0), Float3::new(-65280.0, 65280.0, 0.0)),
            (Float3::new(f32::INFINITY, 127.0, 129.0), Float3::new(65280.0, 0.0, 256.0)),
        ] {
            assert_eq!(rgbe_to_rgb(rgb_to_rgbe(input)), want, "{input:?}");
        }
    }
}
