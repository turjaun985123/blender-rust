//! Rust equivalent of upstream `source/blender/gpu/shaders/nodes/gpu_shader_common_curves.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/nodes/gpu_shader_common_curves.bsl.hh";
pub const ORIGINAL_LINES: u32 = 362;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_compat.hh"

float4 white_balance(float4 color, float4 black_level, float4 white_level)
{
  float4 range = max(white_level - black_level, float4(1e-5f));
  return (color - black_level) / range;
}

float extrapolate_if_needed(float parameter, float value, float start_slope, float end_slope)
{
  if (parameter < 0.0f) {
    return value + parameter * start_slope;
  }

  if (parameter > 1.0f) {
    return value + (parameter - 1.0f) * end_slope;
  }

  return value;
}

float3 extrapolate_if_needed(float3 parameters,
                             float3 values,
                             float3 start_slopes,
                             float3 end_slopes)
{
  float3 end_or_zero_slopes = mix(float3(0.0f), end_slopes, greaterThan(parameters, float3(1.0f)));
  float3 slopes = mix(end_or_zero_slopes, start_slopes, lessThan(parameters, float3(0.0f)));
  parameters = parameters - mix(float3(0.0f), float3(1.0f), greaterThan(parameters, float3(1.0f)));
  return values + parameters * slopes;
}

float compute_curve_map_coordinates(float parameter)
{

  float sampler_offset = 0.5f / 257.0f;
  float sampler_scale = 1.0f - (1.0f / 257.0f);
  return parameter * sampler_scale + sampler_offset;
}

float3 compute_curve_map_coordinates(float3 parameters)
{
  float sampler_offset = 0.5f / 257.0f;
  float sampler_scale = 1.0f - (1.0f / 257.0f);
  return parameters * sampler_scale + sampler_offset;
}

[[node]]
void curves_combined_rgb(float factor,
                         float4 color,
                         float4 black_level,
                         float4 white_level,
                         sampler1DArray curve_map,
                         const float layer,
                         float4 range_minimums,
                         float4 range_dividers,
                         float4 start_slopes,
                         float4 end_slopes,
                         float4 &result)
{
  float4 balanced = white_balance(color, black_level, white_level);

  float3 parameters = (balanced.rgb - range_minimums.aaa) * range_dividers.aaa;
  float3 coordinates = compute_curve_map_coordinates(parameters);
  result.r = texture(curve_map, float2(coordinates.x, layer)).a;
  result.g = texture(curve_map, float2(coordinates.y, layer)).a;
  result.b = texture(curve_map, float2(coordinates.z, layer)).a;

  result.rgb = extrapolate_if_needed(parameters, result.rgb, start_slopes.aaa, end_slopes.aaa);

  parameters = (result.rgb - range_minimums.rgb) * range_dividers.rgb;
  coordinates = compute_curve_map_coordinates(parameters);
  result.r = texture(curve_map, float2(coordinates.r, layer)).r;
  result.g = texture(curve_map, float2(coordinates.g, layer)).g;
  result.b = texture(curve_map, float2(coordinates.b, layer)).b;

  result.rgb = extrapolate_if_needed(parameters, result.rgb, start_slopes.rgb, end_slopes.rgb);

  result.a = color.a;

  result = mix(color, result, factor);
}

[[node]]
void curves_combined_rgb_compositor(float4 color,
                                    float factor,
                                    float4 black_level,
                                    float4 white_level,
                                    sampler1DArray curve_map,
                                    const float layer,
                                    float4 range_minimums,
                                    float4 range_dividers,
                                    float4 start_slopes,
                                    float4 end_slopes,
                                    float4 &result)
{
  curves_combined_rgb(factor,
                      color,
                      black_level,
                      white_level,
                      curve_map,
                      layer,
                      range_minimums,
                      range_dividers,
                      start_slopes,
                      end_slopes,
                      result);
}

[[node]]
void curves_combined_only(float factor,
                          float4 color,
                          float4 black_level,
                          float4 white_level,
                          sampler1DArray curve_map,
                          const float layer,
                          float range_minimum,
                          float range_divider,
                          float start_slope,
                          float end_slope,
                          float4 &result)
{
  float4 balanced = white_balance(color, black_level, white_level);

  float3 parameters = (balanced.rgb - float3(range_minimum)) * float3(range_divider);
  float3 coordinates = compute_curve_map_coordinates(parameters);
  result.r = texture(curve_map, float2(coordinates.x, layer)).a;
  result.g = texture(curve_map, float2(coordinates.y, layer)).a;
  result.b = texture(curve_map, float2(coordinates.z, layer)).a;

  result.rgb = extrapolate_if_needed(
      parameters, result.rgb, float3(start_slope), float3(end_slope));

  result.a = color.a;

  result = mix(color, result, factor);
}

