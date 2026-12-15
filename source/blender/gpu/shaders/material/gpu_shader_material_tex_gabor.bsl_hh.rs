//! Rust equivalent of upstream `source/blender/gpu/shaders/material/gpu_shader_material_tex_gabor.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_tex_gabor.bsl.hh";
pub const ORIGINAL_LINES: u32 = 331;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_common_hash.bsl.hh"
#include "gpu_shader_math_constants.bsl.hh"
#include "gpu_shader_math_vector.bsl.hh"

#define SHD_GABOR_TYPE_2D 0.0f
#define SHD_GABOR_TYPE_3D 1.0f

#define IMPULSES_COUNT 8

float2 compute_2d_gabor_kernel(float2 position, float frequency, float orientation)
{
  float distance_squared = length_squared(position);
  float hann_window = 0.5f + 0.5f * cos(M_PI * distance_squared);
  float gaussian_envelop = exp(-M_PI * distance_squared);
  float windowed_gaussian_envelope = gaussian_envelop * hann_window;

  float2 frequency_vector = frequency * float2(cos(orientation), sin(orientation));
  float angle = 2.0f * M_PI * dot(position, frequency_vector);
  float2 phasor = float2(cos(angle), sin(angle));

  return windowed_gaussian_envelope * phasor;
}

float compute_2d_gabor_standard_deviation()
{
  float integral_of_gabor_squared = 0.25f;
  float second_moment = 0.5f;
  return sqrt(IMPULSES_COUNT * second_moment * integral_of_gabor_squared);
}

float2 compute_2d_gabor_noise_cell(
    float2 cell, float2 position, float frequency, float isotropy, float base_orientation)

{
  float2 noise = float2(0.0f);
  for (int i = 0; i < IMPULSES_COUNT; ++i) {

    float3 seed_for_orientation = float3(cell, i * 3);
    float3 seed_for_kernel_center = float3(cell, i * 3 + 1);
    float3 seed_for_weight = float3(cell, i * 3 + 2);

    float random_orientation = (hash_vec3_to_float(seed_for_orientation) - 0.5f) * M_PI;
    float orientation = base_orientation + random_orientation * isotropy;

    float2 kernel_center = hash_vec3_to_vec2(seed_for_kernel_center);
    float2 position_in_kernel_space = position - kernel_center;

    if (length_squared(position_in_kernel_space) >= 1.0f) {
      continue;
    }

    float weight = hash_vec3_to_float(seed_for_weight) < 0.5f ? -1.0f : 1.0f;

    noise += weight * compute_2d_gabor_kernel(position_in_kernel_space, frequency, orientation);
  }
  return noise;
}

float2 compute_2d_gabor_noise(float2 coordinates,
                              float frequency,
                              float isotropy,
                              float base_orientation)
{
  float2 cell_position = floor(coordinates);
  float2 local_position = coordinates - cell_position;

  float2 sum = float2(0.0f);
  for (int j = -1; j <= 1; j++) {
    for (int i = -1; i <= 1; i++) {
      float2 cell_offset = float2(i, j);

      float2 current_cell_position = cell_position + cell_offset;
      float2 position_in_cell_space = local_position - cell_offset;

      sum += compute_2d_gabor_noise_cell(
          current_cell_position, position_in_cell_space, frequency, isotropy, base_orientation);
    }
  }

  return sum;
}

float2 compute_3d_gabor_kernel(float3 position, float frequency, float3 orientation)
{
  float distance_squared = length_squared(position);
  float hann_window = 0.5f + 0.5f * cos(M_PI * distance_squared);
  float gaussian_envelop = exp(-M_PI * distance_squared);
  float windowed_gaussian_envelope = gaussian_envelop * hann_window;

  float3 frequency_vector = frequency * orientation;
  float angle = 2.0f * M_PI * dot(position, frequency_vector);
  float2 phasor = float2(cos(angle), sin(angle));

  return windowed_gaussian_envelope * phasor;
}

float compute_3d_gabor_standard_deviation()
{
  float integral_of_gabor_squared = 1.0f / (4.0f * M_SQRT2);
  float second_moment = 0.5f;
  return sqrt(IMPULSES_COUNT * second_moment * integral_of_gabor_squared);
}

float3 compute_3d_orientation(float3 orientation, float isotropy, float4 seed)
{

  if (isotropy == 0.0f) {
    return orientation;
  }

  float inclination = acos(orientation.z);
  float azimuth = sign(orientation.y) * acos(orientation.x / length(orientation.xy));

  float2 random_angles = hash_vec4_to_vec2(seed) * M_PI;
  inclination += random_angles.x * isotropy;
  azimuth += random_angles.y * isotropy;

  return float3(
      sin(inclination) * cos(azimuth), sin(inclination) * sin(azimuth), cos(inclination));
}

float2 compute_3d_gabor_noise_cell(
    float3 cell, float3 position, float frequency, float isotropy, float3 base_orientation)

