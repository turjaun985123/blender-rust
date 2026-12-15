//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_normal_map.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_normal_map.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 73;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: closure/light evaluation and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_material_interface.bsl.hh"

[[node]]
void input_normal_displaced(const ShadingData &sd, float3 &out_N)
{
#ifdef MAT_DISPLACEMENT_BUMP
  out_N = sd.N;
#else
  out_N = sd.Ni;
#endif
}

[[node]]
void input_normal_original(const ShadingData &sd, float3 &out_N)
{
  out_N = sd.Ni;
}

[[node]]
void node_normal_map(float4 T,
                     float strength,
                     float3 tex_normal,
                     float3 N,
                     KernelGlobals &kg,
                     const ShadingData &sd,
                     float3 &out_N)
{
  if (all(equal(T, float4(0.0f, 0.0f, 0.0f, 1.0f)))) {
    out_N = N;
    return;
  }
  T *= (FrontFacing ? 1.0f : -1.0f);
  float3 B = T.w * cross(N, T.xyz);

  B *= (kg.object_infos_get(sd).flag & OBJECT_NEGATIVE_SCALE) != 0 ? -1.0f : 1.0f;

  tex_normal.xy *= strength;
  tex_normal.z = mix(1.0f, tex_normal.z, saturate(strength));

  out_N = tex_normal.x * T.xyz + tex_normal.y * B + tex_normal.z * N;
  out_N = normalize(out_N);
}

[[node]]
void color_to_normal_new_shading(float3 color, float3 &normal)
{
  normal = float3(2.0f) * color - float3(1.0f);
}

[[node]]
void color_to_blender_normal_new_shading(float3 color, float3 &normal)
{
  normal = float3(2.0f, -2.0f, -2.0f) * color - float3(1.0f);
}

[[node]]
void color_invert_green_channel(float3 color, float3 &result)
{
  result = float3(color.x, -color.y, color.z);
}

[[node]]
void node_normal_map_mix(float strength, float3 new_normal, const ShadingData &sd, float3 &out_N)
{
  out_N = normalize(mix(sd.N, new_normal, max(0.0f, strength)));
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_material_interface.bsl.hh",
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
    FunctionDesc { name: "input_normal_displaced", return_type: "void", params: "const ShadingData &sd, float3 &out_N", attributes: "node" },
    FunctionDesc { name: "input_normal_original", return_type: "void", params: "const ShadingData &sd, float3 &out_N", attributes: "node" },
    FunctionDesc { name: "color_to_normal_new_shading", return_type: "void", params: "float3 color, float3 &normal", attributes: "node" },
    FunctionDesc { name: "color_to_blender_normal_new_shading", return_type: "void", params: "float3 color, float3 &normal", attributes: "node" },
    FunctionDesc { name: "color_invert_green_channel", return_type: "void", params: "float3 color, float3 &result", attributes: "node" },
    FunctionDesc { name: "node_normal_map_mix", return_type: "void", params: "float strength, float3 new_normal, const ShadingData &sd, float3 &out_N", attributes: "node" },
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

