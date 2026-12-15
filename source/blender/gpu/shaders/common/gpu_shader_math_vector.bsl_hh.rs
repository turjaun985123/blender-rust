//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_math_vector.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_math_vector.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 223;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"
#include "gpu_shader_math_constants.bsl.hh"

template<typename VecT, typename FacT> VecT endvalue_preserving_mix(VecT a, VecT b, FacT t)
{
  return (FacT(1.0f) - t) * a + t * b;
}
template float2 endvalue_preserving_mix<float2, float>(float2, float2, float);
template float3 endvalue_preserving_mix<float3, float>(float3, float3, float);
template float4 endvalue_preserving_mix<float4, float>(float4, float4, float);
template float2 endvalue_preserving_mix<float2, float2>(float2, float2, float2);
template float3 endvalue_preserving_mix<float3, float3>(float3, float3, float3);
template float4 endvalue_preserving_mix<float4, float4>(float4, float4, float4);

template<typename VecT> VecT ceil_to_multiple(VecT a, VecT b)
{
  return ((a + b - VecT(1)) / b) * b;
}
template int2 ceil_to_multiple<int2>(int2, int2);
template int3 ceil_to_multiple<int3>(int3, int3);
template int4 ceil_to_multiple<int4>(int4, int4);
template uint2 ceil_to_multiple<uint2>(uint2, uint2);
template uint3 ceil_to_multiple<uint3>(uint3, uint3);
template uint4 ceil_to_multiple<uint4>(uint4, uint4);

template<typename VecT> VecT divide_ceil(VecT a, VecT b)
{
  return (a + b - VecT(1)) / b;
}
template int2 divide_ceil<int2>(int2, int2);
template int3 divide_ceil<int3>(int3, int3);
template int4 divide_ceil<int4>(int4, int4);
template uint2 divide_ceil<uint2>(uint2, uint2);
template uint3 divide_ceil<uint3>(uint3, uint3);
template uint4 divide_ceil<uint4>(uint4, uint4);

template<typename VecT> void min_max(VecT vector, VecT &min_v, VecT &max_v)
{
  min_v = min(vector, min_v);
  max_v = max(vector, max_v);
}
template void min_max<float2>(float2, float2 &, float2 &);
template void min_max<float3>(float3, float3 &, float3 &);
template void min_max<float4>(float4, float4 &, float4 &);

template<typename VecT> float length_manhattan(VecT a)
{
  return dot(abs(a), VecT(1));
}
template float length_manhattan<float2>(float2);
template float length_manhattan<float3>(float3);
template float length_manhattan<float4>(float4);

template<typename VecT> float length_squared(VecT a)
{
  return dot(a, a);
}
template float length_squared<float2>(float2);
template float length_squared<float3>(float3);
template float length_squared<float4>(float4);

template<typename VecT> float distance_manhattan(VecT a, VecT b)
{
  return length_manhattan(a - b);
}
template float distance_manhattan<float2>(float2, float2);
template float distance_manhattan<float3>(float3, float3);
template float distance_manhattan<float4>(float4, float4);

template<typename VecT> float distance_squared(VecT a, VecT b)
{
  return length_squared(a - b);
}
template float distance_squared<float2>(float2, float2);
template float distance_squared<float3>(float3, float3);
template float distance_squared<float4>(float4, float4);

template<typename VecT> float angle_normalized(VecT v1, VecT v2)
{

  v1 = normalize(v1);
  v2 = normalize(v2);

  if (dot(v1, v2) >= 0.0f) {
    return 2.0f * asin(clamp(length(v2 - v1) / 2.0f, -1.0f, 1.0f));
  }

  const VecT v2_n = -v2;
  return M_PI - 2.0f * asin(clamp(length(v2_n - v1) / 2.0f, -1.0f, 1.0f));
}
template float angle_normalized<float2>(float2, float2);
template float angle_normalized<float3>(float3, float3);
template float angle_normalized<float4>(float4, float4);

template<typename VecT> VecT normalize_and_get_length(VecT vector, float &out_length)
{
  out_length = length_squared(vector);
  constexpr float threshold = 1e-35f;
  if (out_length > threshold) {
    out_length = sqrt(out_length);
    return vector / out_length;
  }

  out_length = 0.0f;
  return VecT(0.0f);
}
template float2 normalize_and_get_length<float2>(float2, float &);
template float3 normalize_and_get_length<float3>(float3, float &);
template float4 normalize_and_get_length<float4>(float4, float &);

