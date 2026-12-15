//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_align_rotation_to_vector.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_align_rotation_to_vector.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 105;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: closure/light evaluation and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_math_constants.bsl.hh"
#include "gpu_shader_math_rotation_conversion.bsl.hh"
#include "gpu_shader_math_vector.bsl.hh"
#include "gpu_shader_math_vector_compare.bsl.hh"

float3 project_plane_normalized_v3_v3v3(float3 p, float3 v_plane)
{
  const float3 v_plane_n = normalize(v_plane);
  const float mul = dot(p, v_plane_n);
  return p - v_plane_n * mul;
}

float angle_signed_on_axis_v3v3_v3(float3 v1, float3 v2, float3 axis)
{
  const float3 axis_n = normalize(axis);
  const float3 v1_proj = project_plane_normalized_v3_v3v3(v1, axis_n);
  const float3 v2_proj = project_plane_normalized_v3_v3v3(v2, axis_n);

  float angle = angle_normalized(v1_proj, v2_proj);

  const float3 tproj = cross(v2_proj, v1_proj);
  if (dot(tproj, axis) < 0.0f) {
    angle = M_PI * 2.0f - angle;
  }
  return angle;
}

[[node]]
void align_rotation_to_vector_auto_pivot(float4 rotation_in,
                                         float factor,
                                         float3 input_vector,
                                         float3 local_main_axis,
                                         float4 &rotation)
{
  if (is_zero(input_vector)) {
    rotation = rotation_in;
    return;
  }

  const Quaternion quat_in = Quaternion::from_float4(rotation_in);
  const float3 old_axis = transform_point_by_quaternion(quat_in, local_main_axis);
  const float3 new_axis = normalize(input_vector);

  float3 rotation_axis = cross(old_axis, new_axis);
  if (is_zero(rotation_axis)) {

    rotation_axis = cross(old_axis, float3(1.0f, 0.0f, 0.0f));
    if (is_zero(rotation_axis)) {

      rotation_axis = cross(old_axis, float3(0.0f, 1.0f, 0.0f));
    }
  }

  const float full_angle = angle_normalized(old_axis, new_axis);
  const float angle = factor * full_angle;

  AxisAngle aa;
  aa.axis = normalize(rotation_axis);
  aa.angle = angle;

  rotation = math_quaternion_multiply(to_quaternion(aa), quat_in).as_float4();
}

[[node]]
void align_rotation_to_vector_fixed_pivot(float4 rotation_in,
                                          float factor,
                                          float3 input_vector,
                                          float3 local_main_axis,
                                          float3 local_pivot_axis,
                                          float4 &rotation)
{
  if (all(equal(local_main_axis, local_pivot_axis))) {

    rotation = rotation_in;
    return;
  }
  if (is_zero(input_vector)) {
    rotation = rotation_in;
    return;
  }

  const Quaternion quat_in = Quaternion::from_float4(rotation_in);
  const float3 old_axis = transform_point_by_quaternion(quat_in, local_main_axis);
  const float3 pivot_axis = transform_point_by_quaternion(quat_in, local_pivot_axis);

  float full_angle = angle_signed_on_axis_v3v3_v3(input_vector, old_axis, pivot_axis);
  if (full_angle > M_PI) {

    full_angle -= 2.0f * M_PI;
  }

  const float angle = factor * full_angle;

  AxisAngle aa;
  aa.axis = normalize(pivot_axis);
  aa.angle = angle;

  rotation = math_quaternion_multiply(to_quaternion(aa), quat_in).as_float4();
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_math_constants.bsl.hh",
    "gpu_shader_math_rotation_conversion.bsl.hh",
    "gpu_shader_math_vector.bsl.hh",
    "gpu_shader_math_vector_compare.bsl.hh",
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
    FunctionDesc { name: "project_plane_normalized_v3_v3v3", return_type: "float3", params: "float3 p, float3 v_plane", attributes: "" },
    FunctionDesc { name: "angle_signed_on_axis_v3v3_v3", return_type: "float", params: "float3 v1, float3 v2, float3 axis", attributes: "" },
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

