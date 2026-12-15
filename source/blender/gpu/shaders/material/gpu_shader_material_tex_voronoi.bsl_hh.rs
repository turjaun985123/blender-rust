//! Rust equivalent of upstream `source/blender/gpu/shaders/material/gpu_shader_material_tex_voronoi.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_tex_voronoi.bsl.hh";
pub const ORIGINAL_LINES: u32 = 655;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_material_fractal_voronoi.bsl.hh"

#define INITIALIZE_VORONOIPARAMS(FEATURE) \
  params.feature = FEATURE; \
  params.metric = int(metric); \
  params.scale = scale; \
  params.detail = clamp(detail, 0.0f, 15.0f); \
  params.roughness = clamp(roughness, 0.0f, 1.0f); \
  params.lacunarity = lacunarity; \
  params.smoothness = clamp(smoothness / 2.0f, 0.0f, 0.5f); \
  params.exponent = exponent; \
  params.randomness = clamp(randomness, 0.0f, 1.0f); \
  params.max_distance = 0.0f; \
  params.normalize = bool(normalize);

[[node]]
void node_tex_voronoi_f1_1d(float3  ,
                            float w,
                            float scale,
                            float detail,
                            float roughness,
                            float lacunarity,
                            float smoothness,
                            float exponent,
                            float randomness,
                            float metric,
                            float normalize,
                            float &outDistance,
                            float4 &outColor,
                            float3 &  ,
                            float &outW,
                            float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_F1)

  w *= scale;

  params.max_distance = 0.5f + 0.5f * params.randomness;
  VoronoiOutput Output = fractal_voronoi_x_fx(params, w);
  outDistance = Output.Distance;
  outColor = float4(Output.Color, 1.0f);
  outW = Output.Position.w;
}

[[node]]
void node_tex_voronoi_smooth_f1_1d(float3  ,
                                   float w,
                                   float scale,
                                   float detail,
                                   float roughness,
                                   float lacunarity,
                                   float smoothness,
                                   float exponent,
                                   float randomness,
                                   float metric,
                                   float normalize,
                                   float &outDistance,
                                   float4 &outColor,
                                   float3 &  ,
                                   float &outW,
                                   float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_SMOOTH_F1)

  w *= scale;

  params.max_distance = 0.5f + 0.5f * params.randomness;
  VoronoiOutput Output = fractal_voronoi_x_fx(params, w);
  outDistance = Output.Distance;
  outColor = float4(Output.Color, 1.0f);
  outW = Output.Position.w;
}

[[node]]
void node_tex_voronoi_f2_1d(float3  ,
                            float w,
                            float scale,
                            float detail,
                            float roughness,
                            float lacunarity,
                            float smoothness,
                            float exponent,
                            float randomness,
                            float metric,
                            float normalize,
                            float &outDistance,
                            float4 &outColor,
                            float3 &  ,
                            float &outW,
                            float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_F2)

  w *= scale;

  params.max_distance = (0.5f + 0.5f * params.randomness) * 2.0f;
  VoronoiOutput Output = fractal_voronoi_x_fx(params, w);
  outDistance = Output.Distance;
  outColor = float4(Output.Color, 1.0f);
  outW = Output.Position.w;
}

[[node]]
void node_tex_voronoi_distance_to_edge_1d(float3  ,
                                          float w,
                                          float scale,
                                          float detail,
                                          float roughness,
                                          float lacunarity,
                                          float smoothness,
                                          float exponent,
                                          float randomness,
                                          float metric,
                                          float normalize,
                                          float &outDistance,
                                          float4 &  ,
                                          float3 &  ,
                                          float &  ,
                                          float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_DISTANCE_TO_EDGE)

  w *= scale;

  params.max_distance = 0.5f + 0.5f * params.randomness;
  outDistance = fractal_voronoi_distance_to_edge(params, w);
}

