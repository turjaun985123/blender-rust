//! Rust equivalent of upstream `source/blender/gpu/shaders/material/gpu_shader_material_vector_displacement.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_vector_displacement.bsl.hh";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_material_transform_utils.bsl.hh"
#include "gpu_shader_math_vector_safe.bsl.hh"

[[node]]
void node_vector_displacement_tangent(float4 vector,
                                      float midlevel,
                                      float scale,
                                      float4 T,
                                      KernelGlobals &kg,
                                      const ShadingData &sd,
                                      float3 &result)
{
  float3 oN, oT, oB;
  normal_transform_world_to_object(sd.N, kg, sd, oN);
  normal_transform_world_to_object(T.xyz, kg, sd, oT);
  oN = normalize(oN);
  oT = normalize(oT);
  oB = T.w * safe_normalize(cross(oN, oT));

  float3 disp = (vector.xyz - midlevel) * scale;
  disp = disp.x * oT + disp.y * oN + disp.z * oB;
  direction_transform_object_to_world(disp, kg, sd, result);
}

[[node]]
void node_vector_displacement_object(float4 vector,
                                     float midlevel,
                                     float scale,
                                     KernelGlobals &kg,
                                     const ShadingData &sd,
                                     float3 &result)
{
  float3 disp = (vector.xyz - midlevel) * scale;
  direction_transform_object_to_world(disp, kg, sd, result);
}

[[node]]
void node_vector_displacement_world(float4 vector, float midlevel, float scale, float3 &result)
{
  result = (vector.xyz - midlevel) * scale;
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_material_transform_utils.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "node_vector_displacement_tangent", return_type: "void", params: "float4 vector, float midlevel, float scale, float4 T, KernelGlobals &kg, const ShadingData &sd, float3 &result", is_node: true },
    FunctionDesc { name: "node_vector_displacement_object", return_type: "void", params: "float4 vector, float midlevel, float scale, KernelGlobals &kg, const ShadingData &sd, float3 &result", is_node: true },
    FunctionDesc { name: "node_vector_displacement_world", return_type: "void", params: "float4 vector, float midlevel, float scale, float3 &result", is_node: true },
];
pub const STAGE: ShaderStage = ShaderStage::Library;

pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage { Library, Vertex, Fragment, Compute, CpuTest, BuildScript }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionDesc { pub name: &'static str, pub return_type: &'static str, pub params: &'static str, pub is_node: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderDesc { pub stage: ShaderStage, pub source_len: usize, pub function_count: usize, pub include_count: usize }
pub fn cpu_clamp(v: f32, lo: f32, hi: f32) -> f32 { if v < lo { lo } else if v > hi { hi } else { v } }
pub fn saturate(v: f32) -> f32 { cpu_clamp(v, 0.0, 1.0) }
pub fn mix(a: f32, b: f32, f: f32) -> f32 { a + (b - a) * f }
pub fn dot3(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn length3(v: Vec3) -> f32 { dot3(v, v).sqrt() }
pub fn normalize3(v: Vec3) -> Vec3 { let l = length3(v); if l == 0.0 { [0.0; 3] } else { [v[0]/l, v[1]/l, v[2]/l] } }
pub fn fract(v: f32) -> f32 { v - v.floor() }
pub fn hash_f32(mut x: u32) -> f32 { x ^= x >> 16; x = x.wrapping_mul(0x7feb_352d); x ^= x >> 15; x = x.wrapping_mul(0x846c_a68b); x ^= x >> 16; (x >> 8) as f32 / 16_777_216.0 }
pub fn descriptor() -> ShaderDesc { ShaderDesc { stage: STAGE, source_len: SHADER_SOURCE.len(), function_count: FUNCTIONS.len(), include_count: INCLUDES.len() } }
pub fn find_function(name: &str) -> Option<&'static FunctionDesc> { FUNCTIONS.iter().find(|f| f.name == name) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn descriptor_consistent() { let d=descriptor(); assert_eq!(d.source_len, SHADER_SOURCE.len()); assert_eq!(d.function_count, FUNCTIONS.len()); assert!(!SHADER_SOURCE.is_empty()); }
    #[test] fn cpu_helpers() { assert_eq!(saturate(2.0),1.0); assert_eq!(mix(0.0,10.0,0.25),2.5); assert_eq!(dot3([1.0,2.0,3.0],[4.0,5.0,6.0]),32.0); assert!((length3([3.0,4.0,0.0])-5.0).abs()<1e-6); let h=hash_f32(42); assert!((0.0..1.0).contains(&h)); }
    #[test] fn first_function_findable() { assert!(find_function("node_vector_displacement_tangent").is_some()); }
}
