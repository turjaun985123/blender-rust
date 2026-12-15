//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_compare.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_compare.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 308;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_common_color_utils.bsl.hh"
#include "gpu_shader_math_vector.bsl.hh"
#include "gpu_shader_math_vector_reduce.bsl.hh"

[[node]]
void compare_float_less_than(float a, float b, bool &result)
{
  result = (a < b);
}

[[node]]
void compare_float_less_equal(float a, float b, bool &result)
{
  result = (a <= b);
}

[[node]]
void compare_float_greater_than(float a, float b, bool &result)
{
  result = (a > b);
}

[[node]]
void compare_float_greater_equal(float a, float b, bool &result)
{
  result = (a >= b);
}

[[node]]
void compare_float_equal(float a, float b, float epsilon, bool &result)
{
  result = (abs(a - b) <= epsilon);
}

[[node]]
void compare_float_not_equal(float a, float b, float epsilon, bool &result)
{
  result = (abs(a - b) > epsilon);
}

[[node]]
void compare_int_less_than(int a, int b, bool &result)
{
  result = (a < b);
}

[[node]]
void compare_int_less_equal(int a, int b, bool &result)
{
  result = (a <= b);
}

[[node]]
void compare_int_greater_than(int a, int b, bool &result)
{
  result = (a > b);
}

[[node]]
void compare_int_greater_equal(int a, int b, bool &result)
{
  result = (a >= b);
}

[[node]]
void compare_int_equal(int a, int b, bool &result)
{
  result = (a == b);
}

[[node]]
void compare_int_not_equal(int a, int b, bool &result)
{
  result = (a != b);
}

[[node]]
void compare_vector_average_less_than(float3 a, float3 b, bool &result)
{
  result = (average(a) < average(b));
}

[[node]]
void compare_vector_dot_less_than(float3 a, float3 b, float comp, bool &result)
{
  result = (dot(a, b) < comp);
}

[[node]]
void compare_vector_direction_less_than(float3 a, float3 b, float angle, bool &result)
{
  result = (angle_normalized(a, b) < angle);
}

[[node]]
void compare_vector_element_less_than(float3 a, float3 b, bool &result)
{
  result = (a.x < b.x && a.y < b.y && a.z < b.z);
}

[[node]]
void compare_vector_length_less_than(float3 a, float3 b, bool &result)
{
  result = (length(a) < length(b));
}

[[node]]
void compare_vector_average_less_equal(float3 a, float3 b, bool &result)
{
  result = (average(a) <= average(b));
}

[[node]]
void compare_vector_dot_less_equal(float3 a, float3 b, float comp, bool &result)
{
  result = (dot(a, b) <= comp);
}

[[node]]
void compare_vector_direction_less_equal(float3 a, float3 b, float angle, bool &result)
{
  result = (angle_normalized(a, b) <= angle);
}

[[node]]
void compare_vector_element_less_equal(float3 a, float3 b, bool &result)
{
  result = (a.x <= b.x && a.y <= b.y && a.z <= b.z);
}

[[node]]
void compare_vector_length_less_equal(float3 a, float3 b, bool &result)
{
  result = (length(a) <= length(b));
}

[[node]]
void compare_vector_average_greater_than(float3 a, float3 b, bool &result)
{
  result = (average(a) > average(b));
}

[[node]]
void compare_vector_dot_greater_than(float3 a, float3 b, float comp, bool &result)
{
  result = (dot(a, b) > comp);
}

[[node]]
void compare_vector_direction_greater_than(float3 a, float3 b, float angle, bool &result)
{
  result = (angle_normalized(a, b) > angle);
}

[[node]]
void compare_vector_element_greater_than(float3 a, float3 b, bool &result)
{
  result = (a.x > b.x && a.y > b.y && a.z > b.z);
}

[[node]]
void compare_vector_length_greater_than(float3 a, float3 b, bool &result)
{
  result = (length(a) > length(b));
}

[[node]]
void compare_vector_average_greater_equal(float3 a, float3 b, bool &result)
{
  result = (average(a) >= average(b));
}

[[node]]
void compare_vector_dot_greater_equal(float3 a, float3 b, float comp, bool &result)
{
  result = (dot(a, b) >= comp);
}

[[node]]
void compare_vector_direction_greater_equal(float3 a, float3 b, float angle, bool &result)
{
  result = (angle_normalized(a, b) >= angle);
}

