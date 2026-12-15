//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_math_rotation_conversion.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_math_rotation_conversion.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 394;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_math_axis_angle.bsl.hh"
#include "gpu_shader_math_euler.bsl.hh"
#include "gpu_shader_math_matrix_conversion.bsl.hh"
#include "gpu_shader_math_matrix_normalize.bsl.hh"
#include "gpu_shader_math_quaternion.bsl.hh"
#include "gpu_shader_math_vector.bsl.hh"
#include "gpu_shader_math_vector_compare.bsl.hh"

namespace detail {

Quaternion normalized_to_quat_fast(float3x3 mat)
{

  Quaternion q;

  if (mat[2][2] < 0.0f) {
    if (mat[0][0] > mat[1][1]) {
      float trace = 1.0f + mat[0][0] - mat[1][1] - mat[2][2];
      float s = 2.0f * sqrt(trace);
      if (mat[1][2] < mat[2][1]) {

        s = -s;
      }
      q.y = 0.25f * s;
      s = 1.0f / s;
      q.x = (mat[1][2] - mat[2][1]) * s;
      q.z = (mat[0][1] + mat[1][0]) * s;
      q.w = (mat[2][0] + mat[0][2]) * s;
      if ((trace == 1.0f) && (q.x == 0.0f && q.z == 0.0f && q.w == 0.0f)) {

        q.y = 1.0f;
      }
    }
    else {
      float trace = 1.0f - mat[0][0] + mat[1][1] - mat[2][2];
      float s = 2.0f * sqrt(trace);
      if (mat[2][0] < mat[0][2]) {

        s = -s;
      }
      q.z = 0.25f * s;
      s = 1.0f / s;
      q.x = (mat[2][0] - mat[0][2]) * s;
      q.y = (mat[0][1] + mat[1][0]) * s;
      q.w = (mat[1][2] + mat[2][1]) * s;
      if ((trace == 1.0f) && (q.x == 0.0f && q.y == 0.0f && q.w == 0.0f)) {

        q.z = 1.0f;
      }
    }
  }
  else {
    if (mat[0][0] < -mat[1][1]) {
      float trace = 1.0f - mat[0][0] - mat[1][1] + mat[2][2];
      float s = 2.0f * sqrt(trace);
      if (mat[0][1] < mat[1][0]) {

        s = -s;
      }
      q.w = 0.25f * s;
      s = 1.0f / s;
      q.x = (mat[0][1] - mat[1][0]) * s;
      q.y = (mat[2][0] + mat[0][2]) * s;
      q.z = (mat[1][2] + mat[2][1]) * s;
      if ((trace == 1.0f) && (q.x == 0.0f && q.y == 0.0f && q.z == 0.0f)) {

        q.w = 1.0f;
      }
    }
    else {

      float trace = 1.0f + mat[0][0] + mat[1][1] + mat[2][2];
      float s = 2.0f * sqrt(trace);
      q.x = 0.25f * s;
      s = 1.0f / s;
      q.y = (mat[1][2] - mat[2][1]) * s;
      q.z = (mat[2][0] - mat[0][2]) * s;
      q.w = (mat[0][1] - mat[1][0]) * s;
      if ((trace == 1.0f) && (q.y == 0.0f && q.z == 0.0f && q.w == 0.0f)) {

        q.x = 1.0f;
      }
    }
  }
  return q;
}

Quaternion normalized_to_quat_with_checks(float3x3 mat)
{
  float det = determinant(mat);
  if (isinf(det) || isnan(det)) {
    return Quaternion::identity();
  }
  if (det < 0.0f) {
    return normalized_to_quat_fast(-mat);
  }
  return normalized_to_quat_fast(mat);
}

void normalized_to_eul2(float3x3 mat, EulerXYZ &eul1, EulerXYZ &eul2)
{
  float cy = hypot(mat[0][0], mat[0][1]);
  if (cy > 16.0f * FLT_EPSILON) {
    eul1.x = atan(mat[1][2], mat[2][2]);
    eul1.y = atan(-mat[0][2], cy);
    eul1.z = atan(mat[0][1], mat[0][0]);

    eul2.x = atan(-mat[1][2], -mat[2][2]);
    eul2.y = atan(-mat[0][2], -cy);
    eul2.z = atan(-mat[0][1], -mat[0][0]);
  }
  else {
    eul1.x = atan(-mat[2][1], mat[1][1]);
    eul1.y = atan(-mat[0][2], cy);
    eul1.z = 0.0f;

    eul2 = eul1;
  }
}

}

Quaternion to_quaternion(EulerXYZ eul)
{
  float ti = eul.x * 0.5f;
  float tj = eul.y * 0.5f;
  float th = eul.z * 0.5f;
  float ci = cos(ti);
  float cj = cos(tj);
  float ch = cos(th);
  float si = sin(ti);
  float sj = sin(tj);
  float sh = sin(th);
  float cc = ci * ch;
  float cs = ci * sh;
  float sc = si * ch;
  float ss = si * sh;

  Quaternion quat;
  quat.x = cj * cc + sj * ss;
  quat.y = cj * sc - sj * cs;
  quat.z = cj * ss + sj * cc;
  quat.w = cj * cs - sj * sc;
  return quat;
}

