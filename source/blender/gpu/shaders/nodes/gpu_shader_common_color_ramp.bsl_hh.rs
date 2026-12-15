//! Rust equivalent of upstream `source/blender/gpu/shaders/nodes/gpu_shader_common_color_ramp.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/nodes/gpu_shader_common_color_ramp.bsl.hh";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_compat.hh"

[[node]]
void valtorgb_opti_constant(
    float fac, float edge, float4 color1, float4 color2, float4 &outcol, float &outalpha)
{
  outcol = (fac > edge) ? color2 : color1;
  outalpha = outcol.a;
}

[[node]]
void valtorgb_opti_linear(
    float fac, float2 mulbias, float4 color1, float4 color2, float4 &outcol, float &outalpha)
{
  fac = clamp(fac * mulbias.x + mulbias.y, 0.0f, 1.0f);
  outcol = mix(color1, color2, fac);
  outalpha = outcol.a;
}

[[node]]
void valtorgb_opti_ease(
    float fac, float2 mulbias, float4 color1, float4 color2, float4 &outcol, float &outalpha)
{
  fac = clamp(fac * mulbias.x + mulbias.y, 0.0f, 1.0f);
  fac = fac * fac * (3.0f - 2.0f * fac);
  outcol = mix(color1, color2, fac);
  outalpha = outcol.a;
}

float compute_color_map_coordinate(float coordinate)
{

  constexpr float sampler_resolution = 257.0f;
  constexpr float sampler_offset = 0.5f / sampler_resolution;
  constexpr float sampler_scale = 1.0f - (1.0f / sampler_resolution);
  return coordinate * sampler_scale + sampler_offset;
}

[[node]]
void valtorgb(float fac, sampler1DArray colormap, float layer, float4 &outcol, float &outalpha)
{
  outcol = texture(colormap, float2(compute_color_map_coordinate(fac), layer));
  outalpha = outcol.a;
}

[[node]]
void valtorgb_nearest(
    float fac, sampler1DArray colormap, float layer, float4 &outcol, float &outalpha)
{
  fac = clamp(fac, 0.0f, 1.0f);
  outcol = texelFetch(colormap, int2(fac * (textureSize(colormap, 0).x - 1), layer), 0);
  outalpha = outcol.a;
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &["constexpr float sampler_resolution = 257.0f;", "constexpr float sampler_offset = 0.5f / sampler_resolution;", "constexpr float sampler_scale = 1.0f - (1.0f / sampler_resolution);", "return coordinate * sampler_scale + sampler_offset;", "outcol = texture(colormap, float2(compute_color_map_coordinate(fac), layer));", "outcol = texelFetch(colormap, int2(fac * (textureSize(colormap, 0).x - 1), layer), 0);"];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "valtorgb_opti_constant", return_type: "void", params: "float fac, float edge, float4 color1, float4 color2, float4 &outcol, float &outalpha", is_node: true },
    FunctionDesc { name: "valtorgb_opti_linear", return_type: "void", params: "float fac, float2 mulbias, float4 color1, float4 color2, float4 &outcol, float &outalpha", is_node: true },
    FunctionDesc { name: "valtorgb_opti_ease", return_type: "void", params: "float fac, float2 mulbias, float4 color1, float4 color2, float4 &outcol, float &outalpha", is_node: true },
    FunctionDesc { name: "compute_color_map_coordinate", return_type: "float", params: "float coordinate", is_node: false },
    FunctionDesc { name: "valtorgb", return_type: "void", params: "float fac, sampler1DArray colormap, float layer, float4 &outcol, float &outalpha", is_node: true },
    FunctionDesc { name: "valtorgb_nearest", return_type: "void", params: "float fac, sampler1DArray colormap, float layer, float4 &outcol, float &outalpha", is_node: true },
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
pub fn cpu_color_ramp(stops: &[(f32,Vec4)], t: f32) -> Vec4 { if stops.is_empty() {return [0.0;4];} if t<=stops[0].0 {return stops[0].1;} for w in stops.windows(2) { if t<=w[1].0 { let f=if w[1].0==w[0].0{0.0}else{(t-w[0].0)/(w[1].0-w[0].0)}; let mut o=[0.0;4]; for i in 0..4{o[i]=mix(w[0].1[i],w[1].1[i],f);} return o; } } stops[stops.len()-1].1 }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn descriptor_consistent() { let d=descriptor(); assert_eq!(d.source_len, SHADER_SOURCE.len()); assert_eq!(d.function_count, FUNCTIONS.len()); assert!(!SHADER_SOURCE.is_empty()); }
    #[test] fn cpu_helpers() { assert_eq!(saturate(2.0),1.0); assert_eq!(mix(0.0,10.0,0.25),2.5); assert_eq!(dot3([1.0,2.0,3.0],[4.0,5.0,6.0]),32.0); assert!((length3([3.0,4.0,0.0])-5.0).abs()<1e-6); let h=hash_f32(42); assert!((0.0..1.0).contains(&h)); }
    #[test] fn first_function_findable() { assert!(find_function("valtorgb_opti_constant").is_some()); }
}
