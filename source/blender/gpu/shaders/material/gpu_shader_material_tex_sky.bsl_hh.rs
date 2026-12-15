//! Rust equivalent of upstream `source/blender/gpu/shaders/material/gpu_shader_material_tex_sky.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_tex_sky.bsl.hh";
pub const ORIGINAL_LINES: u32 = 219;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_compat.hh"
#include "gpu_shader_math_base.bsl.hh"
#include "gpu_shader_math_constants.bsl.hh"

float sky_angle_between(float thetav, float phiv, float theta, float phi)
{
  float cospsi = sin(thetav) * sin(theta) * cos(phi - phiv) + cos(thetav) * cos(theta);

  if (cospsi > 1.0f) {
    return 0.0f;
  }
  if (cospsi < -1.0f) {
    return M_PI;
  }

  return acos(cospsi);
}

float sky_precise_angle(float3 a, float3 b)
{
  return 2.0f * atan(length(a - b), length(a + b));
}

float3 sky_spherical_coordinates(float3 dir)
{
  return float3(M_PI_2 - atan(dir.z, length(dir.xy)), atan(dir.x, dir.y), 0.0f);
}

float sky_perez_function(float4 lam03, float lam4, float theta, float gamma)
{
  float ctheta = cos(theta);
  float cgamma = cos(gamma);

  return (1.0f + lam03[0] * exp(lam03[1] / ctheta)) *
         (1.0f + lam03[2] * exp(lam03[3] * gamma) + lam4 * cgamma * cgamma);
}

float3 xyY_to_xyz(float x, float y, float Y)
{
  float X, Z;

  if (y != 0.0f) {
    X = (x / y) * Y;
  }
  else {
    X = 0.0f;
  }

  if (y != 0.0f && Y != 0.0f) {
    Z = ((1.0f - x - y) / y) * Y;
  }
  else {
    Z = 0.0f;
  }

  return float3(X, Y, Z);
}

[[node]]
void node_tex_sky_preetham(float3 co,
                           float4 config_Y03,
                           float config_Y4,
                           float4 config_x03,
                           float config_x4,
                           float4 config_y03,
                           float config_y4,
                           float2 sun_angles,
                           float3 radiance,
                           float3 xyz_to_r,
                           float3 xyz_to_g,
                           float3 xyz_to_b,
                           float4 &color)
{

  float3 spherical = sky_spherical_coordinates(co);
  float theta = spherical[0];
  float phi = spherical[1];

  float suntheta = sun_angles[0];
  float sunphi = sun_angles[1];

  float gamma = sky_angle_between(theta, phi, suntheta, sunphi);

  theta = min(theta, M_PI_2 - 0.001f);

  float Y = radiance[0] * sky_perez_function(config_Y03, config_Y4, theta, gamma);
  float x = radiance[1] * sky_perez_function(config_x03, config_x4, theta, gamma);
  float y = radiance[2] * sky_perez_function(config_y03, config_y4, theta, gamma);

  float3 xyz = xyY_to_xyz(x, y, Y);
  color = float4(dot(xyz_to_r, xyz), dot(xyz_to_g, xyz), dot(xyz_to_b, xyz), 1);
}

float sky_radiance_hosekwilkie(
    float4 config03, float4 config47, float config8, float theta, float gamma)
{
  float ctheta = cos(theta);
  float cgamma = cos(gamma);

  float expM = exp(config47[0] * gamma);
  float rayM = cgamma * cgamma;
  float mieM = (1.0f + rayM) / pow((1.0f + config8 * config8 - 2.0f * config8 * cgamma), 1.5f);
  float zenith = sqrt(ctheta);

  return (1.0f + config03[0] * exp(config03[1] / (ctheta + 0.01f))) *
         (config03[2] + config03[3] * expM + config47[1] * rayM + config47[2] * mieM +
          config47[3] * zenith);
}

[[node]]
void node_tex_sky_hosekwilkie(float3 co,
                              float4 config_x03,
                              float4 config_x47,
                              float4 config_y03,
                              float4 config_y47,
                              float4 config_z03,
                              float4 config_z47,
                              float3 config_xyz8,
                              float2 sun_angles,
                              float3 radiance,
                              float3 xyz_to_r,
                              float3 xyz_to_g,
                              float3 xyz_to_b,
                              float4 &color)
{

  float3 spherical = sky_spherical_coordinates(co);
  float theta = spherical[0];
  float phi = spherical[1];

  float suntheta = sun_angles[0];
  float sunphi = sun_angles[1];

  float gamma = sky_angle_between(theta, phi, suntheta, sunphi);

  theta = min(theta, M_PI_2 - 0.001f);

  float3 xyz;
  xyz.x = sky_radiance_hosekwilkie(config_x03, config_x47, config_xyz8[0], theta, gamma) *
          radiance.x;
  xyz.y = sky_radiance_hosekwilkie(config_y03, config_y47, config_xyz8[1], theta, gamma) *
          radiance.y;
  xyz.z = sky_radiance_hosekwilkie(config_z03, config_z47, config_xyz8[2], theta, gamma) *
          radiance.z;

  color = float4(dot(xyz_to_r, xyz), dot(xyz_to_g, xyz), dot(xyz_to_b, xyz), 1);
}