Quaternion to_quaternion(float3x3 mat)
{
  return detail::normalized_to_quat_with_checks(normalize(mat));
}

Quaternion to_quaternion(float3x3 mat, const bool normalized)
{
  if (!normalized) {
    mat = normalize(mat);
  }
  return to_quaternion(mat);
}

Quaternion to_quaternion(float4x4 mat)
{
  return to_quaternion(to_float3x3(mat));
}

Quaternion to_quaternion(float4x4 mat, const bool normalized)
{
  return to_quaternion(to_float3x3(mat), normalized);
}

Quaternion to_quaternion(AxisAngle axis_angle)
{
  float angle_cos = cos(axis_angle.angle);

  float sine = sqrt(0.5f - angle_cos * 0.5f);
  float cosine = sqrt(0.5f + angle_cos * 0.5f);

  float angle_sin = sin(axis_angle.angle);
  if (angle_sin < 0.0f) {
    sine = -sine;
  }

  Quaternion quat;
  quat.x = cosine;
  quat.y = axis_angle.axis.x * sine;
  quat.z = axis_angle.axis.y * sine;
  quat.w = axis_angle.axis.z * sine;
  return quat;
}

Quaternion to_quaternion(float3 axis, float angle)
{
  if (is_zero(axis)) {
    return Quaternion::identity();
  }
  AxisAngle aa;
  aa.axis = normalize(axis);
  aa.angle = angle;
  return to_quaternion(aa);
}

EulerXYZ to_euler(float3x3 mat, const bool normalized)
{
  if (!normalized) {
    mat = normalize(mat);
  }
  EulerXYZ eul1, eul2;
  detail::normalized_to_eul2(mat, eul1, eul2);

  return (length_manhattan(eul1.as_float3()) > length_manhattan(eul2.as_float3())) ? eul2 : eul1;
}

EulerXYZ to_euler(float3x3 mat)
{
  return to_euler(mat, true);
}

EulerXYZ to_euler(float4x4 mat, const bool normalized)
{
  return to_euler(to_float3x3(mat), normalized);
}

EulerXYZ to_euler(float4x4 mat)
{
  return to_euler(to_float3x3(mat));
}

AxisAngle to_axis_angle(Quaternion quat)
{

  float ha = acos(quat.x);
  float si = sin(ha);

  float angle = ha * 2;

  if (abs(si) < 0.0005f) {
    si = 1.0f;
  }

  float3 axis = float3(quat.y, quat.z, quat.w) / si;
  if (is_zero(axis)) {
    axis[1] = 1.0f;
  }
  return {axis, angle};
}

AxisAngle to_axis_angle(EulerXYZ eul)
{

  return to_axis_angle(to_quaternion(eul));
}

void to_rot_scale(float3x3 mat, EulerXYZ &r_rotation, float3 &r_scale)
{
  r_scale = to_scale(mat);
  r_rotation = to_euler(mat, true);
}

void to_rot_scale(float3x3 mat,
                  EulerXYZ &r_rotation,
                  float3 &r_scale,
                  const bool allow_negative_scale)
{
  float3x3 normalized_mat = normalize_and_get_size(mat, r_scale);
  if (allow_negative_scale) {
    if (is_negative(normalized_mat)) {
      normalized_mat = -normalized_mat;
      r_scale = -r_scale;
    }
  }
  r_rotation = to_euler(normalized_mat, true);
}
void to_rot_scale(float3x3 mat, Quaternion &r_rotation, float3 &r_scale)
{
  r_scale = to_scale(mat);
  r_rotation = to_quaternion(mat, true);
}
void to_rot_scale(float3x3 mat,
                  Quaternion &r_rotation,
                  float3 &r_scale,
                  const bool allow_negative_scale)
{
  float3x3 normalized_mat = normalize_and_get_size(mat, r_scale);
  if (allow_negative_scale) {
    if (is_negative(normalized_mat)) {
      normalized_mat = -normalized_mat;
      r_scale = -r_scale;
    }
  }
  r_rotation = to_quaternion(normalized_mat, true);
}

