//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_math_vector_compare.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_math_vector_compare.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 78;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

template<typename VecT> bool is_zero(VecT vec)
{
  return all(equal(vec, VecT(0.0f)));
}
template bool is_zero<float2>(float2);
template bool is_zero<float3>(float3);
template bool is_zero<float4>(float4);

template<typename VecT> bool is_any_zero(VecT vec)
{
  return any(equal(vec, VecT(0.0f)));
}
template bool is_any_zero<float2>(float2);
template bool is_any_zero<float3>(float3);
template bool is_any_zero<float4>(float4);

template<typename VecT> bool is_equal(VecT a, VecT b, float epsilon)
{
  return all(lessThanEqual(abs(a - b), VecT(epsilon)));
}
template bool is_equal<float2>(float2, float2, float);
template bool is_equal<float3>(float3, float3, float);
template bool is_equal<float4>(float4, float4, float);

template<typename VecT, int dim>
bool almost_equal_relative(VecT a, VecT b, const float epsilon_factor)
{
  for (int i = 0; i < dim; i++) {
    if (abs(a[i] - b[i]) > epsilon_factor * abs(a[i])) {
      return false;
    }
  }
  return true;
}
template bool almost_equal_relative<float2, 2>(float2 a, float2 b, const float epsilon_factor);
template bool almost_equal_relative<float3, 3>(float3 a, float3 b, const float epsilon_factor);
template bool almost_equal_relative<float4, 4>(float4 a, float4 b, const float epsilon_factor);

template<typename VecT> bool is_unit_scale(VecT v)
{
  constexpr float assert_unit_epsilon = 0.0002f;
  float test_unit = dot(v, v);
  return (!(abs(test_unit - 1.0f) >= assert_unit_epsilon) ||
          !(abs(test_unit) >= assert_unit_epsilon));
}
template bool is_unit_scale<float2>(float2);
template bool is_unit_scale<float3>(float3);
template bool is_unit_scale<float4>(float4);
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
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
    FunctionDesc { name: "is_zero", return_type: "bool", params: "VecT vec", attributes: "" },
    FunctionDesc { name: "is_any_zero", return_type: "bool", params: "VecT vec", attributes: "" },
    FunctionDesc { name: "is_equal", return_type: "bool", params: "VecT a, VecT b, float epsilon", attributes: "" },
    FunctionDesc { name: "almost_equal_relative", return_type: "bool", params: "VecT a, VecT b, const float epsilon_factor", attributes: "" },
    FunctionDesc { name: "is_unit_scale", return_type: "bool", params: "VecT v", attributes: "" },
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

pub fn is_zero3(a: Vec3) -> bool { a == [0.0; 3] }
pub fn equal3(a: Vec3, b: Vec3, eps: f32) -> bool {
    (a[0]-b[0]).abs() <= eps && (a[1]-b[1]).abs() <= eps && (a[2]-b[2]).abs() <= eps
}
pub fn all_less_than3(a: Vec3, b: Vec3) -> bool { a[0] < b[0] && a[1] < b[1] && a[2] < b[2] }
pub fn any_less_than3(a: Vec3, b: Vec3) -> bool { a[0] < b[0] || a[1] < b[1] || a[2] < b[2] }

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
