//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_math_base.bsl.hh`.
//!
//! Self-contained Rust mirror; not module-wired. Written, not run
//! (write-only program: no build or test execution in this batch).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_math_base.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 155;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: comment-stripped source embedded with descriptors and CPU mirror; GPU execution and full overload set not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

float endvalue_preserving_mix(float a, float b, float t)
{
  return (1.0f - t) * a + t * b;
}

float pow2f(float x)
{
  return x * x;
}
float pow3f(float x)
{
  return x * x * x;
}
float pow4f(float x)
{
  return pow2f(pow2f(x));
}
float pow5f(float x)
{
  return pow4f(x) * x;
}
float pow6f(float x)
{
  return pow2f(pow3f(x));
}
float pow7f(float x)
{
  return pow6f(x) * x;
}
float pow8f(float x)
{
  return pow2f(pow4f(x));
}

float square(float v)
{
  return v * v;
}
float2 square(float2 v)
{
  return v * v;
}
float3 square(float3 v)
{
  return v * v;
}
float4 square(float4 v)
{
  return v * v;
}

float hypot(float x, float y)
{
  return sqrt(x * x + y * y);
}

float _atan2(float y, float x)
{
  return atan(y, x);
}
#define atan2 _atan2

int ceil_to_multiple(int a, int b)
{
  return ((a + b - 1) / b) * b;
}
uint ceil_to_multiple(uint a, uint b)
{
  return ((a + b - 1u) / b) * b;
}

int divide_ceil(int a, int b)
{
  return (a + b - 1) / b;
}
uint divide_ceil(uint a, uint b)
{
  return (a + b - 1u) / b;
}

void min_max(float value, float &min_v, float &max_v)
{
  min_v = min(value, min_v);
  max_v = max(value, max_v);
}

bool is_equal(float a, float b, const float epsilon)
{
  return abs(a - b) <= epsilon;
}

float sin_from_cos(float c)
{
  return sqrt(max(0.0f, 1.0f - square(c)));
}

float cos_from_sin(float s)
{
  return sqrt(max(0.0f, 1.0f - square(s)));
}

float cos_from_tan(float t)
{
  return inversesqrt(1.0f + square(t));
}

int midpoint(int a, int b)
{
  uint smaller = uint(min(a, b));
  uint larger = uint(max(a, b));
  int sign = (b > a) ? 1 : -1;
  return a + sign * int((larger - smaller) / 2u);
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
pub const DEFINES: &[&str] = &[
    "atan2",
];

/// One declared function in the embedded source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDesc {
    pub name: &'static str,
    pub return_type: &'static str,
    pub params: &'static str,
    pub attributes: &'static str,
}

pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "endvalue_preserving_mix", return_type: "float", params: "float a, float b, float t", attributes: "" },
    FunctionDesc { name: "pow2f", return_type: "float", params: "float x", attributes: "" },
    FunctionDesc { name: "pow3f", return_type: "float", params: "float x", attributes: "" },
    FunctionDesc { name: "pow4f", return_type: "float", params: "float x", attributes: "" },
    FunctionDesc { name: "pow5f", return_type: "float", params: "float x", attributes: "" },
    FunctionDesc { name: "pow6f", return_type: "float", params: "float x", attributes: "" },
    FunctionDesc { name: "pow7f", return_type: "float", params: "float x", attributes: "" },
    FunctionDesc { name: "pow8f", return_type: "float", params: "float x", attributes: "" },
    FunctionDesc { name: "square", return_type: "float", params: "float v", attributes: "" },
    FunctionDesc { name: "square", return_type: "float2", params: "float2 v", attributes: "" },
    FunctionDesc { name: "square", return_type: "float3", params: "float3 v", attributes: "" },
    FunctionDesc { name: "square", return_type: "float4", params: "float4 v", attributes: "" },
    FunctionDesc { name: "hypot", return_type: "float", params: "float x, float y", attributes: "" },
    FunctionDesc { name: "_atan2", return_type: "float", params: "float y, float x", attributes: "" },
    FunctionDesc { name: "ceil_to_multiple", return_type: "int", params: "int a, int b", attributes: "" },
    FunctionDesc { name: "ceil_to_multiple", return_type: "uint", params: "uint a, uint b", attributes: "" },
    FunctionDesc { name: "divide_ceil", return_type: "int", params: "int a, int b", attributes: "" },
    FunctionDesc { name: "divide_ceil", return_type: "uint", params: "uint a, uint b", attributes: "" },
    FunctionDesc { name: "min_max", return_type: "void", params: "float value, float &min_v, float &max_v", attributes: "" },
    FunctionDesc { name: "is_equal", return_type: "bool", params: "float a, float b, const float epsilon", attributes: "" },
    FunctionDesc { name: "sin_from_cos", return_type: "float", params: "float c", attributes: "" },
    FunctionDesc { name: "cos_from_sin", return_type: "float", params: "float s", attributes: "" },
    FunctionDesc { name: "cos_from_tan", return_type: "float", params: "float t", attributes: "" },
    FunctionDesc { name: "midpoint", return_type: "int", params: "int a, int b", attributes: "" },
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


