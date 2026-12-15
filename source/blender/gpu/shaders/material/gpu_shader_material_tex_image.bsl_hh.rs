//! Rust equivalent of upstream `source/blender/gpu/shaders/material/gpu_shader_material_tex_image.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_tex_image.bsl.hh";
pub const ORIGINAL_LINES: u32 = 253;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_bicubic_sampler.bsl.hh"
#include "gpu_shader_material_interface.bsl.hh"
#include "gpu_shader_math_constants.bsl.hh"
#include "gpu_shader_tiled_image_lookup.bsl.hh"

[[node]]
void point_texco_remap_square(float3 vin, float3 &vout)
{
  vout = vin * 2.0f - 1.0f;
}

[[node]]
void point_texco_clamp(float3 vin, sampler2D ima, float3 &vout)
{
  float2 half_texel_size = 0.5f / float2(textureSize(ima, 0).xy);
  vout = clamp(vin, half_texel_size.xyy(), 1.0f - half_texel_size.xyy);
}

[[node]]
void point_map_to_sphere(float3 vin, float3 &vout)
{
  float len = length(vin);
  float v, u;
  if (len > 0.0f) {
    if (vin.x == 0.0f && vin.y == 0.0f) {
      u = 0.0f;
    }
    else {
      u = (1.0f - atan(vin.x, vin.y) / M_PI) / 2.0f;
    }

    v = 1.0f - acos(vin.z / len) / M_PI;
  }
  else {
    v = u = 0.0f;
  }

  vout = float3(u, v, 0.0f);
}

[[node]]
void point_map_to_tube(float3 vin, float3 &vout)
{
  float u, v;
  v = (vin.z + 1.0f) * 0.5f;
  float len = sqrt(vin.x * vin.x + vin.y * vin[1]);
  if (len > 0.0f) {
    u = (1.0f - (atan(vin.x / len, vin.y / len) / M_PI)) * 0.5f;
  }
  else {
    v = u = 0.0f;
  }

  vout = float3(u, v, 0.0f);
}

[[node]]
void node_tex_image_linear(
    float3 co, sampler2D ima, KernelGlobals &kg, float4 &color, float &alpha)
{
#if defined(GPU_FRAGMENT_SHADER) || defined(GLSL_CPP_STUBS)
  float2 dx = gpu_dfdx(co.xy) * texture_lod_bias_get(kg);
  float2 dy = gpu_dfdy(co.xy) * texture_lod_bias_get(kg);

  color = textureGrad(ima, co.xy, dx, dy);
#else
  color = texture(ima, co.xy);
#endif

  alpha = color.a;
}

[[node]]
void node_tex_image_cubic(
    float3 co, sampler2D ima, KernelGlobals &  , float4 &color, float &alpha)
{
  color = texture_bicubic(ima, co.xy);
  alpha = color.a;
}

[[node]]
void tex_box_sample_linear(float3 texco,
                           float3 N,
                           sampler2D ima,
                           KernelGlobals &  ,
                           float4 &color1,
                           float4 &color2,
                           float4 &color3)
{

  float2 uv = texco.yz;
  if (N.x < 0.0f) {
    uv.x = 1.0f - uv.x;
  }
  color1 = texture(ima, uv);

  uv = texco.xz;
  if (N.y > 0.0f) {
    uv.x = 1.0f - uv.x;
  }
  color2 = texture(ima, uv);

  uv = texco.yx;
  if (N.z > 0.0f) {
    uv.x = 1.0f - uv.x;
  }
  color3 = texture(ima, uv);
}

[[node]]
void tex_box_sample_cubic(float3 texco,
                          float3 N,
                          sampler2D ima,
                          KernelGlobals &kg,
                          float4 &color1,
                          float4 &color2,
                          float4 &color3)
{
  float alpha;

  float2 uv = texco.yz;
  if (N.x < 0.0f) {
    uv.x = 1.0f - uv.x;
  }
  node_tex_image_cubic(uv.xyy, ima, kg, color1, alpha);

  uv = texco.xz;
  if (N.y > 0.0f) {
    uv.x = 1.0f - uv.x;
  }
  node_tex_image_cubic(uv.xyy, ima, kg, color2, alpha);

  uv = texco.yx;
  if (N.z > 0.0f) {
    uv.x = 1.0f - uv.x;
  }
  node_tex_image_cubic(uv.xyy, ima, kg, color3, alpha);
}

[[node]]
void tex_box_blend(float3 N,
                   float4 color1,
                   float4 color2,
                   float4 color3,
                   float blend,
                   float4 &color,
                   float &alpha)
{

  N = abs(N);
  N /= dot(N, float3(1.0f));

  float limit = 0.5f + 0.5f * blend;

  float3 weight;
  weight = N.xyz / (N.xyx + N.yzz);
  weight = clamp((weight - 0.5f * (1.0f - blend)) / max(1e-8f, blend), 0.0f, 1.0f);

  if (N.z < (1.0f - limit) * (N.y + N.x)) {
    weight.z = 0.0f;
    weight.y = 1.0f - weight.x;
  }
  else if (N.x < (1.0f - limit) * (N.y + N.z)) {
    weight.x = 0.0f;
    weight.z = 1.0f - weight.y;
  }
  else if (N.y < (1.0f - limit) * (N.x + N.z)) {
    weight.y = 0.0f;
    weight.x = 1.0f - weight.z;
  }
  else {

    weight = ((2.0f - limit) * N + (limit - 1.0f)) / max(1e-8f, blend);
  }

  color = weight.x * color1 + weight.y * color2 + weight.z * color3;
  alpha = color.a;
}

