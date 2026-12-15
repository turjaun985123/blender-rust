//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_math_vector_safe.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_math_vector_safe.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 275;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_math_safe.bsl.hh"

template<typename VecT> VecT safe_mod(VecT a, VecT b)
{
  return select(VecT(0), mod(a, b), notEqual(b, VecT(0)));
}
template float2 safe_mod<float2>(float2, float2);
template float3 safe_mod<float3>(float3, float3);
template float4 safe_mod<float4>(float4, float4);

float2 safe_mod(float2 a, float b)
{
  return (b != 0.0f) ? mod(a, float2(b)) : float2(0);
}
float3 safe_mod(float3 a, float b)
{
  return (b != 0.0f) ? mod(a, float3(b)) : float3(0);
}
float4 safe_mod(float4 a, float b)
{
  return (b != 0.0f) ? mod(a, float4(b)) : float4(0);
}

float2 compatible_mod(float2 a, float b)
{
  return float2(compatible_mod(a.x, b), compatible_mod(a.y, b));
}

float3 compatible_mod(float3 a, float b)
{
  return float3(compatible_mod(a.x, b), compatible_mod(a.y, b), compatible_mod(a.z, b));
}

float4 compatible_mod(float4 a, float b)
{
  return float4(compatible_mod(a.x, b),
                compatible_mod(a.y, b),
                compatible_mod(a.z, b),
                compatible_mod(a.w, b));
}

float2 compatible_mod(float2 a, float2 b)
{
  return float2(compatible_mod(a.x, b.x), compatible_mod(a.y, b.y));
}

float3 compatible_mod(float3 a, float3 b)
{
  return float3(compatible_mod(a.x, b.x), compatible_mod(a.y, b.y), compatible_mod(a.z, b.z));
}

float4 compatible_mod(float4 a, float4 b)
{
  return float4(compatible_mod(a.x, b.x),
                compatible_mod(a.y, b.y),
                compatible_mod(a.z, b.z),
                compatible_mod(a.w, b.w));
}

template<typename VecT> VecT safe_divide(VecT a, VecT b)
{
  return select(VecT(0), a / b, notEqual(b, VecT(0)));
}
template float2 safe_divide<float2>(float2, float2);
template float3 safe_divide<float3>(float3, float3);
template float4 safe_divide<float4>(float4, float4);

float2 safe_divide(float2 a, float b)
{
  return (b != 0.0f) ? (a / b) : float2(0);
}
float3 safe_divide(float3 a, float b)
{
  return (b != 0.0f) ? (a / b) : float3(0);
}
float4 safe_divide(float4 a, float b)
{
  return (b != 0.0f) ? (a / b) : float4(0);
}

template<typename VecT> VecT safe_normalize_and_get_length(VecT vector, float &out_length)
{
  float length_squared = dot(vector, vector);
  constexpr float threshold = 1e-35f;
  if (length_squared > threshold) {
    float length_inv = inversesqrt(length_squared);
    out_length = 1.0f / length_inv;
    return vector * length_inv;
  }

  out_length = 0.0f;
  VecT result = VecT(0.0f);
  result[0] = 1.0f;
  return result;
}
template float2 safe_normalize_and_get_length<float2>(float2, float &);
template float3 safe_normalize_and_get_length<float3>(float3, float &);
template float4 safe_normalize_and_get_length<float4>(float4, float &);

template<typename VecT> VecT safe_normalize(VecT vector)
{
  float unused_length = 0.0f;
  return safe_normalize_and_get_length(vector, unused_length);
}
template float2 safe_normalize<float2>(float2);
template float3 safe_normalize<float3>(float3);
template float4 safe_normalize<float4>(float4);

template<typename VecT> VecT normalize_fallback(VecT vector, VecT fallback)
{
  float length_squared = dot(vector, vector);
  constexpr float threshold = 1e-35f;
  if (length_squared > threshold) {
    return vector * inversesqrt(length_squared);
  }

  return fallback;
}
template float2 normalize_fallback<float2>(float2, float2);
template float3 normalize_fallback<float3>(float3, float3);
template float4 normalize_fallback<float4>(float4, float4);

template<typename VecT> VecT safe_rcp(VecT a)
{
  return select(VecT(0.0f), (1.0f / a), notEqual(a, VecT(0.0f)));
}
template float2 safe_rcp<float2>(float2);
template float3 safe_rcp<float3>(float3);
template float4 safe_rcp<float4>(float4);

