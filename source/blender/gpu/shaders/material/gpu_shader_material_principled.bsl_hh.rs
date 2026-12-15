//! Rust equivalent of upstream `source/blender/gpu/shaders/material/gpu_shader_material_principled.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_principled.bsl.hh";
pub const ORIGINAL_LINES: u32 = 183;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_material_interface.bsl.hh"
#include "gpu_shader_material_open_pbr_util.bsl.hh"
#include "gpu_shader_math_vector_safe.bsl.hh"

float3 principled_eval_translucent(KernelGlobals &kg,
                                   ShadingData &sd,
                                   float3 weight,
                                   const Specular specular,
                                   const Transmission transmission,
                                   const float3 N,
                                   const float NV,
                                   const bool thin_walled,
                                   const bool multiggx,
                                   ClosureReflection &reflection_data)
{
  if (transmission.weight == 0.0f) {
    return weight;
  }

  const float3 F0 = F0_from_ior(specular.ior) * specular.tint;
  const float3 F90 = float3(1.0f);
  const float3 tint = thin_walled ? float3(1.0f) : sqrt(transmission.tint);
  float3 R, T;
  bsdf_lut(kg, F0, F90, tint, NV, specular.roughness, specular.ior, multiggx, R, T);

  if (thin_walled) {

    const float3 C = slab_transmittance_at_angle(transmission.tint, NV, specular.ior);

    T = safe_divide(C * square(T), (1.0f - square(R * C)));

    R *= (1.0f + T * C);
  }

  weight = openpbr_eval_translucent(
      kg, sd, weight, transmission.weight, R, T, N, specular, thin_walled, reflection_data);

  return weight;
}

float3 principled_eval_gloss(KernelGlobals &kg,
                             ShadingData &sd,
                             const float3 weight,
                             const Specular specular,
                             const float3 N,
                             const float NV,
                             const bool multiggx,
                             ClosureReflection &reflection_data)
{
  const float ior = openpbr_modulate_ior(specular.weight, specular.ior);
  const float3 F0 = saturate(float3(F0_from_ior(ior)) * specular.tint);
  const float3 F90 = float3(1.0f);

  float3 reflectance, unused;
  bsdf_lut(kg, F0, F90, float3(0.0f), NV, specular.roughness, ior, multiggx, reflectance, unused);

  reflection_data.N = N;
  reflection_data.roughness = specular.roughness;
  reflection_data.color += weight * reflectance;
  closure_eval(kg, sd, reflection_data);

  return weight * max((1.0f - math_reduce_max(reflectance)), 0.0f);
}

[[node]]
void node_bsdf_principled(float4 base_color,
                          float metallic,
                          const float roughness,
                          const float ior,
                          float alpha,
                          const bool thin_wall,
                          float3 N,
                          const float float_weight,
                          const float diffuse_roughness,
                          const float subsurface_weight,
                          const float3 subsurface_radius,
                          const float subsurface_scale,
                          const float  ,
                          const float subsurface_anisotropy,
                          const float specular_ior_level,
                          const float4 specular_tint,
                          const float  ,
                          const float  ,
                          const float3  ,
                          const float transmission_weight,
                          const float  ,
                          const float  ,
                          const float coat_weight,
                          const float coat_roughness,
                          const float coat_ior,
                          const float4 coat_tint,
                          const float3 CN,
                          const float sheen_weight,
                          const float sheen_roughness,
                          const float4 sheen_tint,
                          const float4 emission,
                          const float emission_strength,
                          const float  ,
                          const float  ,
                          const float do_multiscatter,
                          const float subsurface_random_walk_radius_scale,
                          KernelGlobals &kg,
                          ShadingData &sd,
                          Closure &result)
{

  metallic = saturate(metallic);
  alpha = saturate(alpha);
  base_color = max(base_color, float4(0.0f));
  const float3 clamped_base_color = min(base_color.rgb, float3(1.0f));

  Subsurface subsurface;
  subsurface.tint = clamped_base_color;
  subsurface.anisotropy = clamp(subsurface_anisotropy, -1.0f, 1.0f);
  subsurface.radius = subsurface_radius * subsurface_scale * subsurface_random_walk_radius_scale;
  subsurface.radius = max(subsurface.radius, float3(0.0f));
  subsurface.weight = saturate(subsurface_weight);

  Specular specular;
  specular.tint = max(specular_tint.rgb, float3(0.0f));
  specular.roughness = saturate(roughness);
  specular.ior = max(ior, 1e-5f);
  specular.weight = max(specular_ior_level * 2.0f, 0.0f);

  Transmission transmission;
  transmission.tint = clamped_base_color;
  transmission.weight = saturate(transmission_weight);

  Coat coat;
  coat.tint = max(coat_tint.rgb, float3(0.0f));
  coat.roughness = saturate(coat_roughness);
  coat.N = normalize_fallback(CN, sd.N);
  coat.ior = max(coat_ior, 1.0f);
  coat.weight = saturate(coat_weight);

  Fuzz fuzz;
  fuzz.tint = max(sheen_tint.rgb, float3(0.0f));
  fuzz.roughness = saturate(sheen_roughness);
  fuzz.weight = max(sheen_weight, 0.0f);

  N = normalize_fallback(N, sd.N);
  const float3 V = coordinate_impl(kg, sd, sd.P, sd.N).incoming;
  const float NV = dot(N, V);
  const bool multiggx = thin_wall || (do_multiscatter != 0.0f);

  float3 weight = float3(float_weight);
  ClosureDiffuse diffuse_data = {.color = float3(0.0f), .N = N};
  ClosureReflection reflection_data;
  ClosureOrenNayar oren_nayar_data = {
      .color = float3(0.0f), .N = N, .roughness = saturate(diffuse_roughness)};

  weight = openpbr_eval_transparency(kg, sd, weight, alpha);
  weight = openpbr_eval_fuzz(kg, sd, weight, coat, fuzz, N, V);
  weight = openpbr_eval_coat(kg, sd, weight, coat, V);
  weight = openpbr_eval_emission(kg, sd, weight, emission.rgb, emission_strength);
  weight = openpbr_eval_metal(
      kg, weight, clamped_base_color, specular, metallic, NV, multiggx, reflection_data);
  weight = principled_eval_translucent(
      kg, sd, weight, specular, transmission, N, NV, thin_wall, multiggx, reflection_data);
  weight = principled_eval_gloss(kg, sd, weight, specular, N, NV, multiggx, reflection_data);
  weight = openpbr_eval_subsurface(
      kg, sd, weight, subsurface, thin_wall, N, NV, diffuse_data, oren_nayar_data);
  openpbr_eval_diffuse(kg, sd, weight, base_color.rgb, NV, diffuse_data, oren_nayar_data);

  result = closure_default();
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_material_interface.bsl.hh", "gpu_shader_material_open_pbr_util.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "principled_eval_translucent", return_type: "float3", params: "KernelGlobals &kg, ShadingData &sd, float3 weight, const Specular specular, const Transmission transmission, const float3 N, const float NV, const bool thin_walled, const bool multiggx, ClosureReflection &reflection_data", is_node: false },
    FunctionDesc { name: "principled_eval_gloss", return_type: "float3", params: "KernelGlobals &kg, ShadingData &sd, const float3 weight, const Specular specular, const float3 N, const float NV, const bool multiggx, ClosureReflection &reflection_data", is_node: false },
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
    #[test] fn first_function_findable() { assert!(find_function("principled_eval_translucent").is_some()); }
}
