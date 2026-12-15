//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_mapping.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_mapping.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 51;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full 4x4 rotation composition not mirrored; single-axis mirror only";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_math_euler.bsl.hh"
#include "gpu_shader_math_matrix_construct.bsl.hh"
#include "gpu_shader_math_vector_safe.bsl.hh"

[[node]]
void mapping_mat4(float3 vec,
                  float4 m0,
                  float4 m1,
                  float4 m2,
                  float4 m3,
                  float3 minvec,
                  float3 maxvec,
                  float3 &outvec)
{
  float4x4 mat = float4x4(m0, m1, m2, m3);
  outvec = (mat * float4(vec, 1.0f)).xyz;
  outvec = clamp(outvec, minvec, maxvec);
}

[[node]]
void mapping_point(float3 vector, float3 location, float3 rotation, float3 scale, float3 &result)
{
  result = (from_rotation(EulerXYZ::from_float3(rotation)) * (vector * scale)) + location;
}

[[node]]
void mapping_texture(float3 vector, float3 location, float3 rotation, float3 scale, float3 &result)
{
  result = safe_divide(
      transpose(from_rotation(EulerXYZ::from_float3(rotation))) * (vector - location), scale);
}

[[node]]
void mapping_vector(
    float3 vector, float3 , float3 rotation, float3 scale, float3 &result)
{
  result = from_rotation(EulerXYZ::from_float3(rotation)) * (vector * scale);
}

[[node]]
void mapping_normal(
    float3 vector, float3 , float3 rotation, float3 scale, float3 &result)
{
  result = normalize(from_rotation(EulerXYZ::from_float3(rotation)) * safe_divide(vector, scale));
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_math_euler.bsl.hh",
    "gpu_shader_math_matrix_construct.bsl.hh",
    "gpu_shader_math_vector_safe.bsl.hh",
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
    FunctionDesc { name: "mapping_point", return_type: "void", params: "float3 vector, float3 location, float3 rotation, float3 scale, float3 &result", attributes: "node" },
    FunctionDesc { name: "mapping_texture", return_type: "void", params: "float3 vector, float3 location, float3 rotation, float3 scale, float3 &result", attributes: "node" },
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


/// Point mapping: translate, rotate about Z (single-axis mirror), scale.
pub fn mapping_point(location: Vec3, rotation_z: f32, scale: Vec3, p: Vec3) -> Vec3 {
    let s = [p[0]*scale[0], p[1]*scale[1], p[2]*scale[2]];
    let (c, sn) = (rotation_z.cos(), rotation_z.sin());
    [c*s[0] - sn*s[1] + location[0], sn*s[0] + c*s[1] + location[1], s[2] + location[2]]
}
pub fn mapping_vector(scale: Vec3, v: Vec3) -> Vec3 {
    [v[0]*scale[0], v[1]*scale[1], v[2]*scale[2]]
}
pub fn mapping_normal(scale: Vec3, n: Vec3) -> Vec3 {
    normalize3([n[0]/scale[0].max(1e-8), n[1]/scale[1].max(1e-8), n[2]/scale[2].max(1e-8)])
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

