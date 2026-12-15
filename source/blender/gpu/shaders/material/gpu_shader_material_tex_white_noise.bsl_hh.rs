//! Rust equivalent of upstream `source/blender/gpu/shaders/material/gpu_shader_material_tex_white_noise.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_tex_white_noise.bsl.hh";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_common_hash.bsl.hh"

[[node]]
void node_white_noise_1d(float3  , float w, float &value, float4 &color)
{
  value = hash_float_to_float(w);
  color = float4(hash_float_to_vec3(w), 1.0f);
}

[[node]]
void node_white_noise_2d(float3 vector, float  , float &value, float4 &color)
{
  value = hash_vec2_to_float(vector.xy);
  color = float4(hash_vec2_to_vec3(vector.xy), 1.0f);
}

[[node]]
void node_white_noise_3d(float3 vector, float  , float &value, float4 &color)
{
  value = hash_vec3_to_float(vector);
  color = float4(hash_vec3_to_vec3(vector), 1.0f);
}

[[node]]
void node_white_noise_4d(float3 vector, float w, float &value, float4 &color)
{
  value = hash_vec4_to_float(float4(vector, w));
  color = float4(hash_vec4_to_vec3(float4(vector, w)), 1.0f);
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_common_hash.bsl.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "node_white_noise_1d", return_type: "void", params: "float3 , float w, float &value, float4 &color", is_node: true },
    FunctionDesc { name: "node_white_noise_2d", return_type: "void", params: "float3 vector, float , float &value, float4 &color", is_node: true },
    FunctionDesc { name: "node_white_noise_3d", return_type: "void", params: "float3 vector, float , float &value, float4 &color", is_node: true },
    FunctionDesc { name: "node_white_noise_4d", return_type: "void", params: "float3 vector, float w, float &value, float4 &color", is_node: true },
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
pub fn cpu_white_noise_1d(x: f32) -> f32 { hash_f32(x.to_bits()) }
pub fn cpu_white_noise_3d(p: Vec3) -> f32 { hash_f32(p[0].to_bits()^p[1].to_bits().rotate_left(11)^p[2].to_bits().rotate_left(22)) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn descriptor_consistent() { let d=descriptor(); assert_eq!(d.source_len, SHADER_SOURCE.len()); assert_eq!(d.function_count, FUNCTIONS.len()); assert!(!SHADER_SOURCE.is_empty()); }
    #[test] fn cpu_helpers() { assert_eq!(saturate(2.0),1.0); assert_eq!(mix(0.0,10.0,0.25),2.5); assert_eq!(dot3([1.0,2.0,3.0],[4.0,5.0,6.0]),32.0); assert!((length3([3.0,4.0,0.0])-5.0).abs()<1e-6); let h=hash_f32(42); assert!((0.0..1.0).contains(&h)); }
    #[test] fn first_function_findable() { assert!(find_function("node_white_noise_1d").is_some()); }
}