void to_loc_rot_scale(float4x4 mat, float3 &r_location, EulerXYZ &r_rotation, float3 &r_scale)
{
  r_location = mat[3].xyz;
  to_rot_scale(to_float3x3(mat), r_rotation, r_scale);
}
void to_loc_rot_scale(float4x4 mat,
                      float3 &r_location,
                      EulerXYZ &r_rotation,
                      float3 &r_scale,
                      const bool allow_negative_scale)
{
  r_location = mat[3].xyz;
  to_rot_scale(to_float3x3(mat), r_rotation, r_scale, allow_negative_scale);
}
void to_loc_rot_scale(float4x4 mat, float3 &r_location, Quaternion &r_rotation, float3 &r_scale)
{
  r_location = mat[3].xyz;
  to_rot_scale(to_float3x3(mat), r_rotation, r_scale);
}
void to_loc_rot_scale(float4x4 mat,
                      float3 &r_location,
                      Quaternion &r_rotation,
                      float3 &r_scale,
                      const bool allow_negative_scale)
{
  r_location = mat[3].xyz;
  to_rot_scale(to_float3x3(mat), r_rotation, r_scale, allow_negative_scale);
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_math_axis_angle.bsl.hh",
    "gpu_shader_math_euler.bsl.hh",
    "gpu_shader_math_matrix_conversion.bsl.hh",
    "gpu_shader_math_matrix_normalize.bsl.hh",
    "gpu_shader_math_quaternion.bsl.hh",
    "gpu_shader_math_vector.bsl.hh",
    "gpu_shader_math_vector_compare.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[
    "detail",
];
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
    FunctionDesc { name: "normalized_to_quat_fast", return_type: "Quaternion", params: "float3x3 mat", attributes: "" },
    FunctionDesc { name: "normalized_to_quat_with_checks", return_type: "Quaternion", params: "float3x3 mat", attributes: "" },
    FunctionDesc { name: "normalized_to_eul2", return_type: "void", params: "float3x3 mat, EulerXYZ &eul1, EulerXYZ &eul2", attributes: "" },
    FunctionDesc { name: "to_quaternion", return_type: "Quaternion", params: "EulerXYZ eul", attributes: "" },
    FunctionDesc { name: "to_quaternion", return_type: "Quaternion", params: "float3x3 mat", attributes: "" },
    FunctionDesc { name: "to_quaternion", return_type: "Quaternion", params: "float3x3 mat, const bool normalized", attributes: "" },
    FunctionDesc { name: "to_quaternion", return_type: "Quaternion", params: "float4x4 mat", attributes: "" },
    FunctionDesc { name: "to_quaternion", return_type: "Quaternion", params: "float4x4 mat, const bool normalized", attributes: "" },
    FunctionDesc { name: "to_quaternion", return_type: "Quaternion", params: "AxisAngle axis_angle", attributes: "" },
    FunctionDesc { name: "to_quaternion", return_type: "Quaternion", params: "float3 axis, float angle", attributes: "" },
    FunctionDesc { name: "to_euler", return_type: "EulerXYZ", params: "float3x3 mat, const bool normalized", attributes: "" },
    FunctionDesc { name: "to_euler", return_type: "EulerXYZ", params: "float3x3 mat", attributes: "" },
    FunctionDesc { name: "to_euler", return_type: "EulerXYZ", params: "float4x4 mat, const bool normalized", attributes: "" },
    FunctionDesc { name: "to_euler", return_type: "EulerXYZ", params: "float4x4 mat", attributes: "" },
    FunctionDesc { name: "to_axis_angle", return_type: "AxisAngle", params: "Quaternion quat", attributes: "" },
    FunctionDesc { name: "to_axis_angle", return_type: "AxisAngle", params: "EulerXYZ eul", attributes: "" },
    FunctionDesc { name: "to_rot_scale", return_type: "void", params: "float3x3 mat, EulerXYZ &r_rotation, float3 &r_scale", attributes: "" },
    FunctionDesc { name: "to_rot_scale", return_type: "void", params: "float3x3 mat, EulerXYZ &r_rotation, float3 &r_scale, const bool allow_negative_scale", attributes: "" },
    FunctionDesc { name: "to_rot_scale", return_type: "void", params: "float3x3 mat, Quaternion &r_rotation, float3 &r_scale", attributes: "" },
    FunctionDesc { name: "to_rot_scale", return_type: "void", params: "float3x3 mat, Quaternion &r_rotation, float3 &r_scale, const bool allow_negative_scale", attributes: "" },
    FunctionDesc { name: "to_loc_rot_scale", return_type: "void", params: "float4x4 mat, float3 &r_location, EulerXYZ &r_rotation, float3 &r_scale", attributes: "" },
    FunctionDesc { name: "to_loc_rot_scale", return_type: "void", params: "float4x4 mat, float3 &r_location, EulerXYZ &r_rotation, float3 &r_scale, const bool allow_negative_scale", attributes: "" },
    FunctionDesc { name: "to_loc_rot_scale", return_type: "void", params: "float4x4 mat, float3 &r_location, Quaternion &r_rotation, float3 &r_scale", attributes: "" },
    FunctionDesc { name: "to_loc_rot_scale", return_type: "void", params: "float4x4 mat, float3 &r_location, Quaternion &r_rotation, float3 &r_scale, const bool allow_negative_scale", attributes: "" },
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