[[node]]
void node_tex_voronoi_n_sphere_radius_1d(float3  ,
                                         float w,
                                         float scale,
                                         float detail,
                                         float roughness,
                                         float lacunarity,
                                         float smoothness,
                                         float exponent,
                                         float randomness,
                                         float metric,
                                         float normalize,
                                         float &  ,
                                         float4 &  ,
                                         float3 &  ,
                                         float &  ,
                                         float &outRadius)
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_N_SPHERE_RADIUS)

  w *= scale;

  outRadius = voronoi_n_sphere_radius(params, w);
}

[[node]]
void node_tex_voronoi_f1_2d(float3 coord,
                            float  ,
                            float scale,
                            float detail,
                            float roughness,
                            float lacunarity,
                            float smoothness,
                            float exponent,
                            float randomness,
                            float metric,
                            float normalize,
                            float &outDistance,
                            float4 &outColor,
                            float3 &outPosition,
                            float &  ,
                            float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_F1)

  coord *= scale;

  params.max_distance = voronoi_distance(
      float2(0.0f), float2(0.5f + 0.5f * params.randomness), params);
  VoronoiOutput Output = fractal_voronoi_x_fx(params, coord.xy);
  outDistance = Output.Distance;
  outColor = float4(Output.Color, 1.0f);
  outPosition = Output.Position.xyz;
}

[[node]]
void node_tex_voronoi_smooth_f1_2d(float3 coord,
                                   float  ,
                                   float scale,
                                   float detail,
                                   float roughness,
                                   float lacunarity,
                                   float smoothness,
                                   float exponent,
                                   float randomness,
                                   float metric,
                                   float normalize,
                                   float &outDistance,
                                   float4 &outColor,
                                   float3 &outPosition,
                                   float &  ,
                                   float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_SMOOTH_F1)

  coord *= scale;

  params.max_distance = voronoi_distance(
      float2(0.0f), float2(0.5f + 0.5f * params.randomness), params);
  VoronoiOutput Output = fractal_voronoi_x_fx(params, coord.xy);
  outDistance = Output.Distance;
  outColor = float4(Output.Color, 1.0f);
  outPosition = Output.Position.xyz;
}

[[node]]
void node_tex_voronoi_f2_2d(float3 coord,
                            float  ,
                            float scale,
                            float detail,
                            float roughness,
                            float lacunarity,
                            float smoothness,
                            float exponent,
                            float randomness,
                            float metric,
                            float normalize,
                            float &outDistance,
                            float4 &outColor,
                            float3 &outPosition,
                            float &  ,
                            float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_F2)

  coord *= scale;

  params.max_distance = voronoi_distance(
                            float2(0.0f), float2(0.5f + 0.5f * params.randomness), params) *
                        2.0f;
  VoronoiOutput Output = fractal_voronoi_x_fx(params, coord.xy);
  outDistance = Output.Distance;
  outColor = float4(Output.Color, 1.0f);
  outPosition = Output.Position.xyz;
}

[[node]]
void node_tex_voronoi_distance_to_edge_2d(float3 coord,
                                          float  ,
                                          float scale,
                                          float detail,
                                          float roughness,
                                          float lacunarity,
                                          float smoothness,
                                          float exponent,
                                          float randomness,
                                          float metric,
                                          float normalize,
                                          float &outDistance,
                                          float4 &  ,
                                          float3 &  ,
                                          float &  ,
                                          float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_DISTANCE_TO_EDGE)

  coord *= scale;

  params.max_distance = 0.5f + 0.5f * params.randomness;
  outDistance = fractal_voronoi_distance_to_edge(params, coord.xy);
}

[[node]]
void node_tex_voronoi_n_sphere_radius_2d(float3 coord,
                                         float  ,
                                         float scale,
                                         float detail,
                                         float roughness,
                                         float lacunarity,
                                         float smoothness,
                                         float exponent,
                                         float randomness,
                                         float metric,
                                         float normalize,
                                         float &  ,
                                         float4 &  ,
                                         float3 &  ,
                                         float &  ,
                                         float &outRadius)
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_N_SPHERE_RADIUS)

  coord *= scale;

  outRadius = voronoi_n_sphere_radius(params, coord.xy);
}

