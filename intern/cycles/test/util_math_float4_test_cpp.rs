//! Rust port of upstream Blender file `intern/cycles/test/util_math_float4_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_math_float4_test.cpp";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written";

//! float4 fmod component-wise (Rust % is truncated remainder, like fmod).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
pub fn make_float4(x: f32, y: f32, z: f32, w: f32) -> Float4 {
    Float4 { x, y, z, w }
}
pub fn fmod(a: Float4, b: f32) -> Float4 {
    Float4 { x: a.x % b, y: a.y % b, z: a.z % b, w: a.w % b }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: Float4, b: Float4) {
        assert!((a.x - b.x).abs() <= 1e-6, "{} {}", a.x, b.x); assert!((a.y - b.y).abs() <= 1e-6, "{} {}", a.y, b.y); assert!((a.z - b.z).abs() <= 1e-6, "{} {}", a.z, b.z); assert!((a.w - b.w).abs() <= 1e-6, "{} {}", a.w, b.w);
    }
    #[test] fn fmod_cases() {
        near(fmod(make_float4(1.2, 2.3, 3.4, 4.5), 1.0), make_float4(0.2, 0.3, 0.4, 0.5));
        near(fmod(make_float4(1.2, 2.3, 3.4, 0.9), 1.2), make_float4(0.0, 1.1, 1.0, 0.9));
        near(fmod(make_float4(1.2, 2.3, 3.4, 0.0), 1000000.0), make_float4(1.2, 2.3, 3.4, 0.0));
        near(fmod(make_float4(1999999.2, 2000000.3, 2000001.4, 0.0), 1000000.0), make_float4(999999.25, 0.25, 1.375, 0.0));
        near(fmod(make_float4(5.1, -5.1, 0.0, 0.0), 3.0), make_float4(2.1, -2.1, 0.0, 0.0));
        near(fmod(make_float4(5.1, -5.1, 0.0, 0.0), -3.0), make_float4(2.1, -2.1, 0.0, 0.0));
    }
}
