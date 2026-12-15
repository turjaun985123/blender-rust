//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_math_vector_reduce.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_math_vector_reduce.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 128;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

float reduce_max(float2 a)
{
  return max(a.x, a.y);
}
float reduce_max(float3 a)
{
  return max(a.x, max(a.y, a.z));
}
float reduce_max(float4 a)
{
  return max(max(a.x, a.y), max(a.z, a.w));
}
int reduce_max(int2 a)
{
  return max(a.x, a.y);
}
int reduce_max(int3 a)
{
  return max(a.x, max(a.y, a.z));
}
int reduce_max(int4 a)
{
  return max(max(a.x, a.y), max(a.z, a.w));
}

float reduce_min(float2 a)
{
  return min(a.x, a.y);
}
float reduce_min(float3 a)
{
  return min(a.x, min(a.y, a.z));
}
float reduce_min(float4 a)
{
  return min(min(a.x, a.y), min(a.z, a.w));
}
int reduce_min(int2 a)
{
  return min(a.x, a.y);
}
int reduce_min(int3 a)
{
  return min(a.x, min(a.y, a.z));
}
int reduce_min(int4 a)
{
  return min(min(a.x, a.y), min(a.z, a.w));
}

float reduce_add(float2 a)
{
  return a.x + a.y;
}
float reduce_add(float3 a)
{
  return a.x + a.y + a.z;
}
float reduce_add(float4 a)
{
  return a.x + a.y + a.z + a.w;
}
int reduce_add(int2 a)
{
  return a.x + a.y;
}
int reduce_add(int3 a)
{
  return a.x + a.y + a.z;
}
int reduce_add(int4 a)
{
  return a.x + a.y + a.z + a.w;
}

#if 0
float reduce_mul(float2 a)
{
  return a.x * a.y;
}
float reduce_mul(float3 a)
{
  return a.x * a.y * a.z;
}
float reduce_mul(float4 a)
{
  return a.x * a.y * a.z * a.w;
}
int reduce_mul(int2 a)
{
  return a.x * a.y;
}
int reduce_mul(int3 a)
{
  return a.x * a.y * a.z;
}
int reduce_mul(int4 a)
{
  return a.x * a.y * a.z * a.w;
}
#endif

float average(float2 a)
{
  return reduce_add(a) * (1.0f / 2.0f);
}
float average(float3 a)
{
  return reduce_add(a) * (1.0f / 3.0f);
}
float average(float4 a)
{
  return reduce_add(a) * (1.0f / 4.0f);
}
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
    FunctionDesc { name: "reduce_max", return_type: "float", params: "float2 a", attributes: "" },
    FunctionDesc { name: "reduce_max", return_type: "float", params: "float3 a", attributes: "" },
    FunctionDesc { name: "reduce_max", return_type: "float", params: "float4 a", attributes: "" },
    FunctionDesc { name: "reduce_max", return_type: "int", params: "int2 a", attributes: "" },
    FunctionDesc { name: "reduce_max", return_type: "int", params: "int3 a", attributes: "" },
    FunctionDesc { name: "reduce_max", return_type: "int", params: "int4 a", attributes: "" },
    FunctionDesc { name: "reduce_min", return_type: "float", params: "float2 a", attributes: "" },
    FunctionDesc { name: "reduce_min", return_type: "float", params: "float3 a", attributes: "" },
    FunctionDesc { name: "reduce_min", return_type: "float", params: "float4 a", attributes: "" },
    FunctionDesc { name: "reduce_min", return_type: "int", params: "int2 a", attributes: "" },
    FunctionDesc { name: "reduce_min", return_type: "int", params: "int3 a", attributes: "" },
    FunctionDesc { name: "reduce_min", return_type: "int", params: "int4 a", attributes: "" },
    FunctionDesc { name: "reduce_add", return_type: "float", params: "float2 a", attributes: "" },
    FunctionDesc { name: "reduce_add", return_type: "float", params: "float3 a", attributes: "" },
    FunctionDesc { name: "reduce_add", return_type: "float", params: "float4 a", attributes: "" },
    FunctionDesc { name: "reduce_add", return_type: "int", params: "int2 a", attributes: "" },
    FunctionDesc { name: "reduce_add", return_type: "int", params: "int3 a", attributes: "" },
    FunctionDesc { name: "reduce_add", return_type: "int", params: "int4 a", attributes: "" },
    FunctionDesc { name: "reduce_mul", return_type: "float", params: "float2 a", attributes: "" },
    FunctionDesc { name: "reduce_mul", return_type: "float", params: "float3 a", attributes: "" },
    FunctionDesc { name: "reduce_mul", return_type: "float", params: "float4 a", attributes: "" },
    FunctionDesc { name: "reduce_mul", return_type: "int", params: "int2 a", attributes: "" },
    FunctionDesc { name: "reduce_mul", return_type: "int", params: "int3 a", attributes: "" },
    FunctionDesc { name: "reduce_mul", return_type: "int", params: "int4 a", attributes: "" },
    FunctionDesc { name: "average", return_type: "float", params: "float2 a", attributes: "" },
    FunctionDesc { name: "average", return_type: "float", params: "float3 a", attributes: "" },
    FunctionDesc { name: "average", return_type: "float", params: "float4 a", attributes: "" },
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

pub fn reduce_add3(a: Vec3) -> f32 { a[0] + a[1] + a[2] }
pub fn reduce_add4(a: Vec4) -> f32 { a[0] + a[1] + a[2] + a[3] }
pub fn reduce_max3(a: Vec3) -> f32 { a[0].max(a[1]).max(a[2]) }
pub fn reduce_min3(a: Vec3) -> f32 { a[0].min(a[1]).min(a[2]) }
pub fn reduce_average3(a: Vec3) -> f32 { reduce_add3(a) / 3.0 }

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