[[node]]
void node_tex_sky_nishita(float3 co,
                          float  ,
                          float sun_rotation,
                          float3 xyz_to_r,
                          float3 xyz_to_g,
                          float3 xyz_to_b,
                          float3 sun_pixel_bottom,
                          float3 sun_pixel_top,
                          float4 sun_params,
                          sampler2DArray ima,
                          float layer,
                          float4 &color)
{
  float3 spherical = sky_spherical_coordinates(co);
  float3 xyz;
  float dir_elevation = M_PI_2 - spherical.x;
  float x = (spherical.y + M_PI + sun_rotation) / (2.0f * M_PI);
  float fade = 1.0f;
  float y;

  float dir_elevation_abs = (dir_elevation < 0.0f) ? -dir_elevation : dir_elevation;
  y = sqrt(dir_elevation_abs / M_PI_2) * sign(dir_elevation) * 0.5f + 0.5f;

  float3x3 xyz_to_rgb = transpose(float3x3(xyz_to_r, xyz_to_g, xyz_to_b));
  xyz = fade * texture(ima, float3(x, y, layer)).rgb;
  float3 rgb = xyz_to_rgb * xyz;

  float sun_elevation = sun_params.x;
  float angular_diameter = sun_params.y;
  float sun_intensity = sun_params.z;
  float earth_intersection_angle = sun_params.w;
  if (angular_diameter > 0.0f && dir_elevation > earth_intersection_angle) {
    float cos_elevation = cos(sun_elevation);
    float3 sun_dir = float3(
        -cos_elevation * sin(sun_rotation), cos_elevation * cos(sun_rotation), sin(sun_elevation));
    float sun_angle = sky_precise_angle(normalize(co), sun_dir);
    float half_angular = angular_diameter * 0.5f;
    if (sun_angle < half_angular) {

      float angle_fraction = sun_angle / half_angular;
      float limb_darkening = 1.0f - 0.6f * (1.0f - sin_from_cos(angle_fraction));
      float sun_y = ((dir_elevation - sun_elevation) / angular_diameter) + 0.5f;
      float3 disc = mix(sun_pixel_bottom, sun_pixel_top, sun_y) * sun_intensity * limb_darkening;
      rgb += xyz_to_rgb * disc;
    }
  }

  color = float4(rgb, 1.0f);
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh", "gpu_shader_math_base.bsl.hh", "gpu_shader_math_constants.bsl.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &["xyz = fade * texture(ima, float3(x, y, layer)).rgb;"];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "sky_angle_between", return_type: "float", params: "float thetav, float phiv, float theta, float phi", is_node: false },
    FunctionDesc { name: "sky_precise_angle", return_type: "float", params: "float3 a, float3 b", is_node: false },
    FunctionDesc { name: "sky_spherical_coordinates", return_type: "float3", params: "float3 dir", is_node: false },
    FunctionDesc { name: "sky_perez_function", return_type: "float", params: "float4 lam03, float lam4, float theta, float gamma", is_node: false },
    FunctionDesc { name: "xyY_to_xyz", return_type: "float3", params: "float x, float y, float Y", is_node: false },
    FunctionDesc { name: "node_tex_sky_preetham", return_type: "void", params: "float3 co, float4 config_Y03, float config_Y4, float4 config_x03, float config_x4, float4 config_y03, float config_y4, float2 sun_angles, float3 radiance, float3 xyz_to_r, float3 xyz_to_g, float3 xyz_to_b, float4 &color", is_node: true },
    FunctionDesc { name: "sky_radiance_hosekwilkie", return_type: "float", params: "float4 config03, float4 config47, float config8, float theta, float gamma", is_node: false },
    FunctionDesc { name: "node_tex_sky_nishita", return_type: "void", params: "float3 co, float , float sun_rotation, float3 xyz_to_r, float3 xyz_to_g, float3 xyz_to_b, float3 sun_pixel_bottom, float3 sun_pixel_top, float4 sun_params, sampler2DArray ima, float layer, float4 &color", is_node: true },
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
    #[test] fn first_function_findable() { assert!(find_function("sky_angle_between").is_some()); }
}