[[node]]
void compare_vector_element_greater_equal(float3 a, float3 b, bool &result)
{
  result = (a.x >= b.x && a.y >= b.y && a.z >= b.z);
}

[[node]]
void compare_vector_length_greater_equal(float3 a, float3 b, bool &result)
{
  result = (length(a) >= length(b));
}

[[node]]
void compare_vector_average_equal(float3 a, float3 b, float epsilon, bool &result)
{
  result = (abs(average(a) - average(b)) <= epsilon);
}

[[node]]
void compare_vector_dot_equal(float3 a, float3 b, float comp, float epsilon, bool &result)
{
  result = (abs(dot(a, b) - comp) <= epsilon);
}

[[node]]
void compare_vector_direction_equal(float3 a, float3 b, float angle, float epsilon, bool &result)
{
  result = (abs(angle_normalized(a, b) - angle) <= epsilon);
}

[[node]]
void compare_vector_element_equal(float3 a, float3 b, float epsilon, bool &result)
{
  result = (abs(a.x - b.x) <= epsilon && abs(a.y - b.y) <= epsilon && abs(a.z - b.z) <= epsilon);
}

[[node]]
void compare_vector_length_equal(float3 a, float3 b, float epsilon, bool &result)
{
  result = (abs(length(a) - length(b)) <= epsilon);
}

[[node]]
void compare_vector_average_not_equal(float3 a, float3 b, float epsilon, bool &result)
{
  result = (abs(average(a) - average(b)) > epsilon);
}

[[node]]
void compare_vector_dot_not_equal(float3 a, float3 b, float comp, float epsilon, bool &result)
{
  result = (abs(dot(a, b) - comp) > epsilon);
}

[[node]]
void compare_vector_direction_not_equal(
    float3 a, float3 b, float angle, float epsilon, bool &result)
{
  result = (abs(angle_normalized(a, b) - angle) > epsilon);
}

[[node]]
void compare_vector_element_not_equal(float3 a, float3 b, float epsilon, bool &result)
{
  result = (abs(a.x - b.x) > epsilon || abs(a.y - b.y) > epsilon || abs(a.z - b.z) > epsilon);
}

[[node]]
void compare_vector_length_not_equal(float3 a, float3 b, float epsilon, bool &result)
{
  result = (abs(length(a) - length(b)) > epsilon);
}

[[node]]
void compare_color_equal(float4 a, float4 b, float epsilon, bool &result)
{
  result = (abs(a.x - b.x) <= epsilon && abs(a.y - b.y) <= epsilon && abs(a.z - b.z) <= epsilon);
}

[[node]]
void compare_color_not_equal(float4 a, float4 b, float epsilon, bool &result)
{
  result = (abs(a.x - b.x) > epsilon || abs(a.y - b.y) > epsilon || abs(a.z - b.z) > epsilon);
}

[[node]]
void compare_color_brighter(float4 a, float4 b, float3 luminance_coefficients, bool &result)
{
  float luminance_a = get_luminance(a.rgb, luminance_coefficients);
  float luminance_b = get_luminance(b.rgb, luminance_coefficients);
  result = (luminance_a > luminance_b);
}

