//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_math_rotation.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_math_rotation.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 160;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_math_axis_angle.bsl.hh"
#include "gpu_shader_math_euler.bsl.hh"
#include "gpu_shader_math_matrix_construct.bsl.hh"
#include "gpu_shader_math_quaternion.bsl.hh"

float2 interpolate_dot_slerp(float t, float cosom)
{
  float2 w = float2(1.0f - t, t);

  constexpr float eps = 1e-4f;
  if (abs(cosom) < 1.0f - eps) {
    float omega = acos(cosom);
    w = sin(w * omega) / sin(omega);
  }
  return w;
}

Quaternion interpolate(Quaternion a, Quaternion b, float t)
{
  float4 quat = a.as_float4();
  float cosom = dot(a.as_float4(), b.as_float4());

  if (cosom < 0.0f) {
    cosom = -cosom;
    quat = -quat;
  }
  float2 w = interpolate_dot_slerp(t, cosom);
  quat = w.x * quat + w.y * b.as_float4();
  return Quaternion::from_float4(quat);
}

float3 spherical_interpolate(float3 a, float3 b, float t)
{
  float cosom = dot(a, b);
  float2 w = interpolate_dot_slerp(t, cosom);
  return w.x * a + w.y * b;
}

float3x3 rotate(float3x3 mat, AxisAngle rotation)
{
  float3x3 result;

  if (rotation.axis.x == 1.0f) {
    float angle_cos = cos(rotation.angle);
    float angle_sin = sin(rotation.angle);
    for (int c = 0; c < 3; c++) {
      result[0][c] = mat[0][c];
      result[1][c] = angle_cos * mat[1][c] + angle_sin * mat[2][c];
      result[2][c] = -angle_sin * mat[1][c] + angle_cos * mat[2][c];
    }
  }
  else if (rotation.axis.y == 1.0f) {
    float angle_cos = cos(rotation.angle);
    float angle_sin = sin(rotation.angle);
    for (int c = 0; c < 3; c++) {
      result[0][c] = angle_cos * mat[0][c] - angle_sin * mat[2][c];
      result[1][c] = mat[1][c];
      result[2][c] = angle_sin * mat[0][c] + angle_cos * mat[2][c];
    }
  }
  else if (rotation.axis.z == 1.0f) {
    float angle_cos = cos(rotation.angle);
    float angle_sin = sin(rotation.angle);
    for (int c = 0; c < 3; c++) {
      result[0][c] = angle_cos * mat[0][c] + angle_sin * mat[1][c];
      result[1][c] = -angle_sin * mat[0][c] + angle_cos * mat[1][c];
      result[2][c] = mat[2][c];
    }
  }
  else {

    result = mat * from_rotation(rotation);
  }
  return result;
}

float3x3 rotate(float3x3 mat, EulerXYZ rotation)
{
  AxisAngle axis_angle;
  if (rotation.y == 0.0f && rotation.z == 0.0f) {
    axis_angle = AxisAngle{float3(1.0f, 0.0f, 0.0f), rotation.x};
  }
  else if (rotation.x == 0.0f && rotation.z == 0.0f) {
    axis_angle = AxisAngle{float3(0.0f, 1.0f, 0.0f), rotation.y};
  }
  else if (rotation.x == 0.0f && rotation.y == 0.0f) {
    axis_angle = AxisAngle{float3(0.0f, 0.0f, 1.0f), rotation.z};
  }
  else {

    return mat * from_rotation(rotation);
  }
  return rotate(mat, axis_angle);
}

float4x4 rotate(float4x4 mat, AxisAngle rotation)
{
  float4x4 result = to_float4x4(rotate(to_float3x3(mat), rotation));
  result[0][3] = mat[0][3];
  result[1][3] = mat[1][3];
  result[2][3] = mat[2][3];
  result[3][0] = mat[3][0];
  result[3][1] = mat[3][1];
  result[3][2] = mat[3][2];
  result[3][3] = mat[3][3];
  return result;
}

float4x4 rotate(float4x4 mat, EulerXYZ rotation)
{
  float4x4 result = to_float4x4(rotate(to_float3x3(mat), rotation));
  result[0][3] = mat[0][3];
  result[1][3] = mat[1][3];
  result[2][3] = mat[2][3];
  result[3][0] = mat[3][0];
  result[3][1] = mat[3][1];
  result[3][2] = mat[3][2];
  result[3][3] = mat[3][3];
  return result;
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_math_axis_angle.bsl.hh",
    "gpu_shader_math_euler.bsl.hh",
    "gpu_shader_math_matrix_construct.bsl.hh",
    "gpu_shader_math_quaternion.bsl.hh",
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
    FunctionDesc { name: "interpolate_dot_slerp", return_type: "float2", params: "float t, float cosom", attributes: "" },
    FunctionDesc { name: "interpolate", return_type: "Quaternion", params: "Quaternion a, Quaternion b, float t", attributes: "" },
    FunctionDesc { name: "spherical_interpolate", return_type: "float3", params: "float3 a, float3 b, float t", attributes: "" },
    FunctionDesc { name: "rotate", return_type: "float3x3", params: "float3x3 mat, AxisAngle rotation", attributes: "" },
    FunctionDesc { name: "rotate", return_type: "float3x3", params: "float3x3 mat, EulerXYZ rotation", attributes: "" },
    FunctionDesc { name: "rotate", return_type: "float4x4", params: "float4x4 mat, AxisAngle rotation", attributes: "" },
    FunctionDesc { name: "rotate", return_type: "float4x4", params: "float4x4 mat, EulerXYZ rotation", attributes: "" },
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

/// Rodrigues rotation of `v` around unit `axis` by `angle` radians.
pub fn rotate_axis_angle(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let a = normalize3(axis);
    let (s, c) = angle.sin_cos();
    let kxv = cross3(a, v);
    let kdv = dot3(a, v);
    [v[0]*c + kxv[0]*s + a[0]*kdv*(1.0-c),
     v[1]*c + kxv[1]*s + a[1]*kdv*(1.0-c),
     v[2]*c + kxv[2]*s + a[2]*kdv*(1.0-c)]
}
pub fn axis_angle_to_quaternion(axis: Vec3, angle: f32) -> Vec4 {
    let a = normalize3(axis);
    let s = (angle * 0.5).sin();
    [(angle * 0.5).cos(), a[0]*s, a[1]*s, a[2]*s]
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