{
  float2 noise = float2(0.0f);
  for (int i = 0; i < IMPULSES_COUNT; ++i) {

    float4 seed_for_orientation = float4(cell, i * 3);
    float4 seed_for_kernel_center = float4(cell, i * 3 + 1);
    float4 seed_for_weight = float4(cell, i * 3 + 2);

    float3 orientation = compute_3d_orientation(base_orientation, isotropy, seed_for_orientation);

    float3 kernel_center = hash_vec4_to_vec3(seed_for_kernel_center);
    float3 position_in_kernel_space = position - kernel_center;

    if (length_squared(position_in_kernel_space) >= 1.0f) {
      continue;
    }

    float weight = hash_vec4_to_float(seed_for_weight) < 0.5f ? -1.0f : 1.0f;

    noise += weight * compute_3d_gabor_kernel(position_in_kernel_space, frequency, orientation);
  }
  return noise;
}

float2 compute_3d_gabor_noise(float3 coordinates,
                              float frequency,
                              float isotropy,
                              float3 base_orientation)
{
  float3 cell_position = floor(coordinates);
  float3 local_position = coordinates - cell_position;

  float2 sum = float2(0.0f);
  for (int k = -1; k <= 1; k++) {
    for (int j = -1; j <= 1; j++) {
      for (int i = -1; i <= 1; i++) {
        float3 cell_offset = float3(i, j, k);
        float3 current_cell_position = cell_position + cell_offset;
        float3 position_in_cell_space = local_position - cell_offset;
        sum += compute_3d_gabor_noise_cell(
            current_cell_position, position_in_cell_space, frequency, isotropy, base_orientation);
      }
    }
  }

  return sum;
}

[[node]]
void node_tex_gabor(float3 coordinates,
                    float scale,
                    float frequency,
                    float anisotropy,
                    float orientation_2d,
                    float3 orientation_3d,
                    float type,
                    float &output_value,
                    float &output_phase,
                    float &output_intensity)
{
  float3 scaled_coordinates = coordinates * scale;
  float isotropy = 1.0f - clamp(anisotropy, 0.0f, 1.0f);
  frequency = max(0.001f, frequency);

  float2 phasor = float2(0.0f);
  float standard_deviation = 1.0f;
  if (type == SHD_GABOR_TYPE_2D) {
    phasor = compute_2d_gabor_noise(scaled_coordinates.xy, frequency, isotropy, orientation_2d);
    standard_deviation = compute_2d_gabor_standard_deviation();
  }
  else if (type == SHD_GABOR_TYPE_3D) {
    float3 orientation = normalize(orientation_3d);
    phasor = compute_3d_gabor_noise(scaled_coordinates, frequency, isotropy, orientation);
    standard_deviation = compute_3d_gabor_standard_deviation();
  }

  float normalization_factor = 6.0f * standard_deviation;

  output_value = (phasor.y / normalization_factor) * 0.5f + 0.5f;

  output_phase = (atan(phasor.y, phasor.x) + M_PI) / (2.0f * M_PI);

  output_intensity = length(phasor) / normalization_factor;
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_common_hash.bsl.hh", "gpu_shader_math_constants.bsl.hh", "gpu_shader_math_vector.bsl.hh"];
pub const DEFINES: &[&str] = &["SHD_GABOR_TYPE_2D", "SHD_GABOR_TYPE_3D", "IMPULSES_COUNT"];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "compute_2d_gabor_kernel", return_type: "float2", params: "float2 position, float frequency, float orientation", is_node: false },
    FunctionDesc { name: "compute_2d_gabor_standard_deviation", return_type: "float", params: "", is_node: false },
    FunctionDesc { name: "compute_2d_gabor_noise_cell", return_type: "float2", params: "float2 cell, float2 position, float frequency, float isotropy, float base_orientation", is_node: false },
    FunctionDesc { name: "compute_2d_gabor_noise", return_type: "float2", params: "float2 coordinates, float frequency, float isotropy, float base_orientation", is_node: false },
    FunctionDesc { name: "compute_3d_gabor_kernel", return_type: "float2", params: "float3 position, float frequency, float3 orientation", is_node: false },
    FunctionDesc { name: "compute_3d_gabor_standard_deviation", return_type: "float", params: "", is_node: false },
    FunctionDesc { name: "compute_3d_orientation", return_type: "float3", params: "float3 orientation, float isotropy, float4 seed", is_node: false },
    FunctionDesc { name: "compute_3d_gabor_noise_cell", return_type: "float2", params: "float3 cell, float3 position, float frequency, float isotropy, float3 base_orientation", is_node: false },
    FunctionDesc { name: "compute_3d_gabor_noise", return_type: "float2", params: "float3 coordinates, float frequency, float isotropy, float3 base_orientation", is_node: false },
    FunctionDesc { name: "node_tex_gabor", return_type: "void", params: "float3 coordinates, float scale, float frequency, float anisotropy, float orientation_2d, float3 orientation_3d, float type, float &output_value, float &output_phase, float &output_intensity", is_node: true },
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
    #[test] fn first_function_findable() { assert!(find_function("compute_2d_gabor_kernel").is_some()); }
}