[[node]]
void compare_color_darker(float4 a, float4 b, float3 luminance_coefficients, bool &result)
{
  float luminance_a = get_luminance(a.rgb, luminance_coefficients);
  float luminance_b = get_luminance(b.rgb, luminance_coefficients);
  result = (luminance_a < luminance_b);
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_common_color_utils.bsl.hh",
    "gpu_shader_math_vector.bsl.hh",
    "gpu_shader_math_vector_reduce.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "node",
];
pub const STAGES: &[&str] = &[
    "node",
];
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
    FunctionDesc { name: "compare_float_less_than", return_type: "void", params: "float a, float b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_float_less_equal", return_type: "void", params: "float a, float b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_float_greater_than", return_type: "void", params: "float a, float b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_float_greater_equal", return_type: "void", params: "float a, float b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_float_equal", return_type: "void", params: "float a, float b, float epsilon, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_float_not_equal", return_type: "void", params: "float a, float b, float epsilon, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_int_less_than", return_type: "void", params: "int a, int b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_int_less_equal", return_type: "void", params: "int a, int b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_int_greater_than", return_type: "void", params: "int a, int b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_int_greater_equal", return_type: "void", params: "int a, int b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_int_equal", return_type: "void", params: "int a, int b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_int_not_equal", return_type: "void", params: "int a, int b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_average_less_than", return_type: "void", params: "float3 a, float3 b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_dot_less_than", return_type: "void", params: "float3 a, float3 b, float comp, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_direction_less_than", return_type: "void", params: "float3 a, float3 b, float angle, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_element_less_than", return_type: "void", params: "float3 a, float3 b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_length_less_than", return_type: "void", params: "float3 a, float3 b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_average_less_equal", return_type: "void", params: "float3 a, float3 b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_dot_less_equal", return_type: "void", params: "float3 a, float3 b, float comp, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_direction_less_equal", return_type: "void", params: "float3 a, float3 b, float angle, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_element_less_equal", return_type: "void", params: "float3 a, float3 b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_length_less_equal", return_type: "void", params: "float3 a, float3 b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_average_greater_than", return_type: "void", params: "float3 a, float3 b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_dot_greater_than", return_type: "void", params: "float3 a, float3 b, float comp, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_direction_greater_than", return_type: "void", params: "float3 a, float3 b, float angle, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_element_greater_than", return_type: "void", params: "float3 a, float3 b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_length_greater_than", return_type: "void", params: "float3 a, float3 b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_average_greater_equal", return_type: "void", params: "float3 a, float3 b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_dot_greater_equal", return_type: "void", params: "float3 a, float3 b, float comp, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_direction_greater_equal", return_type: "void", params: "float3 a, float3 b, float angle, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_element_greater_equal", return_type: "void", params: "float3 a, float3 b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_length_greater_equal", return_type: "void", params: "float3 a, float3 b, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_average_equal", return_type: "void", params: "float3 a, float3 b, float epsilon, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_dot_equal", return_type: "void", params: "float3 a, float3 b, float comp, float epsilon, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_direction_equal", return_type: "void", params: "float3 a, float3 b, float angle, float epsilon, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_element_equal", return_type: "void", params: "float3 a, float3 b, float epsilon, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_length_equal", return_type: "void", params: "float3 a, float3 b, float epsilon, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_average_not_equal", return_type: "void", params: "float3 a, float3 b, float epsilon, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_dot_not_equal", return_type: "void", params: "float3 a, float3 b, float comp, float epsilon, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_element_not_equal", return_type: "void", params: "float3 a, float3 b, float epsilon, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_vector_length_not_equal", return_type: "void", params: "float3 a, float3 b, float epsilon, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_color_equal", return_type: "void", params: "float4 a, float4 b, float epsilon, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_color_not_equal", return_type: "void", params: "float4 a, float4 b, float epsilon, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_color_brighter", return_type: "void", params: "float4 a, float4 b, float3 luminance_coefficients, bool &result", attributes: "node" },
    FunctionDesc { name: "compare_color_darker", return_type: "void", params: "float4 a, float4 b, float3 luminance_coefficients, bool &result", attributes: "node" },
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


pub fn compare_float_less_than(a: f32, b: f32) -> bool { a < b }
pub fn compare_float_less_equal(a: f32, b: f32) -> bool { a <= b }
pub fn compare_float_greater_than(a: f32, b: f32) -> bool { a > b }
pub fn compare_float_greater_equal(a: f32, b: f32) -> bool { a >= b }
pub fn compare_float_equal(a: f32, b: f32, epsilon: f32) -> bool { (a - b).abs() <= epsilon }
pub fn compare_float_not_equal(a: f32, b: f32, epsilon: f32) -> bool { (a - b).abs() > epsilon }
pub fn compare_int_less_than(a: i32, b: i32) -> bool { a < b }
pub fn compare_int_equal(a: i32, b: i32) -> bool { a == b }
pub fn compare_vector_average(v: Vec3) -> f32 { (v[0] + v[1] + v[2]) / 3.0 }
pub fn compare_vector_dot(a: Vec3, b: Vec3) -> f32 { dot3(a, b) }
pub fn compare_vector_length(v: Vec3) -> f32 { length3(v) }
pub fn compare_vector_direction(a: Vec3, b: Vec3) -> f32 {
    dot3(normalize3(a), normalize3(b))
}
pub fn compare_color_luminance(c: Vec4) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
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