template<typename VecT> VecT interpolate(VecT a, VecT b, float t)
{
  return mix(a, b, t);
}
template float2 interpolate<float2>(float2, float2, float);
template float3 interpolate<float3>(float3, float3, float);
template float4 interpolate<float4>(float4, float4, float);

template<typename VecT> VecT midpoint(VecT a, VecT b)
{
  return (a + b) * 0.5f;
}
template float2 midpoint<float2>(float2, float2);
template float3 midpoint<float3>(float3, float3);
template float4 midpoint<float4>(float4, float4);

int dominant_axis(float3 a)
{
  float3 b = abs(a);
  return ((b.x > b.y) ? ((b.x > b.z) ? 0 : 2) : ((b.y > b.z) ? 1 : 2));
}

template<typename VecT> VecT orthogonal(VecT v)
{
  return VecT(-v.y, v.x);
}
template int2 orthogonal<int2>(int2);
template float2 orthogonal<float2>(float2);

template<> float3 orthogonal<float3>(float3 v)
{
  switch (dominant_axis(v)) {
    default:
    case 0:
      return float3(-v.y - v.z, v.x, v.x);
    case 1:
      return float3(v.y, -v.x - v.z, v.y);
    case 2:
      return float3(v.z, v.z, -v.x - v.y);
  }
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
    "gpu_shader_math_constants.bsl.hh",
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
    FunctionDesc { name: "endvalue_preserving_mix", return_type: "VecT", params: "VecT a, VecT b, FacT t", attributes: "" },
    FunctionDesc { name: "ceil_to_multiple", return_type: "VecT", params: "VecT a, VecT b", attributes: "" },
    FunctionDesc { name: "divide_ceil", return_type: "VecT", params: "VecT a, VecT b", attributes: "" },
    FunctionDesc { name: "min_max", return_type: "void", params: "VecT vector, VecT &min_v, VecT &max_v", attributes: "" },
    FunctionDesc { name: "length_manhattan", return_type: "float", params: "VecT a", attributes: "" },
    FunctionDesc { name: "length_squared", return_type: "float", params: "VecT a", attributes: "" },
    FunctionDesc { name: "distance_manhattan", return_type: "float", params: "VecT a, VecT b", attributes: "" },
    FunctionDesc { name: "distance_squared", return_type: "float", params: "VecT a, VecT b", attributes: "" },
    FunctionDesc { name: "angle_normalized", return_type: "float", params: "VecT v1, VecT v2", attributes: "" },
    FunctionDesc { name: "normalize_and_get_length", return_type: "VecT", params: "VecT vector, float &out_length", attributes: "" },
    FunctionDesc { name: "interpolate", return_type: "VecT", params: "VecT a, VecT b, float t", attributes: "" },
    FunctionDesc { name: "midpoint", return_type: "VecT", params: "VecT a, VecT b", attributes: "" },
    FunctionDesc { name: "dominant_axis", return_type: "int", params: "float3 a", attributes: "" },
    FunctionDesc { name: "orthogonal", return_type: "VecT", params: "VecT v", attributes: "" },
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

pub fn dot2(a: Vec2, b: Vec2) -> f32 { a[0]*b[0] + a[1]*b[1] }
pub fn dot4(a: Vec4, b: Vec4) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] + a[3]*b[3] }
pub fn length2(a: Vec2) -> f32 { dot2(a, a).sqrt() }
pub fn normalize2(a: Vec2) -> Vec2 {
    let l = length2(a);
    if l == 0.0 { [0.0; 2] } else { [a[0]/l, a[1]/l] }
}
pub fn reflect3(i: Vec3, n: Vec3) -> Vec3 {
    let d = 2.0 * dot3(n, i);
    [i[0] - d*n[0], i[1] - d*n[1], i[2] - d*n[2]]
}
pub fn distance3(a: Vec3, b: Vec3) -> f32 {
    length3([a[0]-b[0], a[1]-b[1], a[2]-b[2]])
}
pub fn length_manhattan3(a: Vec3) -> f32 { a[0].abs() + a[1].abs() + a[2].abs() }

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
