//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_math_matrix_construct.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_math_matrix_construct.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 368;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_math_angle.bsl.hh"
#include "gpu_shader_math_axis_angle.bsl.hh"
#include "gpu_shader_math_base.bsl.hh"
#include "gpu_shader_math_euler.bsl.hh"
#include "gpu_shader_math_quaternion.bsl.hh"

float2x2 mat2x2_diagonal(float v)
{
  return float2x2(float2(v, 0.0f), float2(0.0f, v));
}
float3x3 mat3x3_diagonal(float v)
{
  return float3x3(float3(v, 0.0f, 0.0f), float3(0.0f, v, 0.0f), float3(0.0f, 0.0f, v));
}
float4x4 mat4x4_diagonal(float v)
{
  return float4x4(float4(v, 0.0f, 0.0f, 0.0f),
                  float4(0.0f, v, 0.0f, 0.0f),
                  float4(0.0f, 0.0f, v, 0.0f),
                  float4(0.0f, 0.0f, 0.0f, v));
}

float2x2 mat2x2_all(float v)
{
  return float2x2(float2(v), float2(v));
}
float3x3 mat3x3_all(float v)
{
  return float3x3(float3(v), float3(v), float3(v));
}
float4x4 mat4x4_all(float v)
{
  return float4x4(float4(v), float4(v), float4(v), float4(v));
}

float2x2 mat2x2_zero()
{
  return mat2x2_all(0.0f);
}
float3x3 mat3x3_zero()
{
  return mat3x3_all(0.0f);
}
float4x4 mat4x4_zero()
{
  return mat4x4_all(0.0f);
}

float2x2 mat2x2_identity()
{
  return mat2x2_diagonal(1.0f);
}
float3x3 mat3x3_identity()
{
  return mat3x3_diagonal(1.0f);
}
float4x4 mat4x4_identity()
{
  return mat4x4_diagonal(1.0f);
}

float4x4 from_location(float3 location)
{
  float4x4 ret = float4x4(1.0f);
  ret[3].xyz = location;
  return ret;
}

float2x2 from_scale(float2 scale)
{
  float2x2 ret = float2x2(0.0f);
  ret[0][0] = scale[0];
  ret[1][1] = scale[1];
  return ret;
}

float3x3 from_scale(float3 scale)
{
  float3x3 ret = float3x3(0.0f);
  ret[0][0] = scale[0];
  ret[1][1] = scale[1];
  ret[2][2] = scale[2];
  return ret;
}

float4x4 from_scale(float4 scale)
{
  float4x4 ret = float4x4(0.0f);
  ret[0][0] = scale[0];
  ret[1][1] = scale[1];
  ret[2][2] = scale[2];
  ret[3][3] = scale[3];
  return ret;
}

float2x2 from_rotation(AngleRadian rotation)
{
  float c = cos(rotation.angle);
  float s = sin(rotation.angle);
  return float2x2(c, -s, s, c);
}

float3x3 from_rotation(EulerXYZ rotation)
{
  float ci = cos(rotation.x);
  float cj = cos(rotation.y);
  float ch = cos(rotation.z);
  float si = sin(rotation.x);
  float sj = sin(rotation.y);
  float sh = sin(rotation.z);
  float cc = ci * ch;
  float cs = ci * sh;
  float sc = si * ch;
  float ss = si * sh;

  float3x3 mat;
  mat[0][0] = cj * ch;
  mat[1][0] = sj * sc - cs;
  mat[2][0] = sj * cc + ss;

  mat[0][1] = cj * sh;
  mat[1][1] = sj * ss + cc;
  mat[2][1] = sj * cs - sc;

  mat[0][2] = -sj;
  mat[1][2] = cj * si;
  mat[2][2] = cj * ci;
  return mat;
}

