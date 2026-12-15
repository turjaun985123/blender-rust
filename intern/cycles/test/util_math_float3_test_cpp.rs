//! Rust port of upstream Blender file `intern/cycles/test/util_math_float3_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_math_float3_test.cpp";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written";

//! float3 fmod component-wise (Rust % is truncated remainder, like fmod).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
pub fn make_float3(x: f32, y: f32, z: f32) -> Float3 {
    Float3 { x, y, z }
}
pub fn fmod(a: Float3, b: f32) -> Float3 {
    Float3 { x: a.x % b, y: a.y % b, z: a.z % b }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: Float3, b: Float3) {
        assert!((a.x - b.x).abs() <= 1e-6, "{} {}", a.x, b.x); assert!((a.y - b.y).abs() <= 1e-6, "{} {}", a.y, b.y); assert!((a.z - b.z).abs() <= 1e-6, "{} {}", a.z, b.z);
    }
    #[test] fn fmod_cases() {
        near(fmod(make_float3(1.2, 2.3, 3.4), 1.0), make_float3(0.2, 0.3, 0.4));
        near(fmod(make_float3(1.2, 2.3, 3.4), 1.2), make_float3(0.0, 1.1, 1.0));
        near(fmod(make_float3(1.2, 2.3, 3.4), 1000000.0), make_float3(1.2, 2.3, 3.4));
        near(fmod(make_float3(1999999.2, 2000000.3, 2000001.4), 1000000.0), make_float3(999999.25, 0.25, 1.375));
        near(fmod(make_float3(5.1, -5.1, 0.0), 3.0), make_float3(2.1, -2.1, 0.0));
        near(fmod(make_float3(5.1, -5.1, 0.0), -3.0), make_float3(2.1, -2.1, 0.0));
    }
}
