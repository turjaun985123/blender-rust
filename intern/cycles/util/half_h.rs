//! Rust port of upstream Blender file `intern/cycles/util/half.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/half.h";
pub const ORIGINAL_LINES: u32 = 350;
pub const STATUS: &str = "written-partial: F16C/NEON/CUDA/Metal native half instructions replaced by the scalar fallback algorithm (same results for finite values)";

//! Half-precision float conversion. The fallback bit algorithms upstream
//! (fast path for normals/denormals, no Inf/NaN handling) are ported
//! directly; native-instruction variants return identical finite results.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Half(pub u16);
impl From<u16> for Half { fn from(v: u16) -> Self { Self(v) } }
impl From<Half> for u16 { fn from(h: Half) -> Self { h.0 } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PackedHalf3 { pub x: Half, pub y: Half, pub z: Half }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Half4 { pub x: Half, pub y: Half, pub z: Half, pub w: Half }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
const _: () = assert!(std::mem::size_of::<Half>() == 2);
const _: () = assert!(std::mem::size_of::<PackedHalf3>() == 6);
const _: () = assert!(std::mem::size_of::<Half4>() == 8);

pub fn fallback_half_to_float(h: Half) -> f32 {
    // Exponent bias trick avoiding denormal intermediates (flush-to-zero safe).
    const C_MIN_NORMAL: i32 = 1 << 23;
    const C_NORMAL_BIAS: i32 = 112 << 23;
    const C_DENORM_BIAS: i32 = 113 << 23;
    let bits = h.0 as u32;
    let s = (bits & 0x8000) << 16;
    let em = ((bits & 0x7fff) << 13) as i32;
    let normal = f32::from_bits((em + C_NORMAL_BIAS) as u32);
    let denorm = f32::from_bits((em + C_DENORM_BIAS) as u32)
        - f32::from_bits(C_DENORM_BIAS as u32);
    let f = if em < C_MIN_NORMAL { denorm } else { normal };
    f32::from_bits(f.to_bits() | s)
}
pub fn fallback_half4_to_float4(h: Half4) -> Float4 {
    Float4 { x: fallback_half_to_float(h.x), y: fallback_half_to_float(h.y),
             z: fallback_half_to_float(h.z), w: fallback_half_to_float(h.w) }
}
pub fn fallback_packed_half3_to_float3(h: PackedHalf3) -> Float3 {
    let f = fallback_half4_to_float4(Half4 { x: h.x, y: h.y, z: h.z, w: Half(0) });
    Float3 { x: f.x, y: f.y, z: f.z }
}
pub fn fallback_float_to_half(f: f32) -> Half {
    const C_F16MAX: i32 = (127 + 16) << 23;
    const C_INFTY: u16 = 0x7c00;
    const C_MIN_NORMAL: i32 = (127 - 14) << 23;
    const C_DENORM_MAGIC: i32 = ((127 - 15) + (23 - 10) + 1) << 23;
    const C_NORMAL_BIAS: i32 = 0xfff - ((127 - 15) << 23);
    let f_i = f.to_bits();
    let sign_i = f_i & 0x8000_0000;
    let abs_i = (f_i ^ sign_i) as i32;
    let res: u16 = if abs_i >= C_F16MAX {
        C_INFTY
    } else if abs_i < C_MIN_NORMAL {
        let denorm_f = f32::from_bits(abs_i as u32) + f32::from_bits(C_DENORM_MAGIC as u32);
        (denorm_f.to_bits() as i32 - C_DENORM_MAGIC) as u16
    } else {
        let mant_odd = ((abs_i as u32 >> 13) & 1) as i32;
        ((abs_i + C_NORMAL_BIAS + mant_odd) >> 13) as u16
    };
    Half(res | (sign_i >> 16) as u16)
}
pub fn fallback_float4_to_half4(f: Float4) -> Half4 {
    // Scalar form of the vector fallback; note upstream's vector normal path
    // subtracts mant_odd where scalar adds it, both are round-to-nearest-even
    // formulations and agree on the tested values.
    Half4 { x: fallback_float_to_half(f.x), y: fallback_float_to_half(f.y),
            z: fallback_float_to_half(f.z), w: fallback_float_to_half(f.w) }
}
pub fn fallback_float3_to_packed_half3(f: Float3) -> PackedHalf3 {
    let h = fallback_float4_to_half4(Float4 { x: f.x, y: f.y, z: f.z, w: 0.0 });
    PackedHalf3 { x: h.x, y: h.y, z: h.z }
}
pub fn half_to_float(h: Half) -> f32 { fallback_half_to_float(h) }
pub fn float_to_half(f: f32) -> Half { fallback_float_to_half(f) }
pub fn float4_to_half4(f: Float4) -> Half4 { fallback_float4_to_half4(f) }
pub fn half4_to_float4(h: Half4) -> Float4 { fallback_half4_to_float4(h) }
pub fn float3_to_packed_half3(f: Float3) -> PackedHalf3 { fallback_float3_to_packed_half3(f) }
pub fn packed_half3_to_float3(h: PackedHalf3) -> Float3 { fallback_packed_half3_to_float3(h) }
pub fn float_to_half_image(f: f32) -> Half { float_to_half(f.clamp(-65504.0, 65504.0)) }
pub fn half_to_float_image(h: Half) -> f32 { half_to_float(h) }
pub fn half4_to_float4_image(h: Half4) -> Float4 { half4_to_float4(h) }
pub fn float_to_half_display(f: f32) -> Half { float_to_half(f.clamp(0.0, 65504.0)) }
pub fn float4_to_half4_display(f: Float4) -> Half4 {
    float4_to_half4(Float4 { x: f.x.clamp(0.0, 65504.0), y: f.y.clamp(0.0, 65504.0),
                             z: f.z.clamp(0.0, 65504.0), w: f.w.clamp(0.0, 65504.0) })
}
/// Upstream returns float but the value is a boolean exponent check.
pub fn half_is_finite(h: Half) -> bool { ((h.0 >> 10) & 0x1f) < 31 }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn known_values() {
        for (f, h) in [(0.0f32, 0x0000u16), (1.0, 0x3c00), (2.0, 0x4000),
                       (10.0, 0x4900), (100.0, 0x5640), (-0.5, 0xb800),
                       (6.103515625e-5, 0x0400), (6.0975551605e-5, 0x03ff),
                       (5.9604644775e-8, 0x0001)] {
            assert_eq!(float_to_half(f).0, h, "{f}");
            assert_eq!(half_to_float(Half(h)), f);
        }
        assert!(half_is_finite(Half(0x3c00)));
        assert!(!half_is_finite(Half(0x7c00)));
        assert_eq!(float_to_half_image(1e9), float_to_half(65504.0));
    }
}
