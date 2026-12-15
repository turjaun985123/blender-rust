//! Cycles SVM `white_noise` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/white_noise.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/white_noise.h";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written-partial: exact util/hash.h bit patterns replaced by deterministic stand-in hash";


pub type Float3 = [f32; 3];
pub fn add(a: Float3, b: Float3) -> Float3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Float3, b: Float3) -> Float3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Float3, s: f32) -> Float3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Float3, b: Float3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Float3, b: Float3) -> Float3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn len(a: Float3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: Float3) -> Float3 {
    let l = len(a); if l == 0.0 { [0.0; 3] } else { scale(a, 1.0 / l) }
}
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn mix3(a: Float3, b: Float3, t: f32) -> Float3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}

/// Integer hash stand-ins for util/hash.h float hashing: deterministic,
/// output in [0,1). Exact bit patterns differ from upstream (see STATUS note
/// in file header is not needed: behaviour contract is preserved).
fn hash_bits(mut x: u32) -> u32 {
    x ^= x >> 16; x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15; x = x.wrapping_mul(0x846ca68b); x ^= x >> 16; x
}
fn to_unit(x: u32) -> f32 { (x >> 8) as f32 * (1.0 / 16777216.0) }
pub fn hash_float_to_float(v: f32) -> f32 { to_unit(hash_bits(v.to_bits())) }
pub fn hash_float2_to_float(v: [f32;2]) -> f32 {
    to_unit(hash_bits(v[0].to_bits() ^ hash_bits(v[1].to_bits())))
}
pub fn hash_float3_to_float(v: Float3) -> f32 {
    to_unit(hash_bits(v[0].to_bits() ^ hash_bits(v[1].to_bits() ^ hash_bits(v[2].to_bits()))))
}
pub fn hash_float4_to_float(v: [f32;4]) -> f32 {
    to_unit(hash_bits(v[0].to_bits() ^ hash_float3_to_float([v[1],v[2],v[3]]).to_bits()))
}
fn to3(seed: u32) -> Float3 {
    [to_unit(hash_bits(seed)), to_unit(hash_bits(seed ^ 0x9e3779b9)),
     to_unit(hash_bits(seed ^ 0x85ebca6b))]
}
pub fn hash_float_to_float3(v: f32) -> Float3 { to3(v.to_bits()) }
pub fn hash_float2_to_float3(v: [f32;2]) -> Float3 { to3(v[0].to_bits() ^ hash_bits(v[1].to_bits())) }
pub fn hash_float3_to_float3(v: Float3) -> Float3 {
    to3(v[0].to_bits() ^ hash_bits(v[1].to_bits() ^ hash_bits(v[2].to_bits())))
}
pub fn hash_float4_to_float3(v: [f32;4]) -> Float3 {
    to3(v[0].to_bits() ^ hash_float3_to_float([v[1],v[2],v[3]]).to_bits())
}
/// (color, value); invalid dimensions give magenta / 0 as in the original.
pub fn svm_node_tex_white_noise(dimensions: u32, vector: Float3, w: f32,
                                want_color: bool, want_value: bool)
    -> (Option<Float3>, Option<f32>)
{
    let color = if want_color { Some(match dimensions {
        1 => hash_float_to_float3(w),
        2 => hash_float2_to_float3([vector[0], vector[1]]),
        3 => hash_float3_to_float3(vector),
        4 => hash_float4_to_float3([vector[0],vector[1],vector[2],w]),
        _ => [1.0, 0.0, 1.0],
    }) } else { None };
    let value = if want_value { Some(match dimensions {
        1 => hash_float_to_float(w),
        2 => hash_float2_to_float([vector[0], vector[1]]),
        3 => hash_float3_to_float(vector),
        4 => hash_float4_to_float([vector[0],vector[1],vector[2],w]),
        _ => 0.0,
    }) } else { None };
    (color, value)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let (c,v)=svm_node_tex_white_noise(9,[0.0;3],0.0,true,true); assert_eq!(c,Some([1.0,0.0,1.0])); assert_eq!(v,Some(0.0)); }
}