[[node]]
void curves_combined_only_compositor(float4 color,
                                     float factor,
                                     float4 black_level,
                                     float4 white_level,
                                     sampler1DArray curve_map,
                                     const float layer,
                                     float range_minimum,
                                     float range_divider,
                                     float start_slope,
                                     float end_slope,
                                     float4 &result)
{
  curves_combined_only(factor,
                       color,
                       black_level,
                       white_level,
                       curve_map,
                       layer,
                       range_minimum,
                       range_divider,
                       start_slope,
                       end_slope,
                       result);
}

[[node]]
void curves_film_like(float factor,
                      float4 color,
                      float4 black_level,
                      float4 white_level,
                      sampler1DArray curve_map,
                      const float layer,
                      float range_minimum,
                      float range_divider,
                      float start_slope,
                      float end_slope,
                      float4 &result)
{
  float4 balanced = white_balance(color, black_level, white_level);

  float minimum = min(balanced.r, min(balanced.g, balanced.b));
  float maximum = max(balanced.r, max(balanced.g, balanced.b));
  float median = max(min(balanced.r, balanced.g), min(balanced.b, max(balanced.r, balanced.g)));

  float min_parameter = (minimum - range_minimum) * range_divider;
  float max_parameter = (maximum - range_minimum) * range_divider;
  float min_coordinates = compute_curve_map_coordinates(min_parameter);
  float max_coordinates = compute_curve_map_coordinates(max_parameter);
  float new_min = texture(curve_map, float2(min_coordinates, layer)).a;
  float new_max = texture(curve_map, float2(max_coordinates, layer)).a;

  new_min = extrapolate_if_needed(min_parameter, new_min, start_slope, end_slope);
  new_max = extrapolate_if_needed(max_parameter, new_max, start_slope, end_slope);

  float scaling_ratio = (new_max - new_min) / (maximum - minimum);
  float new_median = new_min + (median - minimum) * scaling_ratio;

  bool3 channel_is_min = equal(balanced.rgb, float3(minimum));
  float3 median_or_min = mix(float3(new_median), float3(new_min), channel_is_min);
  bool3 channel_is_max = equal(balanced.rgb, float3(maximum));
  result.rgb = mix(median_or_min, float3(new_max), channel_is_max);

  result.a = color.a;

  result = mix(color, result, clamp(factor, 0.0f, 1.0f));
}

[[node]]
void curves_film_like_compositor(float4 color,
                                 float factor,
                                 float4 black_level,
                                 float4 white_level,
                                 sampler1DArray curve_map,
                                 const float layer,
                                 float range_minimum,
                                 float range_divider,
                                 float start_slope,
                                 float end_slope,
                                 float4 &result)
{
  curves_film_like(factor,
                   color,
                   black_level,
                   white_level,
                   curve_map,
                   layer,
                   range_minimum,
                   range_divider,
                   start_slope,
                   end_slope,
                   result);
}

[[node]]
void curves_vector(float3 vector,
                   sampler1DArray curve_map,
                   const float layer,
                   float3 range_minimums,
                   float3 range_dividers,
                   float3 start_slopes,
                   float3 end_slopes,
                   float3 &result)
{

  float3 parameters = (vector - range_minimums) * range_dividers;
  float3 coordinates = compute_curve_map_coordinates(parameters);
  result.x = texture(curve_map, float2(coordinates.x, layer)).x;
  result.y = texture(curve_map, float2(coordinates.y, layer)).y;
  result.z = texture(curve_map, float2(coordinates.z, layer)).z;

  result = extrapolate_if_needed(parameters, result, start_slopes, end_slopes);
}

[[node]]
void curves_vector_mixed(float factor,
                         float3 vector,
                         sampler1DArray curve_map,
                         const float layer,
                         float3 range_minimums,
                         float3 range_dividers,
                         float3 start_slopes,
                         float3 end_slopes,
                         float3 &result)
{
  curves_vector(
      vector, curve_map, layer, range_minimums, range_dividers, start_slopes, end_slopes, result);
  result = mix(vector, result, factor);
}

[[node]]
void curves_float(float value,
                  sampler1DArray curve_map,
                  const float layer,
                  float range_minimum,
                  float range_divider,
                  float start_slope,
                  float end_slope,
                  float &result)
{

  float parameter = (value - range_minimum) * range_divider;
  float coordinates = compute_curve_map_coordinates(parameter);
  result = texture(curve_map, float2(coordinates, layer)).x;

  result = extrapolate_if_needed(parameter, result, start_slope, end_slope);
}

