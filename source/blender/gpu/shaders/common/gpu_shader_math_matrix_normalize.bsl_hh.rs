//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_math_matrix_normalize.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_math_matrix_normalize.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 209;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"
#include "gpu_shader_math_vector.bsl.hh"

#if defined(GPU_OPENGL) || defined(GPU_METAL)
float2 normalize(float2 a)
{
  return a * inversesqrt(length_squared(a));
}
float3 normalize(float3 a)
{
  return a * inversesqrt(length_squared(a));
}
float4 normalize(float4 a)
{
  return a * inversesqrt(length_squared(a));
}
#endif

#if 0
float2x2 normalize(float2x2 mat)
{
  float2x2 ret;
  ret[0] = normalize(mat[0].xy);
  ret[1] = normalize(mat[1].xy);
  return ret;
}
float2x3 normalize(float2x3 mat)
{
  float2x3 ret;
  ret[0] = normalize(mat[0].xyz);
  ret[1] = normalize(mat[1].xyz);
  return ret;
}
float2x4 normalize(float2x4 mat)
{
  float2x4 ret;
  ret[0] = normalize(mat[0].xyzw);
  ret[1] = normalize(mat[1].xyzw);
  return ret;
}
float3x2 normalize(float3x2 mat)
{
  float3x2 ret;
  ret[0] = normalize(mat[0].xy);
  ret[1] = normalize(mat[1].xy);
  ret[2] = normalize(mat[2].xy);
  return ret;
}
#endif
float3x3 normalize(float3x3 mat)
{
  float3x3 ret;
  ret[0] = normalize(mat[0].xyz);
  ret[1] = normalize(mat[1].xyz);
  ret[2] = normalize(mat[2].xyz);
  return ret;
}
#if 0
float3x4 normalize(float3x4 mat)
{
  float3x4 ret;
  ret[0] = normalize(mat[0].xyzw);
  ret[1] = normalize(mat[1].xyzw);
  ret[2] = normalize(mat[2].xyzw);
  return ret;
}
float4x2 normalize(float4x2 mat)
{
  float4x2 ret;
  ret[0] = normalize(mat[0].xy);
  ret[1] = normalize(mat[1].xy);
  ret[2] = normalize(mat[2].xy);
  ret[3] = normalize(mat[3].xy);
  return ret;
}
float4x3 normalize(float4x3 mat)
{
  float4x3 ret;
  ret[0] = normalize(mat[0].xyz);
  ret[1] = normalize(mat[1].xyz);
  ret[2] = normalize(mat[2].xyz);
  ret[3] = normalize(mat[3].xyz);
  return ret;
}
#endif
float4x4 normalize(float4x4 mat)
{
  float4x4 ret;
  ret[0] = normalize(mat[0].xyzw);
  ret[1] = normalize(mat[1].xyzw);
  ret[2] = normalize(mat[2].xyzw);
  ret[3] = normalize(mat[3].xyzw);
  return ret;
}

