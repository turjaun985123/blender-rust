//! Rust port of upstream Blender file `intern/cycles/test/util_types_spherical_harmonics_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_types_spherical_harmonics_test.cpp";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";

//! Packed spherical harmonics rest coefficients (8-bit quantized).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 { pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } } }
pub struct PackedSphericalHarmonicsRest {
    pub coefficients: [u8; 3 * Self::MAX_COEFFICIENTS],
}
impl PackedSphericalHarmonicsRest {
    pub const MAX_DEGREES: usize = 3;
    pub const MAX_COEFFICIENTS: usize = 15;
    pub fn new() -> Self { Self { coefficients: [0; 45] } }
}
impl Default for PackedSphericalHarmonicsRest { fn default() -> Self { Self::new() } }
pub fn float_to_byte(f: f32) -> u8 { (f.clamp(0.0, 1.0) * 255.0 + 0.5) as u8 }
pub fn byte_to_float(b: u8) -> f32 { b as f32 / 255.0 }
pub fn quantize_spherical_harmonics(v: f32) -> u8 {
    float_to_byte(((v + 1.0) / 2.0).clamp(0.0, 1.0))
}
pub fn unquantize_spherical_harmonics(b: u8) -> f32 { byte_to_float(b) * 2.0 - 1.0 }
pub fn spherical_harmonics_rest_fill_zero(sh: &mut PackedSphericalHarmonicsRest) {
    let zero = quantize_spherical_harmonics(0.0);
    sh.coefficients = [zero; 45];
}
pub fn spherical_harmonics_rest_set_coefficient(
    sh: &mut PackedSphericalHarmonicsRest, index: usize, value: Float3) {
    debug_assert!(index < PackedSphericalHarmonicsRest::MAX_COEFFICIENTS);
    let i = index * 3;
    sh.coefficients[i] = quantize_spherical_harmonics(value.x);
    sh.coefficients[i + 1] = quantize_spherical_harmonics(value.y);
    sh.coefficients[i + 2] = quantize_spherical_harmonics(value.z);
}
pub fn spherical_harmonics_rest_get_coefficient(
    sh: &PackedSphericalHarmonicsRest, index: usize) -> Float3 {
    debug_assert!(index < PackedSphericalHarmonicsRest::MAX_COEFFICIENTS);
    let i = index * 3;
    Float3::new(unquantize_spherical_harmonics(sh.coefficients[i]),
                unquantize_spherical_harmonics(sh.coefficients[i + 1]),
                unquantize_spherical_harmonics(sh.coefficients[i + 2]))
}
pub fn is_near_float3(a: Float3, b: Float3, eps: f32) -> bool {
    (a.x-b.x).abs() <= eps && (a.y-b.y).abs() <= eps && (a.z-b.z).abs() <= eps
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pack_unpack() {
        let mut sh = PackedSphericalHarmonicsRest::new();
        spherical_harmonics_rest_fill_zero(&mut sh);
        for i in 0..PackedSphericalHarmonicsRest::MAX_COEFFICIENTS {
            assert!(is_near_float3(spherical_harmonics_rest_get_coefficient(&sh, i),
                                   Float3::new(0.0, 0.0, 0.0), 1.0 / 127.0));
        }
        spherical_harmonics_rest_set_coefficient(&mut sh, 1, Float3::new(0.1, -0.2, 0.3));
        assert!(is_near_float3(spherical_harmonics_rest_get_coefficient(&sh, 1),
                               Float3::new(0.1, -0.2, 0.3), 1.0 / 127.0));
    }
}