pub fn endvalue_preserving_mix(a: f32, b: f32, t: f32) -> f32 { (1.0 - t) * a + t * b }
pub fn pow2f(x: f32) -> f32 { x * x }
pub fn pow3f(x: f32) -> f32 { x * x * x }
pub fn pow4f(x: f32) -> f32 { pow2f(pow2f(x)) }
pub fn pow5f(x: f32) -> f32 { pow4f(x) * x }
pub fn pow6f(x: f32) -> f32 { pow2f(pow3f(x)) }
pub fn pow7f(x: f32) -> f32 { pow6f(x) * x }
pub fn pow8f(x: f32) -> f32 { pow2f(pow4f(x)) }
pub fn square(v: f32) -> f32 { v * v }
pub fn square2(v: Vec2) -> Vec2 { [v[0] * v[0], v[1] * v[1]] }
pub fn square3(v: Vec3) -> Vec3 { [v[0] * v[0], v[1] * v[1], v[2] * v[2]] }
pub fn square4(v: Vec4) -> Vec4 { [v[0] * v[0], v[1] * v[1], v[2] * v[2], v[3] * v[3]] }
pub fn hypot(x: f32, y: f32) -> f32 { (x * x + y * y).sqrt() }
pub fn atan2(y: f32, x: f32) -> f32 { y.atan2(x) }
pub fn ceil_to_multiple(a: i32, b: i32) -> i32 { ((a + b - 1) / b) * b }
pub fn ceil_to_multiple_u(a: u32, b: u32) -> u32 { ((a + b - 1) / b) * b }
pub fn divide_ceil(a: i32, b: i32) -> i32 { (a + b - 1) / b }
pub fn divide_ceil_u(a: u32, b: u32) -> u32 { (a + b - 1) / b }
pub fn min_max(value: f32, min_v: &mut f32, max_v: &mut f32) {
    *min_v = value.min(*min_v);
    *max_v = value.max(*max_v);
}
pub fn is_equal(a: f32, b: f32, epsilon: f32) -> bool { (a - b).abs() <= epsilon }
pub fn sin_from_cos(c: f32) -> f32 { (0.0f32).max(1.0 - square(c)).sqrt() }
pub fn cos_from_sin(s: f32) -> f32 { (0.0f32).max(1.0 - square(s)).sqrt() }
pub fn cos_from_tan(t: f32) -> f32 { 1.0 / (1.0 + square(t)).sqrt() }
pub fn midpoint(a: i32, b: i32) -> i32 {
    let smaller = a.min(b) as u32;
    let larger = a.max(b) as u32;
    let sign = if b > a { 1 } else { -1 };
    a + sign * (((larger.wrapping_sub(smaller)) / 2) as i32)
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