float2 fallback_pow(float2 a, float b, float2 fallback)
{
  return float2(fallback_pow(a.x, b, fallback.x), fallback_pow(a.y, b, fallback.y));
}
float3 fallback_pow(float3 a, float b, float3 fallback)
{
  return float3(fallback_pow(a.x, b, fallback.x),
                fallback_pow(a.y, b, fallback.y),
                fallback_pow(a.z, b, fallback.z));
}
float4 fallback_pow(float4 a, float b, float4 fallback)
{
  return float4(fallback_pow(a.x, b, fallback.x),
                fallback_pow(a.y, b, fallback.y),
                fallback_pow(a.z, b, fallback.z),
                fallback_pow(a.w, b, fallback.w));
}

float2 compatible_pow(float2 a, float2 b)
{
  return float2(compatible_pow(a.x, b.x), compatible_pow(a.y, b.y));
}
float3 compatible_pow(float3 a, float3 b)
{
  return float3(compatible_pow(a.x, b.x), compatible_pow(a.y, b.y), compatible_pow(a.z, b.z));
}
float4 compatible_pow(float4 a, float4 b)
{
  return float4(compatible_pow(a.x, b.x),
                compatible_pow(a.y, b.y),
                compatible_pow(a.z, b.z),
                compatible_pow(a.w, b.w));
}

bool2 compatible_isnan(float2 a)
{
  return bool2(compatible_isnan(a.x), compatible_isnan(a.y));
}
bool3 compatible_isnan(float3 a)
{
  return bool3(compatible_isnan(a.x), compatible_isnan(a.y), compatible_isnan(a.z));
}
bool4 compatible_isnan(float4 a)
{
  return bool4(
      compatible_isnan(a.x), compatible_isnan(a.y), compatible_isnan(a.z), compatible_isnan(a.w));
}

bool2 compatible_isinf(float2 a)
{
  return bool2(compatible_isinf(a.x), compatible_isinf(a.y));
}
bool3 compatible_isinf(float3 a)
{
  return bool3(compatible_isinf(a.x), compatible_isinf(a.y), compatible_isinf(a.z));
}
bool4 compatible_isinf(float4 a)
{
  return bool4(
      compatible_isinf(a.x), compatible_isinf(a.y), compatible_isinf(a.z), compatible_isinf(a.w));
}

float2 wrap(float2 a, float2 b, float2 c)
{
  return float2(wrap(a.x, b.x, c.x), wrap(a.y, b.y, c.y));
}

float3 wrap(float3 a, float3 b, float3 c)
{
  return float3(wrap(a.x, b.x, c.x), wrap(a.y, b.y, c.y), wrap(a.z, b.z, c.z));
}

float4 wrap(float4 a, float4 b, float4 c)
{
  return float4(
      wrap(a.x, b.x, c.x), wrap(a.y, b.y, c.y), wrap(a.z, b.z, c.z), wrap(a.w, b.w, c.w));
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_math_safe.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[];

/// One declared function in the embedded source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDesc {
    pub name: &'static str,
    pub return_type: &'static str,
    pub params: &'static str,
    pub attributes: &'static str,
}

pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "safe_mod", return_type: "VecT", params: "VecT a, VecT b", attributes: "" },
    FunctionDesc { name: "safe_mod", return_type: "float2", params: "float2 a, float b", attributes: "" },
    FunctionDesc { name: "safe_mod", return_type: "float3", params: "float3 a, float b", attributes: "" },
    FunctionDesc { name: "safe_mod", return_type: "float4", params: "float4 a, float b", attributes: "" },
    FunctionDesc { name: "compatible_mod", return_type: "float2", params: "float2 a, float b", attributes: "" },
    FunctionDesc { name: "compatible_mod", return_type: "float3", params: "float3 a, float b", attributes: "" },
    FunctionDesc { name: "compatible_mod", return_type: "float4", params: "float4 a, float b", attributes: "" },
    FunctionDesc { name: "compatible_mod", return_type: "float2", params: "float2 a, float2 b", attributes: "" },
    FunctionDesc { name: "compatible_mod", return_type: "float3", params: "float3 a, float3 b", attributes: "" },
    FunctionDesc { name: "compatible_mod", return_type: "float4", params: "float4 a, float4 b", attributes: "" },
    FunctionDesc { name: "safe_divide", return_type: "VecT", params: "VecT a, VecT b", attributes: "" },
    FunctionDesc { name: "safe_divide", return_type: "float2", params: "float2 a, float b", attributes: "" },
    FunctionDesc { name: "safe_divide", return_type: "float3", params: "float3 a, float b", attributes: "" },
    FunctionDesc { name: "safe_divide", return_type: "float4", params: "float4 a, float b", attributes: "" },
    FunctionDesc { name: "safe_normalize_and_get_length", return_type: "VecT", params: "VecT vector, float &out_length", attributes: "" },
    FunctionDesc { name: "safe_normalize", return_type: "VecT", params: "VecT vector", attributes: "" },
    FunctionDesc { name: "normalize_fallback", return_type: "VecT", params: "VecT vector, VecT fallback", attributes: "" },
    FunctionDesc { name: "safe_rcp", return_type: "VecT", params: "VecT a", attributes: "" },
    FunctionDesc { name: "fallback_pow", return_type: "float2", params: "float2 a, float b, float2 fallback", attributes: "" },
    FunctionDesc { name: "fallback_pow", return_type: "float3", params: "float3 a, float b, float3 fallback", attributes: "" },
    FunctionDesc { name: "fallback_pow", return_type: "float4", params: "float4 a, float b, float4 fallback", attributes: "" },
    FunctionDesc { name: "compatible_pow", return_type: "float2", params: "float2 a, float2 b", attributes: "" },
    FunctionDesc { name: "compatible_pow", return_type: "float3", params: "float3 a, float3 b", attributes: "" },
    FunctionDesc { name: "compatible_pow", return_type: "float4", params: "float4 a, float4 b", attributes: "" },
    FunctionDesc { name: "compatible_isnan", return_type: "bool2", params: "float2 a", attributes: "" },
    FunctionDesc { name: "compatible_isnan", return_type: "bool3", params: "float3 a", attributes: "" },
    FunctionDesc { name: "compatible_isnan", return_type: "bool4", params: "float4 a", attributes: "" },
    FunctionDesc { name: "compatible_isinf", return_type: "bool2", params: "float2 a", attributes: "" },
    FunctionDesc { name: "compatible_isinf", return_type: "bool3", params: "float3 a", attributes: "" },
    FunctionDesc { name: "compatible_isinf", return_type: "bool4", params: "float4 a", attributes: "" },
    FunctionDesc { name: "wrap", return_type: "float2", params: "float2 a, float2 b, float2 c", attributes: "" },
    FunctionDesc { name: "wrap", return_type: "float3", params: "float3 a, float3 b, float3 c", attributes: "" },
    FunctionDesc { name: "wrap", return_type: "float4", params: "float4 a, float4 b, float4 c", attributes: "" },
];

/// CPU mirror helpers shared by the shader math in this file.
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn saturate(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn stepf(edge: f32, x: f32) -> f32 { if x < edge { 0.0 } else { 1.0 } }
pub fn smoothstepf(e0: f32, e1: f32, x: f32) -> f32 {
    let t = saturate((x - e0) / (e1 - e0));
    t * t * (3.0 - 2.0 * t)
}
pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
pub fn dot3(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn length3(a: Vec3) -> f32 { dot3(a, a).sqrt() }
pub fn normalize3(a: Vec3) -> Vec3 {
    let l = length3(a);
    if l == 0.0 { [0.0; 3] } else { [a[0]/l, a[1]/l, a[2]/l] }
}
pub fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn mix3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}
pub fn mix4(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t), mixf(a[3],b[3],t)]
}
/// Look up a declared function descriptor by name.
pub fn function_named(name: &str) -> Option<&'static FunctionDesc> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
/// Whether the embedded source declares the given stage attribute.
pub fn has_stage(stage: &str) -> bool { STAGES.contains(&stage) }

pub fn safe_normalize3(a: Vec3) -> Vec3 { normalize3(a) }
pub fn safe_length3(a: Vec3) -> f32 { length3(a) }
pub fn normalize_or_zero2(a: Vec2) -> Vec2 {
    let l = (a[0]*a[0] + a[1]*a[1]).sqrt();
    if l == 0.0 { [0.0; 2] } else { [a[0]/l, a[1]/l] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_source_present() {
        assert!(!SHADER_SOURCE.trim().is_empty());
        assert!(ORIGINAL_LINES > 0);
    }

    #[test]
    fn cpu_helpers_behave() {
        assert_eq!(clampf(2.0, 0.0, 1.0), 1.0);
        assert_eq!(mixf(0.0, 10.0, 0.25), 2.5);
        assert_eq!(stepf(0.5, 0.5), 1.0);
        assert!((smoothstepf(0.0, 1.0, 0.5) - 0.5).abs() < 1e-6);
        assert!((length3([3.0, 4.0, 0.0]) - 5.0).abs() < 1e-6);
        assert_eq!(cross3([1.0,0.0,0.0],[0.0,1.0,0.0]), [0.0,0.0,1.0]);
    }

    #[test]
    fn descriptors_consistent() {
        for f in FUNCTIONS {
            assert!(!f.name.is_empty());
            assert!(function_named(f.name).is_some());
        }
        for s in STAGES {
            assert!(has_stage(s));
        }
    }
}
