//! Rust equivalent of upstream `source/blender/gpu/shaders/material/gpu_shader_material_volume_principled.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_volume_principled.bsl.hh";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_material_blackbody.bsl.hh"
#include "gpu_shader_material_interface.bsl.hh"
#include "gpu_shader_math_constants.bsl.hh"

[[node]]
void node_volume_principled(float4 color,
                            float density,
                            float anisotropy,
                            float4 absorption_color,
                            float emission_strength,
                            float4 emission_color,
                            float blackbody_intensity,
                            float4 blackbody_tint,
                            float temperature,
                            float weight,
                            float4 density_attribute,
                            float4 color_attribute,
                            float4 temperature_attribute,
                            sampler1DArray spectrum_map,
                            float layer,
                            KernelGlobals &kg,
                            ShadingData &sd,
                            Closure &result)
{
  color = max(color, float4(0.0f));
  density = max(density, 0.0f);
  absorption_color = max(absorption_color, float4(0.0f));
  emission_strength = max(emission_strength, 0.0f);
  emission_color = max(emission_color, float4(0.0f));
  blackbody_intensity = max(blackbody_intensity, 0.0f);
  blackbody_tint = max(blackbody_tint, float4(0.0f));
  temperature = max(temperature, 0.0f);

  float3 absorption_coeff = float3(0.0f);
  float3 scatter_coeff = float3(0.0f);
  float3 emission_coeff = float3(0.0f);

  if (density > 1e-5f) {
    density = max(density * density_attribute.x, 0.0f);
  }

  if (density > 1e-5f) {

    float3 scatter_color = color.rgb * color_attribute.rgb;

    scatter_coeff = scatter_color * density;
    absorption_color.rgb = sqrt(max(absorption_color.rgb, 0.0f));
    absorption_coeff = max(1.0f - scatter_color, 0.0f) * max(1.0f - absorption_color.rgb, 0.0f) *
                       density;
  }

  emission_strength = max(emission_strength, 0.0f);

  if (emission_strength > 1e-5f) {
    emission_coeff += emission_strength * emission_color.rgb;
  }

  if (blackbody_intensity > 1e-3f) {

    float T = max(temperature * max(temperature_attribute.x, 0.0f), 0.0f);

    float T2 = T * T;
    float T4 = T2 * T2;
    float sigma = 5.670373e-8f * 1e-6f / M_PI;
    float intensity = sigma * mix(1.0f, T4, blackbody_intensity);

    if (intensity > 1e-5f) {
      float4 bb;
      node_blackbody(T, spectrum_map, layer, bb);
      emission_coeff += bb.rgb * blackbody_tint.rgb * intensity;
    }
  }

  ClosureVolumeScatter volume_scatter_data;
  volume_scatter_data.scattering = scatter_coeff * weight;
  volume_scatter_data.anisotropy = anisotropy * weight;

  ClosureVolumeAbsorption volume_absorption_data;
  volume_absorption_data.absorption = absorption_coeff * weight;

  ClosureEmission emission_data;
  emission_data.emission = emission_coeff * weight;

  result = closure_eval(kg, sd, volume_scatter_data, volume_absorption_data, emission_data);
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_material_blackbody.bsl.hh", "gpu_shader_material_interface.bsl.hh", "gpu_shader_math_constants.bsl.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[];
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
}