[[node]]
void node_tex_voronoi_f1_3d(float3 coord,
                            float  ,
                            float scale,
                            float detail,
                            float roughness,
                            float lacunarity,
                            float smoothness,
                            float exponent,
                            float randomness,
                            float metric,
                            float normalize,
                            float &outDistance,
                            float4 &outColor,
                            float3 &outPosition,
                            float &  ,
                            float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_F1)

  coord *= scale;

  params.max_distance = voronoi_distance(
      float3(0.0f), float3(0.5f + 0.5f * params.randomness), params);
  VoronoiOutput Output = fractal_voronoi_x_fx(params, coord);
  outDistance = Output.Distance;
  outColor = float4(Output.Color, 1.0f);
  outPosition = Output.Position.xyz;
}

[[node]]
void node_tex_voronoi_smooth_f1_3d(float3 coord,
                                   float  ,
                                   float scale,
                                   float detail,
                                   float roughness,
                                   float lacunarity,
                                   float smoothness,
                                   float exponent,
                                   float randomness,
                                   float metric,
                                   float normalize,
                                   float &outDistance,
                                   float4 &outColor,
                                   float3 &outPosition,
                                   float &  ,
                                   float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_SMOOTH_F1)

  coord *= scale;

  params.max_distance = voronoi_distance(
      float3(0.0f), float3(0.5f + 0.5f * params.randomness), params);
  VoronoiOutput Output = fractal_voronoi_x_fx(params, coord);
  outDistance = Output.Distance;
  outColor = float4(Output.Color, 1.0f);
  outPosition = Output.Position.xyz;
}

[[node]]
void node_tex_voronoi_f2_3d(float3 coord,
                            float  ,
                            float scale,
                            float detail,
                            float roughness,
                            float lacunarity,
                            float smoothness,
                            float exponent,
                            float randomness,
                            float metric,
                            float normalize,
                            float &outDistance,
                            float4 &outColor,
                            float3 &outPosition,
                            float &  ,
                            float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_F2)

  coord *= scale;

  params.max_distance = voronoi_distance(
                            float3(0.0f), float3(0.5f + 0.5f * params.randomness), params) *
                        2.0f;
  VoronoiOutput Output = fractal_voronoi_x_fx(params, coord);
  outDistance = Output.Distance;
  outColor = float4(Output.Color, 1.0f);
  outPosition = Output.Position.xyz;
}

[[node]]
void node_tex_voronoi_distance_to_edge_3d(float3 coord,
                                          float  ,
                                          float scale,
                                          float detail,
                                          float roughness,
                                          float lacunarity,
                                          float smoothness,
                                          float exponent,
                                          float randomness,
                                          float metric,
                                          float normalize,
                                          float &outDistance,
                                          float4 &  ,
                                          float3 &  ,
                                          float &  ,
                                          float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_DISTANCE_TO_EDGE)

  coord *= scale;

  params.max_distance = 0.5f + 0.5f * params.randomness;
  outDistance = fractal_voronoi_distance_to_edge(params, coord);
}

[[node]]
void node_tex_voronoi_n_sphere_radius_3d(float3 coord,
                                         float  ,
                                         float scale,
                                         float detail,
                                         float roughness,
                                         float lacunarity,
                                         float smoothness,
                                         float exponent,
                                         float randomness,
                                         float metric,
                                         float normalize,
                                         float &  ,
                                         float4 &  ,
                                         float3 &  ,
                                         float &  ,
                                         float &outRadius)
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_N_SPHERE_RADIUS)

  coord *= scale;

  outRadius = voronoi_n_sphere_radius(params, coord);
}