[[node]]
void node_tex_image_empty(float3  , float4 &color, float &alpha)
{
  color = float4(0.0f);
  alpha = 1.0f;
}

[[node]]
void node_tex_tile_linear(
    float3 co, sampler2DArray ima, sampler1DArray map, float4 &color, float &alpha)
{
  if (tiled_image_lookup(co, ima, map)) {
    color = texture(ima, co);
  }
  else {
    color = float4(1.0f, 0.0f, 1.0f, 1.0f);
  }

  alpha = color.a;
}

[[node]]
void node_tex_tile_cubic(
    float3 co, sampler2DArray ima, sampler1DArray map, float4 &color, float &alpha)
{
  if (tiled_image_lookup(co, ima, map)) {
    float2 tex_size = float2(textureSize(ima, 0).xy);

    co.xy *= tex_size;

    float2 tc = floor(co.xy - 0.5f) + 0.5f;
    float2 w0, w1, w2, w3;
    cubic_bspline_coefficients(co.xy - tc, w0, w1, w2, w3);

    float2 s0 = w0 + w1;
    float2 s1 = w2 + w3;

    float2 f0 = w1 / (w0 + w1);
    float2 f1 = w3 / (w2 + w3);

    float4 final_co;
    final_co.xy = tc - 1.0f + f0;
    final_co.zw = tc + 1.0f + f1;
    final_co /= tex_size.xyxy;

    color = textureLod(ima, float3(final_co.xy, co.z), 0.0f) * s0.x * s0.y;
    color += textureLod(ima, float3(final_co.zy, co.z), 0.0f) * s1.x * s0.y;
    color += textureLod(ima, float3(final_co.xw, co.z), 0.0f) * s0.x * s1.y;
    color += textureLod(ima, float3(final_co.zw, co.z), 0.0f) * s1.x * s1.y;
  }
  else {
    color = float4(1.0f, 0.0f, 1.0f, 1.0f);
  }

  alpha = color.a;
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_bicubic_sampler.bsl.hh", "gpu_shader_material_interface.bsl.hh", "gpu_shader_math_constants.bsl.hh", "gpu_shader_tiled_image_lookup.bsl.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &["float2 half_texel_size = 0.5f / float2(textureSize(ima, 0).xy);", "float2 dx = gpu_dfdx(co.xy) * texture_lod_bias_get(kg);", "float2 dy = gpu_dfdy(co.xy) * texture_lod_bias_get(kg);", "color = textureGrad(ima, co.xy, dx, dy);", "color = texture(ima, co.xy);", "color = texture_bicubic(ima, co.xy);", "color1 = texture(ima, uv);", "color2 = texture(ima, uv);", "color3 = texture(ima, uv);", "color = texture(ima, co);", "float2 tex_size = float2(textureSize(ima, 0).xy);", "color = textureLod(ima, float3(final_co.xy, co.z), 0.0f) * s0.x * s0.y;", "color += textureLod(ima, float3(final_co.zy, co.z), 0.0f) * s1.x * s0.y;", "color += textureLod(ima, float3(final_co.xw, co.z), 0.0f) * s0.x * s1.y;", "color += textureLod(ima, float3(final_co.zw, co.z), 0.0f) * s1.x * s1.y;"];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "point_texco_remap_square", return_type: "void", params: "float3 vin, float3 &vout", is_node: true },
    FunctionDesc { name: "point_texco_clamp", return_type: "void", params: "float3 vin, sampler2D ima, float3 &vout", is_node: true },
    FunctionDesc { name: "point_map_to_sphere", return_type: "void", params: "float3 vin, float3 &vout", is_node: true },
    FunctionDesc { name: "point_map_to_tube", return_type: "void", params: "float3 vin, float3 &vout", is_node: true },
    FunctionDesc { name: "node_tex_image_linear", return_type: "void", params: "float3 co, sampler2D ima, KernelGlobals &kg, float4 &color, float &alpha", is_node: true },
    FunctionDesc { name: "node_tex_image_cubic", return_type: "void", params: "float3 co, sampler2D ima, KernelGlobals & , float4 &color, float &alpha", is_node: true },
    FunctionDesc { name: "tex_box_sample_linear", return_type: "void", params: "float3 texco, float3 N, sampler2D ima, KernelGlobals & , float4 &color1, float4 &color2, float4 &color3", is_node: true },
    FunctionDesc { name: "tex_box_sample_cubic", return_type: "void", params: "float3 texco, float3 N, sampler2D ima, KernelGlobals &kg, float4 &color1, float4 &color2, float4 &color3", is_node: true },
    FunctionDesc { name: "tex_box_blend", return_type: "void", params: "float3 N, float4 color1, float4 color2, float4 color3, float blend, float4 &color, float &alpha", is_node: true },
    FunctionDesc { name: "node_tex_image_empty", return_type: "void", params: "float3 , float4 &color, float &alpha", is_node: true },
    FunctionDesc { name: "node_tex_tile_linear", return_type: "void", params: "float3 co, sampler2DArray ima, sampler1DArray map, float4 &color, float &alpha", is_node: true },
    FunctionDesc { name: "node_tex_tile_cubic", return_type: "void", params: "float3 co, sampler2DArray ima, sampler1DArray map, float4 &color, float &alpha", is_node: true },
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
    #[test] fn first_function_findable() { assert!(find_function("point_texco_remap_square").is_some()); }
}