float3x3 from_rotation(Quaternion rotation)
{

  float q0 = M_SQRT2 * float(rotation.x);
  float q1 = M_SQRT2 * float(rotation.y);
  float q2 = M_SQRT2 * float(rotation.z);
  float q3 = M_SQRT2 * float(rotation.w);

  float qda = q0 * q1;
  float qdb = q0 * q2;
  float qdc = q0 * q3;
  float qaa = q1 * q1;
  float qab = q1 * q2;
  float qac = q1 * q3;
  float qbb = q2 * q2;
  float qbc = q2 * q3;
  float qcc = q3 * q3;

  float3x3 mat;
  mat[0][0] = float(1.0f - qbb - qcc);
  mat[0][1] = float(qdc + qab);
  mat[0][2] = float(-qdb + qac);

  mat[1][0] = float(-qdc + qab);
  mat[1][1] = float(1.0f - qaa - qcc);
  mat[1][2] = float(qda + qbc);

  mat[2][0] = float(qdb + qac);
  mat[2][1] = float(-qda + qbc);
  mat[2][2] = float(1.0f - qaa - qbb);
  return mat;
}

float3x3 from_rotation(AxisAngle rotation)
{
  float angle_sin = sin(rotation.angle);
  float angle_cos = cos(rotation.angle);
  float3 axis = rotation.axis;

  float ico = (float(1) - angle_cos);
  float3 nsi = axis * angle_sin;

  float3 n012 = (axis * axis) * ico;
  float n_01 = (axis[0] * axis[1]) * ico;
  float n_02 = (axis[0] * axis[2]) * ico;
  float n_12 = (axis[1] * axis[2]) * ico;

  float3x3 mat = from_scale(n012 + angle_cos);
  mat[0][1] = n_01 + nsi[2];
  mat[0][2] = n_02 - nsi[1];
  mat[1][0] = n_01 - nsi[2];
  mat[1][2] = n_12 + nsi[0];
  mat[2][0] = n_02 + nsi[1];
  mat[2][1] = n_12 - nsi[0];
  return mat;
}

float3x3 from_rot_scale(EulerXYZ rotation, float3 scale)
{
  return from_rotation(rotation) * from_scale(scale);
}

float3x3 from_rot_scale(Quaternion rotation, float3 scale)
{
  return from_rotation(rotation) * from_scale(scale);
}

float3x3 from_rot_scale(AxisAngle rotation, float3 scale)
{
  return from_rotation(rotation) * from_scale(scale);
}

float4x4 from_loc_rot(float3 location, EulerXYZ rotation)
{
  float4x4 ret = to_float4x4(from_rotation(rotation));
  ret[3].xyz = location;
  return ret;
}

float4x4 from_loc_rot(float3 location, Quaternion rotation)
{
  float4x4 ret = to_float4x4(from_rotation(rotation));
  ret[3].xyz = location;
  return ret;
}

float4x4 from_loc_rot(float3 location, AxisAngle rotation)
{
  float4x4 ret = to_float4x4(from_rotation(rotation));
  ret[3].xyz = location;
  return ret;
}

float4x4 from_loc_rot_scale(float3 location, EulerXYZ rotation, float3 scale)
{
  float4x4 ret = to_float4x4(from_rot_scale(rotation, scale));
  ret[3].xyz = location;
  return ret;
}

float4x4 from_loc_rot_scale(float3 location, Quaternion rotation, float3 scale)
{
  float4x4 ret = to_float4x4(from_rot_scale(rotation, scale));
  ret[3].xyz = location;
  return ret;
}

float4x4 from_loc_rot_scale(float3 location, AxisAngle rotation, float3 scale)
{
  float4x4 ret = to_float4x4(from_rot_scale(rotation, scale));
  ret[3].xyz = location;
  return ret;
}

float2x2 from_direction(float2 direction)
{
  float cos_angle = direction.x;
  float sin_angle = direction.y;
  return float2x2(cos_angle, sin_angle, -sin_angle, cos_angle);
}

float3x3 from_up_axis(float3 up)
{

  float z_sign = up.z >= 0.0f ? 1.0f : -1.0f;
  float a = -1.0f / (z_sign + up.z);
  float b = up.x * up.y * a;

  float3x3 basis;
  basis[0] = float3(1.0f + z_sign * square(up.x) * a, z_sign * b, -z_sign * up.x);
  basis[1] = float3(b, z_sign + square(up.y) * a, -up.y);
  basis[2] = up;
  return basis;
}

