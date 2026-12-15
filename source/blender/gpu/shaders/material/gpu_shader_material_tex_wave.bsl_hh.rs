//! Rust equivalent of upstream `source/blender/gpu/shaders/material/gpu_shader_material_tex_wave.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_tex_wave.bsl.hh";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_material_fractal_noise.bsl.hh"

float calc_wave(float3 p,
                float distortion,
                float detail,
                float detail_scale,
                float detail_roughness,
                float phase,
                int wave_type,
                int bands_dir,
                int rings_dir,
                int wave_profile)
{

  p = (p + 0.000001f) * 0.999999f;

  float n;

  if (wave_type == 0) {
    if (bands_dir == 0) {
      n = p.x * 20.0f;
    }
    else if (bands_dir == 1) {
      n = p.y * 20.0f;
    }
    else if (bands_dir == 2) {
      n = p.z * 20.0f;
    }
    else {
      n = (p.x + p.y + p.z) * 10.0f;
    }
  }
  else {
    float3 rp = p;
    if (rings_dir == 0) {
      rp *= float3(0.0f, 1.0f, 1.0f);
    }
    else if (rings_dir == 1) {
      rp *= float3(1.0f, 0.0f, 1.0f);
    }
    else if (rings_dir == 2) {
      rp *= float3(1.0f, 1.0f, 0.0f);
    }

    n = length(rp) * 20.0f;
  }

  n += phase;

  if (distortion != 0.0f) {
    n += distortion *
         (noise_fbm(p * detail_scale, detail, detail_roughness, 2.0f, 0.0f, 0.0f, true) * 2.0f -
          1.0f);
  }

  if (wave_profile == 0) {
    return 0.5f + 0.5f * sin(n - M_PI_2);
  }
  if (wave_profile == 1) {
    n /= 2.0f * M_PI;
    return n - floor(n);
  }

  n /= 2.0f * M_PI;
  return abs(n - floor(n + 0.5f)) * 2.0f;
}

[[node]]
void node_tex_wave(float3 co,
                   float scale,
                   float distortion,
                   float detail,
                   float detail_scale,
                   float detail_roughness,
                   float phase,
                   float wave_type,
                   float bands_dir,
                   float rings_dir,
                   float wave_profile,
                   float4 &color,
                   float &fac)
{
  float f;
  f = calc_wave(co * scale,
                distortion,
                detail,
                detail_scale,
                detail_roughness,
                phase,
                int(wave_type),
                int(bands_dir),
                int(rings_dir),
                int(wave_profile));

  color = float4(f, f, f, 1.0f);
  fac = f;
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_material_fractal_noise.bsl.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "calc_wave", return_type: "float", params: "float3 p, float distortion, float detail, float detail_scale, float detail_roughness, float phase, int wave_type, int bands_dir, int rings_dir, int wave_profile", is_node: false },
    FunctionDesc { name: "node_tex_wave", return_type: "void", params: "float3 co, float scale, float distortion, float detail, float detail_scale, float detail_roughness, float phase, float wave_type, float bands_dir, float rings_dir, float wave_profile, float4 &color, float &fac", is_node: true },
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
pub fn cpu_wave_bands(p: Vec3, scale: f32, distortion: f32) -> f32 { let v=(p[0]*scale+distortion).sin()*0.5+0.5; v }
pub fn cpu_wave_rings(p: Vec3, scale: f32) -> f32 { (length3(p)*scale).sin()*0.5+0.5 }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn descriptor_consistent() { let d=descriptor(); assert_eq!(d.source_len, SHADER_SOURCE.len()); assert_eq!(d.function_count, FUNCTIONS.len()); assert!(!SHADER_SOURCE.is_empty()); }
    #[test] fn cpu_helpers() { assert_eq!(saturate(2.0),1.0); assert_eq!(mix(0.0,10.0,0.25),2.5); assert_eq!(dot3([1.0,2.0,3.0],[4.0,5.0,6.0]),32.0); assert!((length3([3.0,4.0,0.0])-5.0).abs()<1e-6); let h=hash_f32(42); assert!((0.0..1.0).contains(&h)); }
    #[test] fn first_function_findable() { assert!(find_function("calc_wave").is_some()); }
}
