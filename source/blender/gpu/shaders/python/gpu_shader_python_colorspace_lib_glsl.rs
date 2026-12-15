//! Rust equivalent of upstream `source/blender/gpu/shaders/python/gpu_shader_python_colorspace_lib.glsl`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/python/gpu_shader_python_colorspace_lib.glsl";
pub const ORIGINAL_LINES: u32 = 110;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "infos/gpu_srgb_to_framebuffer_space_infos.hh"

SHADER_LIBRARY_CREATE_INFO(gpu_srgb_to_framebuffer_space)

#undef blender_srgb_to_framebuffer_space

float4 blender_srgb_to_framebuffer_space(float4 srgb_color)
{

  if (!srgbTarget) {

    return srgb_color;
  }

  float3 c = max(srgb_color.rgb, float3(0.0f));
  float3 c1 = c * (1.0f / 12.92f);
  float3 c2 = pow((c + 0.055f) * (1.0f / 1.055f), float3(2.4f));
  float4 linear_color;
  linear_color.rgb = mix(c1, c2, step(float3(0.04045f), c));
  linear_color.a = srgb_color.a;
  return linear_color;
}

float4 blender_rec709_srgb_to_output_space(float4 srgb_color)
{
  return blender_srgb_to_framebuffer_space(srgb_color);
}

float4 blender_scene_linear_to_rec709_srgb(float3x3 scene_linear_to_rec709,
                                           float4 scene_linear_color)
{
  float3 rec709_linear = scene_linear_to_rec709 * scene_linear_color.rgb;

  float3 c = max(rec709_linear, float3(0.0f));
  float3 c1 = c * 12.92f;
  float3 c2 = 1.055f * pow(c, float3(1.0f / 2.4f)) - 0.055f;
  float4 srgb_color;
  srgb_color.rgb = mix(c1, c2, step(float3(0.0031308f), c));
  srgb_color.a = scene_linear_color.a;
  return srgb_color;
}

float linearrgb_to_srgb(float c)
{
  if (c < 0.0031308f) {
    return (c < 0.0f) ? 0.0f : c * 12.92f;
  }
  return 1.055f * pow(c, 1.0f / 2.4f) - 0.055f;
}

float4 texture_read_as_linearrgb(sampler2D tex, bool premultiplied, float2 co)
{

  float4 col = texture(tex, co);

  if (premultiplied && !(col.a == 0.0f || col.a == 1.0f)) {
    col.rgb = col.rgb / col.a;
  }
  return col;
}

float4 texture_read_as_srgb(sampler2D tex, bool premultiplied, float2 co)
{
  float4 col = texture_read_as_linearrgb(tex, premultiplied, co);
  col.r = linearrgb_to_srgb(col.r);
  col.g = linearrgb_to_srgb(col.g);
  col.b = linearrgb_to_srgb(col.b);
  return col;
}
"####;
pub const INCLUDES: &[&str] = &["infos/gpu_srgb_to_framebuffer_space_infos.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &["float4 col = texture(tex, co);", "float4 col = texture_read_as_linearrgb(tex, premultiplied, co);"];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "blender_srgb_to_framebuffer_space", return_type: "float4", params: "float4 srgb_color", is_node: false },
    FunctionDesc { name: "blender_rec709_srgb_to_output_space", return_type: "float4", params: "float4 srgb_color", is_node: false },
    FunctionDesc { name: "blender_scene_linear_to_rec709_srgb", return_type: "float4", params: "float3x3 scene_linear_to_rec709, float4 scene_linear_color", is_node: false },
    FunctionDesc { name: "linearrgb_to_srgb", return_type: "float", params: "float c", is_node: false },
    FunctionDesc { name: "texture_read_as_linearrgb", return_type: "float4", params: "sampler2D tex, bool premultiplied, float2 co", is_node: false },
    FunctionDesc { name: "texture_read_as_srgb", return_type: "float4", params: "sampler2D tex, bool premultiplied, float2 co", is_node: false },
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
    #[test] fn first_function_findable() { assert!(find_function("blender_srgb_to_framebuffer_space").is_some()); }
}
