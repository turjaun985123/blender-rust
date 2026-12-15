//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_math_matrix_compare.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_math_matrix_compare.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 214;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_math_vector_compare.bsl.hh"

bool is_zero(float3x3 a)
{
  if (is_zero(a[0])) {
    if (is_zero(a[1])) {
      if (is_zero(a[2])) {
        return true;
      }
    }
  }
  return false;
}

bool is_zero(float4x4 a)
{
  if (is_zero(a[0])) {
    if (is_zero(a[1])) {
      if (is_zero(a[2])) {
        if (is_zero(a[3])) {
          return true;
        }
      }
    }
  }
  return false;
}

bool is_negative(float3x3 mat)
{
  return determinant(mat) < 0.0f;
}

bool is_negative(float4x4 mat)
{
  return is_negative(to_float3x3(mat));
}

bool is_equal(float2x2 a, float2x2 b, float epsilon)
{
  if (is_equal(a[0], b[0], epsilon)) {
    if (is_equal(a[1], b[1], epsilon)) {
      return true;
    }
  }
  return false;
}

bool is_equal(float3x3 a, float3x3 b, float epsilon)
{
  if (is_equal(a[0], b[0], epsilon)) {
    if (is_equal(a[1], b[1], epsilon)) {
      if (is_equal(a[2], b[2], epsilon)) {
        return true;
      }
    }
  }
  return false;
}

bool is_equal(float4x4 a, float4x4 b, float epsilon)
{
  if (is_equal(a[0], b[0], epsilon)) {
    if (is_equal(a[1], b[1], epsilon)) {
      if (is_equal(a[2], b[2], epsilon)) {
        if (is_equal(a[3], b[3], epsilon)) {
          return true;
        }
      }
    }
  }
  return false;
}

bool is_orthogonal(float3x3 mat)
{
  if (abs(dot(mat[0], mat[1])) > 1e-5f) {
    return false;
  }
  if (abs(dot(mat[1], mat[2])) > 1e-5f) {
    return false;
  }
  if (abs(dot(mat[2], mat[0])) > 1e-5f) {
    return false;
  }
  return true;
}

bool is_orthogonal(float4x4 mat)
{
  return is_orthogonal(to_float3x3(mat));
}

bool is_orthonormal(float3x3 mat)
{
  if (!is_orthogonal(mat)) {
    return false;
  }
  if (abs(dot(mat[0], mat[0]) - 1.0f) > 1e-5f) {
    return false;
  }
  if (abs(dot(mat[1], mat[1]) - 1.0f) > 1e-5f) {
    return false;
  }
  if (abs(dot(mat[2], mat[2]) - 1.0f) > 1e-5f) {
    return false;
  }
  return true;
}

bool is_orthonormal(float4x4 mat)
{
  return is_orthonormal(to_float3x3(mat));
}

bool is_uniformly_scaled(float3x3 mat)
{
  if (!is_orthogonal(mat)) {
    return false;
  }
  constexpr float eps = 1e-7f;
  float x = dot(mat[0], mat[0]);
  float y = dot(mat[1], mat[1]);
  float z = dot(mat[2], mat[2]);
  return (abs(x - y) < eps) && abs(x - z) < eps;
}

bool is_uniformly_scaled(float4x4 mat)
{
  return is_uniformly_scaled(to_float3x3(mat));
}

bool is_unit_scale(float4x4 m)
{
  if (is_unit_scale(m[0])) {
    if (is_unit_scale(m[1])) {
      if (is_unit_scale(m[2])) {
        if (is_unit_scale(m[3])) {
          return true;
        }
      }
    }
  }
  return false;
}

bool is_unit_scale(float3x3 m)
{
  if (is_unit_scale(m[0])) {
    if (is_unit_scale(m[1])) {
      if (is_unit_scale(m[2])) {
        return true;
      }
    }
  }
  return false;
}

bool is_unit_scale(float2x2 m)
{
  if (is_unit_scale(m[0])) {
    if (is_unit_scale(m[1])) {
      return true;
    }
  }
  return false;
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_math_vector_compare.bsl.hh",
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
    FunctionDesc { name: "is_zero", return_type: "bool", params: "float3x3 a", attributes: "" },
    FunctionDesc { name: "is_zero", return_type: "bool", params: "float4x4 a", attributes: "" },
    FunctionDesc { name: "is_negative", return_type: "bool", params: "float3x3 mat", attributes: "" },
    FunctionDesc { name: "is_negative", return_type: "bool", params: "float4x4 mat", attributes: "" },
    FunctionDesc { name: "is_equal", return_type: "bool", params: "float2x2 a, float2x2 b, float epsilon", attributes: "" },
    FunctionDesc { name: "is_equal", return_type: "bool", params: "float3x3 a, float3x3 b, float epsilon", attributes: "" },
    FunctionDesc { name: "is_equal", return_type: "bool", params: "float4x4 a, float4x4 b, float epsilon", attributes: "" },
    FunctionDesc { name: "is_orthogonal", return_type: "bool", params: "float3x3 mat", attributes: "" },
    FunctionDesc { name: "is_orthogonal", return_type: "bool", params: "float4x4 mat", attributes: "" },
    FunctionDesc { name: "is_orthonormal", return_type: "bool", params: "float3x3 mat", attributes: "" },
    FunctionDesc { name: "is_orthonormal", return_type: "bool", params: "float4x4 mat", attributes: "" },
    FunctionDesc { name: "is_uniformly_scaled", return_type: "bool", params: "float3x3 mat", attributes: "" },
    FunctionDesc { name: "is_uniformly_scaled", return_type: "bool", params: "float4x4 mat", attributes: "" },
    FunctionDesc { name: "is_unit_scale", return_type: "bool", params: "float4x4 m", attributes: "" },
    FunctionDesc { name: "is_unit_scale", return_type: "bool", params: "float3x3 m", attributes: "" },
    FunctionDesc { name: "is_unit_scale", return_type: "bool", params: "float2x2 m", attributes: "" },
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

pub type Mat3 = [Vec3; 3];
pub type Mat4 = [Vec4; 4];
pub const IDENTITY4: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
/// Column-major transpose, matching shader matrix layout.
pub fn transpose4(m: Mat4) -> Mat4 {
    let mut r = [[0.0; 4]; 4];
    for c in 0..4 { for row in 0..4 { r[c][row] = m[row][c]; } }
    r
}
pub fn mul_mat4_vec4(m: Mat4, v: Vec4) -> Vec4 {
    let mut r = [0.0; 4];
    for c in 0..4 { for row in 0..4 { r[row] += m[c][row] * v[c]; } }
    r
}
pub fn mul_mat4(a: Mat4, b: Mat4) -> Mat4 {
    [mul_mat4_vec4(a, b[0]), mul_mat4_vec4(a, b[1]), mul_mat4_vec4(a, b[2]), mul_mat4_vec4(a, b[3])]
}
pub fn determinant3(m: Mat3) -> f32 {
    dot3(m[0], cross3(m[1], m[2]))
}
pub fn transform_point(m: Mat4, p: Vec3) -> Vec3 {
    let r = mul_mat4_vec4(m, [p[0], p[1], p[2], 1.0]);
    if r[3] != 0.0 { [r[0]/r[3], r[1]/r[3], r[2]/r[3]] } else { [r[0], r[1], r[2]] }
}
pub fn transform_direction(m: Mat4, d: Vec3) -> Vec3 {
    let r = mul_mat4_vec4(m, [d[0], d[1], d[2], 0.0]);
    [r[0], r[1], r[2]]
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