[[node]]
void curves_float_mixed(float factor,
                        float value,
                        sampler1DArray curve_map,
                        const float layer,
                        float range_minimum,
                        float range_divider,
                        float start_slope,
                        float end_slope,
                        float &result)
{
  curves_float(
      value, curve_map, layer, range_minimum, range_divider, start_slope, end_slope, result);
  result = mix(value, result, factor);
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &["float sampler_offset = 0.5f / 257.0f;", "float sampler_scale = 1.0f - (1.0f / 257.0f);", "return parameter * sampler_scale + sampler_offset;", "return parameters * sampler_scale + sampler_offset;", "result.r = texture(curve_map, float2(coordinates.x, layer)).a;", "result.g = texture(curve_map, float2(coordinates.y, layer)).a;", "result.b = texture(curve_map, float2(coordinates.z, layer)).a;", "result.r = texture(curve_map, float2(coordinates.r, layer)).r;", "result.g = texture(curve_map, float2(coordinates.g, layer)).g;", "result.b = texture(curve_map, float2(coordinates.b, layer)).b;", "float new_min = texture(curve_map, float2(min_coordinates, layer)).a;", "float new_max = texture(curve_map, float2(max_coordinates, layer)).a;", "result.x = texture(curve_map, float2(coordinates.x, layer)).x;", "result.y = texture(curve_map, float2(coordinates.y, layer)).y;", "result.z = texture(curve_map, float2(coordinates.z, layer)).z;", "result = texture(curve_map, float2(coordinates, layer)).x;"];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "white_balance", return_type: "float4", params: "float4 color, float4 black_level, float4 white_level", is_node: false },
    FunctionDesc { name: "extrapolate_if_needed", return_type: "float", params: "float parameter, float value, float start_slope, float end_slope", is_node: false },
    FunctionDesc { name: "extrapolate_if_needed", return_type: "float3", params: "float3 parameters, float3 values, float3 start_slopes, float3 end_slopes", is_node: false },
    FunctionDesc { name: "compute_curve_map_coordinates", return_type: "float", params: "float parameter", is_node: false },
    FunctionDesc { name: "compute_curve_map_coordinates", return_type: "float3", params: "float3 parameters", is_node: false },
    FunctionDesc { name: "curves_combined_rgb", return_type: "void", params: "float factor, float4 color, float4 black_level, float4 white_level, sampler1DArray curve_map, const float layer, float4 range_minimums, float4 range_dividers, float4 start_slopes, float4 end_slopes, float4 &result", is_node: true },
    FunctionDesc { name: "curves_combined_rgb_compositor", return_type: "void", params: "float4 color, float factor, float4 black_level, float4 white_level, sampler1DArray curve_map, const float layer, float4 range_minimums, float4 range_dividers, float4 start_slopes, float4 end_slopes, float4 &result", is_node: true },
    FunctionDesc { name: "curves_combined_only", return_type: "void", params: "float factor, float4 color, float4 black_level, float4 white_level, sampler1DArray curve_map, const float layer, float range_minimum, float range_divider, float start_slope, float end_slope, float4 &result", is_node: true },
    FunctionDesc { name: "curves_combined_only_compositor", return_type: "void", params: "float4 color, float factor, float4 black_level, float4 white_level, sampler1DArray curve_map, const float layer, float range_minimum, float range_divider, float start_slope, float end_slope, float4 &result", is_node: true },
    FunctionDesc { name: "curves_film_like", return_type: "void", params: "float factor, float4 color, float4 black_level, float4 white_level, sampler1DArray curve_map, const float layer, float range_minimum, float range_divider, float start_slope, float end_slope, float4 &result", is_node: true },
    FunctionDesc { name: "curves_film_like_compositor", return_type: "void", params: "float4 color, float factor, float4 black_level, float4 white_level, sampler1DArray curve_map, const float layer, float range_minimum, float range_divider, float start_slope, float end_slope, float4 &result", is_node: true },
    FunctionDesc { name: "curves_vector", return_type: "void", params: "float3 vector, sampler1DArray curve_map, const float layer, float3 range_minimums, float3 range_dividers, float3 start_slopes, float3 end_slopes, float3 &result", is_node: true },
    FunctionDesc { name: "curves_vector_mixed", return_type: "void", params: "float factor, float3 vector, sampler1DArray curve_map, const float layer, float3 range_minimums, float3 range_dividers, float3 start_slopes, float3 end_slopes, float3 &result", is_node: true },
    FunctionDesc { name: "curves_float", return_type: "void", params: "float value, sampler1DArray curve_map, const float layer, float range_minimum, float range_divider, float start_slope, float end_slope, float &result", is_node: true },
    FunctionDesc { name: "curves_float_mixed", return_type: "void", params: "float factor, float value, sampler1DArray curve_map, const float layer, float range_minimum, float range_divider, float start_slope, float end_slope, float &result", is_node: true },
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
    #[test] fn first_function_findable() { assert!(find_function("white_balance").is_some()); }
}