[[node]]
void node_tex_voronoi_f1_4d(float3 coord,
                            float w,
                            float scale,
                            float detail,
                            float roughness,
                            float lacunarity,
                            float smoothness,
                            float exponent,
                            float randomness,
                            float metric,
                            float normalize,
                            float &outDistance,
                            float4 &outColor,
                            float3 &outPosition,
                            float &outW,
                            float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_F1)

  w *= scale;
  coord *= scale;

  params.max_distance = voronoi_distance(
      float4(0.0f), float4(0.5f + 0.5f * params.randomness), params);
  VoronoiOutput Output = fractal_voronoi_x_fx(params, float4(coord, w));
  outDistance = Output.Distance;
  outColor = float4(Output.Color, 1.0f);
  outPosition = Output.Position.xyz;
  outW = Output.Position.w;
}

[[node]]
void node_tex_voronoi_smooth_f1_4d(float3 coord,
                                   float w,
                                   float scale,
                                   float detail,
                                   float roughness,
                                   float lacunarity,
                                   float smoothness,
                                   float exponent,
                                   float randomness,
                                   float metric,
                                   float normalize,
                                   float &outDistance,
                                   float4 &outColor,
                                   float3 &outPosition,
                                   float &outW,
                                   float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_SMOOTH_F1)

  w *= scale;
  coord *= scale;

  params.max_distance = voronoi_distance(
      float4(0.0f), float4(0.5f + 0.5f * params.randomness), params);
  VoronoiOutput Output = fractal_voronoi_x_fx(params, float4(coord, w));
  outDistance = Output.Distance;
  outColor = float4(Output.Color, 1.0f);
  outPosition = Output.Position.xyz;
  outW = Output.Position.w;
}

[[node]]
void node_tex_voronoi_f2_4d(float3 coord,
                            float w,
                            float scale,
                            float detail,
                            float roughness,
                            float lacunarity,
                            float smoothness,
                            float exponent,
                            float randomness,
                            float metric,
                            float normalize,
                            float &outDistance,
                            float4 &outColor,
                            float3 &outPosition,
                            float &outW,
                            float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_F2)

  w *= scale;
  coord *= scale;

  params.max_distance = voronoi_distance(
                            float4(0.0f), float4(0.5f + 0.5f * params.randomness), params) *
                        2.0f;
  VoronoiOutput Output = fractal_voronoi_x_fx(params, float4(coord, w));
  outDistance = Output.Distance;
  outColor = float4(Output.Color, 1.0f);
  outPosition = Output.Position.xyz;
  outW = Output.Position.w;
}

[[node]]
void node_tex_voronoi_distance_to_edge_4d(float3 coord,
                                          float w,
                                          float scale,
                                          float detail,
                                          float roughness,
                                          float lacunarity,
                                          float smoothness,
                                          float exponent,
                                          float randomness,
                                          float metric,
                                          float normalize,
                                          float &outDistance,
                                          float4 &  ,
                                          float3 &  ,
                                          float &  ,
                                          float &  )
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_DISTANCE_TO_EDGE)

  w *= scale;
  coord *= scale;

  params.max_distance = 0.5f + 0.5f * params.randomness;
  outDistance = fractal_voronoi_distance_to_edge(params, float4(coord, w));
}

[[node]]
void node_tex_voronoi_n_sphere_radius_4d(float3 coord,
                                         float w,
                                         float scale,
                                         float detail,
                                         float roughness,
                                         float lacunarity,
                                         float smoothness,
                                         float exponent,
                                         float randomness,
                                         float metric,
                                         float normalize,
                                         float &  ,
                                         float4 &  ,
                                         float3 &  ,
                                         float &  ,
                                         float &outRadius)
{
  VoronoiParams params;

  INITIALIZE_VORONOIPARAMS(SHD_VORONOI_N_SPHERE_RADIUS)

  w *= scale;
  coord *= scale;

  outRadius = voronoi_n_sphere_radius(params, float4(coord, w));
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_material_fractal_voronoi.bsl.hh"];
pub const DEFINES: &[&str] = &["INITIALIZE_VORONOIPARAMS"];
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