#if 0
float2x2 normalize_and_get_size(float2x2 mat, float2 & r_size)
{
  float size_x = 0.0f, size_y = 0.0f;
  float2x2 ret;
  ret[0] = normalize_and_get_length(mat[0], size_x);
  ret[1] = normalize_and_get_length(mat[1], size_y);
  r_size = float2(size_x, size_y);
  return ret;
}
float2x3 normalize_and_get_size(float2x3 mat, float2 & r_size)
{
  float size_x = 0.0f, size_y = 0.0f;
  float2x3 ret;
  ret[0] = normalize_and_get_length(mat[0], size_x);
  ret[1] = normalize_and_get_length(mat[1], size_y);
  r_size = float2(size_x, size_y);
  return ret;
}
float2x4 normalize_and_get_size(float2x4 mat, float2 & r_size)
{
  float size_x = 0.0f, size_y = 0.0f;
  float2x4 ret;
  ret[0] = normalize_and_get_length(mat[0], size_x);
  ret[1] = normalize_and_get_length(mat[1], size_y);
  r_size = float2(size_x, size_y);
  return ret;
}
float3x2 normalize_and_get_size(float3x2 mat, float3 & r_size)
{
  float size_x = 0.0f, size_y = 0.0f, size_z = 0.0f;
  float3x2 ret;
  ret[0] = normalize_and_get_length(mat[0], size_x);
  ret[1] = normalize_and_get_length(mat[1], size_y);
  ret[2] = normalize_and_get_length(mat[2], size_z);
  r_size = float3(size_x, size_y, size_z);
  return ret;
}
#endif
float3x3 normalize_and_get_size(float3x3 mat, float3 &r_size)
{
  float size_x = 0.0f, size_y = 0.0f, size_z = 0.0f;
  float3x3 ret;
  ret[0] = normalize_and_get_length(mat[0], size_x);
  ret[1] = normalize_and_get_length(mat[1], size_y);
  ret[2] = normalize_and_get_length(mat[2], size_z);
  r_size = float3(size_x, size_y, size_z);
  return ret;
}
#if 0
float3x4 normalize_and_get_size(float3x4 mat, float3 & r_size)
{
  float size_x = 0.0f, size_y = 0.0f, size_z = 0.0f;
  float3x4 ret;
  ret[0] = normalize_and_get_length(mat[0], size_x);
  ret[1] = normalize_and_get_length(mat[1], size_y);
  ret[2] = normalize_and_get_length(mat[2], size_z);
  r_size = float3(size_x, size_y, size_z);
  return ret;
}
float4x2 normalize_and_get_size(float4x2 mat, float4 & r_size)
{
  float size_x = 0.0f, size_y = 0.0f, size_z = 0.0f, size_w = 0.0f;
  float4x2 ret;
  ret[0] = normalize_and_get_length(mat[0], size_x);
  ret[1] = normalize_and_get_length(mat[1], size_y);
  ret[2] = normalize_and_get_length(mat[2], size_z);
  ret[3] = normalize_and_get_length(mat[3], size_w);
  r_size = float4(size_x, size_y, size_z, size_w);
  return ret;
}
float4x3 normalize_and_get_size(float4x3 mat, float4 & r_size)
{
  float size_x = 0.0f, size_y = 0.0f, size_z = 0.0f, size_w = 0.0f;
  float4x3 ret;
  ret[0] = normalize_and_get_length(mat[0], size_x);
  ret[1] = normalize_and_get_length(mat[1], size_y);
  ret[2] = normalize_and_get_length(mat[2], size_z);
  ret[3] = normalize_and_get_length(mat[3], size_w);
  r_size = float4(size_x, size_y, size_z, size_w);
  return ret;
}
#endif
float4x4 normalize_and_get_size(float4x4 mat, float4 &r_size)
{
  float size_x = 0.0f, size_y = 0.0f, size_z = 0.0f, size_w = 0.0f;
  float4x4 ret;
  ret[0] = normalize_and_get_length(mat[0], size_x);
  ret[1] = normalize_and_get_length(mat[1], size_y);
  ret[2] = normalize_and_get_length(mat[2], size_z);
  ret[3] = normalize_and_get_length(mat[3], size_w);
  r_size = float4(size_x, size_y, size_z, size_w);
  return ret;
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
    "gpu_shader_math_vector.bsl.hh",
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
    FunctionDesc { name: "normalize", return_type: "float2", params: "float2 a", attributes: "" },
    FunctionDesc { name: "normalize", return_type: "float3", params: "float3 a", attributes: "" },
    FunctionDesc { name: "normalize", return_type: "float4", params: "float4 a", attributes: "" },
    FunctionDesc { name: "normalize", return_type: "float2x2", params: "float2x2 mat", attributes: "" },
    FunctionDesc { name: "normalize", return_type: "float2x3", params: "float2x3 mat", attributes: "" },
    FunctionDesc { name: "normalize", return_type: "float2x4", params: "float2x4 mat", attributes: "" },
    FunctionDesc { name: "normalize", return_type: "float3x2", params: "float3x2 mat", attributes: "" },
    FunctionDesc { name: "normalize", return_type: "float3x3", params: "float3x3 mat", attributes: "" },
    FunctionDesc { name: "normalize", return_type: "float3x4", params: "float3x4 mat", attributes: "" },
    FunctionDesc { name: "normalize", return_type: "float4x2", params: "float4x2 mat", attributes: "" },
    FunctionDesc { name: "normalize", return_type: "float4x3", params: "float4x3 mat", attributes: "" },
    FunctionDesc { name: "normalize", return_type: "float4x4", params: "float4x4 mat", attributes: "" },
    FunctionDesc { name: "normalize_and_get_size", return_type: "float2x2", params: "float2x2 mat, float2 & r_size", attributes: "" },
    FunctionDesc { name: "normalize_and_get_size", return_type: "float2x3", params: "float2x3 mat, float2 & r_size", attributes: "" },
    FunctionDesc { name: "normalize_and_get_size", return_type: "float2x4", params: "float2x4 mat, float2 & r_size", attributes: "" },
    FunctionDesc { name: "normalize_and_get_size", return_type: "float3x2", params: "float3x2 mat, float3 & r_size", attributes: "" },
    FunctionDesc { name: "normalize_and_get_size", return_type: "float3x3", params: "float3x3 mat, float3 &r_size", attributes: "" },
    FunctionDesc { name: "normalize_and_get_size", return_type: "float3x4", params: "float3x4 mat, float3 & r_size", attributes: "" },
    FunctionDesc { name: "normalize_and_get_size", return_type: "float4x2", params: "float4x2 mat, float4 & r_size", attributes: "" },
    FunctionDesc { name: "normalize_and_get_size", return_type: "float4x3", params: "float4x3 mat, float4 & r_size", attributes: "" },
    FunctionDesc { name: "normalize_and_get_size", return_type: "float4x4", params: "float4x4 mat, float4 &r_size", attributes: "" },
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
