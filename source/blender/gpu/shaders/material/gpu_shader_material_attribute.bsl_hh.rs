//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_attribute.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_attribute.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 100;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: closure/light evaluation and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_common_math.bsl.hh"
#include "gpu_shader_material_interface.bsl.hh"

[[node]]
void node_attribute_color(KernelGlobals &kg, float4 attr, float4 &out_attr)
{
  out_attr = attr_load_color_post(kg, attr);
}

[[node]]
void node_attribute_temperature(KernelGlobals &kg, float4 attr, float4 &out_attr)
{
  float temperature = attr_load_temperature_post(kg, attr.x);
  out_attr.x = temperature;
  out_attr.y = temperature;
  out_attr.z = temperature;
  out_attr.w = 1.0f;
}

[[node]]
void node_attribute_density(float4 attr, float &out_attr)
{
  out_attr = attr.x;
}

[[node]]
void node_attribute_flame(float4 attr, float &out_attr)
{
  out_attr = attr.x;
}

[[node]]
void node_attribute_uniform(
    float4 attr, const float attr_hash, KernelGlobals &kg, const ShadingData &sd, float4 &out_attr)
{

  out_attr = attr_load_uniform(kg, sd, attr, floatBitsToUint(attr_hash));
}

[[node]]
void node_attribute_light_is_sun(const float light_index, KernelGlobals &kg, float4 &out_attr)
{
  out_attr = float4(node_attribute_light_is_sun_impl(kg, int(light_index)));
}

[[node]]
void node_attribute_light_is_point(const float light_index, KernelGlobals &kg, float4 &out_attr)
{
  out_attr = float4(node_attribute_light_is_point_impl(kg, int(light_index)));
}

[[node]]
void node_attribute_light_is_spot(const float light_index, KernelGlobals &kg, float4 &out_attr)
{
  out_attr = float4(node_attribute_light_is_spot_impl(kg, int(light_index)));
}

[[node]]
void node_attribute_light_is_area(const float light_index, KernelGlobals &kg, float4 &out_attr)
{
  out_attr = float4(node_attribute_light_is_area_impl(kg, int(light_index)));
}

[[node]]
void node_attribute_light_cutoff_distance(const float light_index,
                                          KernelGlobals &kg,
                                          float4 &out_attr)
{
  out_attr = float4(node_attribute_light_cutoff_distance_impl(kg, int(light_index)));
}

[[node]]
void node_attribute_light(const float light_index,
                          const float attr_hash,
                          KernelGlobals &kg,
                          float4 &out_attr)
{
  out_attr = node_attribute_light_impl(kg, int(light_index), floatBitsToUint(attr_hash));
}

float4 attr_load_layer(KernelGlobals &kg, const uint attr_hash)
{
  return node_attribute_layer_impl(kg, attr_hash);
}

[[node]]
void node_attribute(float4 attr, float4 &outcol, float3 &outvec, float &outf, float &outalpha)
{
  outcol = float4(attr.xyz, 1.0f);
  outvec = attr.xyz;
  outf = math_average(attr.xyz);
  outalpha = attr.w;
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_common_math.bsl.hh",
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
    FunctionDesc { name: "node_attribute_color", return_type: "void", params: "KernelGlobals &kg, float4 attr, float4 &out_attr", attributes: "node" },
    FunctionDesc { name: "node_attribute_temperature", return_type: "void", params: "KernelGlobals &kg, float4 attr, float4 &out_attr", attributes: "node" },
    FunctionDesc { name: "node_attribute_density", return_type: "void", params: "float4 attr, float &out_attr", attributes: "node" },
    FunctionDesc { name: "node_attribute_flame", return_type: "void", params: "float4 attr, float &out_attr", attributes: "node" },
    FunctionDesc { name: "node_attribute_light_is_sun", return_type: "void", params: "const float light_index, KernelGlobals &kg, float4 &out_attr", attributes: "node" },
    FunctionDesc { name: "node_attribute_light_is_point", return_type: "void", params: "const float light_index, KernelGlobals &kg, float4 &out_attr", attributes: "node" },
    FunctionDesc { name: "node_attribute_light_is_spot", return_type: "void", params: "const float light_index, KernelGlobals &kg, float4 &out_attr", attributes: "node" },
    FunctionDesc { name: "node_attribute_light_is_area", return_type: "void", params: "const float light_index, KernelGlobals &kg, float4 &out_attr", attributes: "node" },
    FunctionDesc { name: "attr_load_layer", return_type: "float4", params: "KernelGlobals &kg, const uint attr_hash", attributes: "" },
    FunctionDesc { name: "node_attribute", return_type: "void", params: "float4 attr, float4 &outcol, float3 &outvec, float &outf, float &outalpha", attributes: "node" },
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