float3x3 from_incident_vector(float3 up, float3 forward)
{
  float cos_theta = dot(up, forward);
  if (cos_theta > 0.999999f) {

    return from_up_axis(up);
  }

  float3x3 basis;
  basis[0] = normalize(forward - up * cos_theta);
  basis[1] = cross(up, basis[0]);
  basis[2] = up;
  return basis;
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_math_angle.bsl.hh",
    "gpu_shader_math_axis_angle.bsl.hh",
    "gpu_shader_math_base.bsl.hh",
    "gpu_shader_math_euler.bsl.hh",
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
    FunctionDesc { name: "mat2x2_diagonal", return_type: "float2x2", params: "float v", attributes: "" },
    FunctionDesc { name: "mat3x3_diagonal", return_type: "float3x3", params: "float v", attributes: "" },
    FunctionDesc { name: "mat4x4_diagonal", return_type: "float4x4", params: "float v", attributes: "" },
    FunctionDesc { name: "mat2x2_all", return_type: "float2x2", params: "float v", attributes: "" },
    FunctionDesc { name: "mat3x3_all", return_type: "float3x3", params: "float v", attributes: "" },
    FunctionDesc { name: "mat4x4_all", return_type: "float4x4", params: "float v", attributes: "" },
    FunctionDesc { name: "mat2x2_zero", return_type: "float2x2", params: "", attributes: "" },
    FunctionDesc { name: "mat3x3_zero", return_type: "float3x3", params: "", attributes: "" },
    FunctionDesc { name: "mat4x4_zero", return_type: "float4x4", params: "", attributes: "" },
    FunctionDesc { name: "mat2x2_identity", return_type: "float2x2", params: "", attributes: "" },
    FunctionDesc { name: "mat3x3_identity", return_type: "float3x3", params: "", attributes: "" },
    FunctionDesc { name: "mat4x4_identity", return_type: "float4x4", params: "", attributes: "" },
    FunctionDesc { name: "from_location", return_type: "float4x4", params: "float3 location", attributes: "" },
    FunctionDesc { name: "from_scale", return_type: "float2x2", params: "float2 scale", attributes: "" },
    FunctionDesc { name: "from_scale", return_type: "float3x3", params: "float3 scale", attributes: "" },
    FunctionDesc { name: "from_scale", return_type: "float4x4", params: "float4 scale", attributes: "" },
    FunctionDesc { name: "from_rotation", return_type: "float2x2", params: "AngleRadian rotation", attributes: "" },
    FunctionDesc { name: "from_rotation", return_type: "float3x3", params: "EulerXYZ rotation", attributes: "" },
    FunctionDesc { name: "from_rotation", return_type: "float3x3", params: "Quaternion rotation", attributes: "" },
    FunctionDesc { name: "from_rotation", return_type: "float3x3", params: "AxisAngle rotation", attributes: "" },
    FunctionDesc { name: "from_rot_scale", return_type: "float3x3", params: "EulerXYZ rotation, float3 scale", attributes: "" },
    FunctionDesc { name: "from_rot_scale", return_type: "float3x3", params: "Quaternion rotation, float3 scale", attributes: "" },
    FunctionDesc { name: "from_rot_scale", return_type: "float3x3", params: "AxisAngle rotation, float3 scale", attributes: "" },
    FunctionDesc { name: "from_loc_rot", return_type: "float4x4", params: "float3 location, EulerXYZ rotation", attributes: "" },
    FunctionDesc { name: "from_loc_rot", return_type: "float4x4", params: "float3 location, Quaternion rotation", attributes: "" },
    FunctionDesc { name: "from_loc_rot", return_type: "float4x4", params: "float3 location, AxisAngle rotation", attributes: "" },
    FunctionDesc { name: "from_loc_rot_scale", return_type: "float4x4", params: "float3 location, EulerXYZ rotation, float3 scale", attributes: "" },
    FunctionDesc { name: "from_loc_rot_scale", return_type: "float4x4", params: "float3 location, Quaternion rotation, float3 scale", attributes: "" },
    FunctionDesc { name: "from_loc_rot_scale", return_type: "float4x4", params: "float3 location, AxisAngle rotation, float3 scale", attributes: "" },
    FunctionDesc { name: "from_direction", return_type: "float2x2", params: "float2 direction", attributes: "" },
    FunctionDesc { name: "from_up_axis", return_type: "float3x3", params: "float3 up", attributes: "" },
    FunctionDesc { name: "from_incident_vector", return_type: "float3x3", params: "float3 up, float3 forward", attributes: "" },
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
