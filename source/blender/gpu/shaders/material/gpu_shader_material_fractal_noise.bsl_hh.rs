//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_fractal_noise.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_fractal_noise.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 187;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full gradient-noise/voronoi field evaluation not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_material_noise.bsl.hh"

template<typename T>
float noise_fbm(T co,
                float detail,
                float roughness,
                float lacunarity,
                float ,
                float ,
                bool normalize)
{
  T p = co;
  float fscale = 1.0f;
  float amp = 1.0f;
  float maxamp = 0.0f;
  float sum = 0.0f;

  for (int i = 0; i <= int(detail); i++) {
    float t = snoise(fscale * p);
    sum += t * amp;
    maxamp += amp;
    amp *= roughness;
    fscale *= lacunarity;
  }
  float rmd = detail - floor(detail);
  if (rmd != 0.0f) {
    float t = snoise(fscale * p);
    float sum2 = sum + t * amp;
    return normalize ? mix(0.5f * sum / maxamp + 0.5f, 0.5f * sum2 / (maxamp + amp) + 0.5f, rmd) :
                       mix(sum, sum2, rmd);
  }
  return normalize ? 0.5f * sum / maxamp + 0.5f : sum;
}

template float noise_fbm<float>(float, float, float, float, float, float, bool);
template float noise_fbm<float2>(float2, float, float, float, float, float, bool);
template float noise_fbm<float3>(float3, float, float, float, float, float, bool);
template float noise_fbm<float4>(float4, float, float, float, float, float, bool);

template<typename T>
float noise_multi_fractal(T co,
                          float detail,
                          float roughness,
                          float lacunarity,
                          float ,
                          float ,
                          bool )
{
  T p = co;
  float value = 1.0f;
  float pwr = 1.0f;

  for (int i = 0; i <= int(detail); i++) {
    value *= (pwr * snoise(p) + 1.0f);
    pwr *= roughness;
    p *= lacunarity;
  }

  float rmd = detail - floor(detail);
  if (rmd != 0.0f) {
    value *= (rmd * pwr * snoise(p) + 1.0f);
  }

  return value;
}

template float noise_multi_fractal<float>(float, float, float, float, float, float, bool);
template float noise_multi_fractal<float2>(float2, float, float, float, float, float, bool);
template float noise_multi_fractal<float3>(float3, float, float, float, float, float, bool);
template float noise_multi_fractal<float4>(float4, float, float, float, float, float, bool);

template<typename T>
float noise_hetero_terrain(T co,
                           float detail,
                           float roughness,
                           float lacunarity,
                           float offset,
                           float ,
                           bool )
{
  T p = co;
  float pwr = roughness;

  float value = offset + snoise(p);
  p *= lacunarity;

  for (int i = 1; i <= int(detail); i++) {
    float increment = (snoise(p) + offset) * pwr * value;
    value += increment;
    pwr *= roughness;
    p *= lacunarity;
  }

  float rmd = detail - floor(detail);
  if (rmd != 0.0f) {
    float increment = (snoise(p) + offset) * pwr * value;
    value += rmd * increment;
  }

  return value;
}

template float noise_hetero_terrain<float>(float, float, float, float, float, float, bool);
template float noise_hetero_terrain<float2>(float2, float, float, float, float, float, bool);
template float noise_hetero_terrain<float3>(float3, float, float, float, float, float, bool);
template float noise_hetero_terrain<float4>(float4, float, float, float, float, float, bool);

template<typename T>
float noise_hybrid_multi_fractal(T co,
                                 float detail,
                                 float roughness,
                                 float lacunarity,
                                 float offset,
                                 float gain,
                                 bool )
{
  T p = co;
  float pwr = 1.0f;
  float value = 0.0f;
  float weight = 1.0f;

  for (int i = 0; (weight > 0.001f) && (i <= int(detail)); i++) {
    weight = min(weight, 1.0f);

    float signal = (snoise(p) + offset) * pwr;
    pwr *= roughness;
    value += weight * signal;
    weight *= gain * signal;
    p *= lacunarity;
  }

  float rmd = detail - floor(detail);
  if ((rmd != 0.0f) && (weight > 0.001f)) {
    weight = min(weight, 1.0f);
    float signal = (snoise(p) + offset) * pwr;
    value += rmd * weight * signal;
  }

  return value;
}

template float noise_hybrid_multi_fractal<float>(float, float, float, float, float, float, bool);
template float noise_hybrid_multi_fractal<float2>(float2, float, float, float, float, float, bool);
template float noise_hybrid_multi_fractal<float3>(float3, float, float, float, float, float, bool);
template float noise_hybrid_multi_fractal<float4>(float4, float, float, float, float, float, bool);

template<typename T>
float noise_ridged_multi_fractal(T co,
                                 float detail,
                                 float roughness,
                                 float lacunarity,
                                 float offset,
                                 float gain,
                                 bool )
{
  T p = co;
  float pwr = roughness;

  float signal = offset - abs(snoise(p));
  signal *= signal;
  float value = signal;
  float weight = 1.0f;

  for (int i = 1; i <= int(detail); i++) {
    p *= lacunarity;
    weight = clamp(signal * gain, 0.0f, 1.0f);
    signal = offset - abs(snoise(p));
    signal *= signal;
    signal *= weight;
    value += signal * pwr;
    pwr *= roughness;
  }

  return value;
}

template float noise_ridged_multi_fractal<float>(float, float, float, float, float, float, bool);
template float noise_ridged_multi_fractal<float2>(float2, float, float, float, float, float, bool);
template float noise_ridged_multi_fractal<float3>(float3, float, float, float, float, float, bool);
template float noise_ridged_multi_fractal<float4>(float4, float, float, float, float, float, bool);
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_material_noise.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[];

/// One declared function in the embedded source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDesc {
    pub name: &'static str,
    pub return_type: &'static str,
    pub params: &'static str,
    pub attributes: &'static str,
}

pub const FUNCTIONS: &[FunctionDesc] = &[];

/// CPU mirror helpers shared by the shader math in this file.
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn saturate(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn stepf(edge: f32, x: f32) -> f32 { if x < edge { 0.0 } else { 1.0 } }
pub fn smoothstepf(e0: f32, e1: f32, x: f32) -> f32 {
    let t = saturate((x - e0) / (e1 - e0));
    t * t * (3.0 - 2.0 * t)
}
pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
pub fn dot3(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn length3(a: Vec3) -> f32 { dot3(a, a).sqrt() }
pub fn normalize3(a: Vec3) -> Vec3 {
    let l = length3(a);
    if l == 0.0 { [0.0; 3] } else { [a[0]/l, a[1]/l, a[2]/l] }
}
pub fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn mix3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}
pub fn mix4(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t), mixf(a[3],b[3],t)]
}
/// Look up a declared function descriptor by name.
pub fn function_named(name: &str) -> Option<&'static FunctionDesc> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
/// Whether the embedded source declares the given stage attribute.
pub fn has_stage(stage: &str) -> bool { STAGES.contains(&stage) }


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_source_present() {
        assert!(!SHADER_SOURCE.trim().is_empty());
        assert!(ORIGINAL_LINES > 0);
    }

    #[test]
    fn cpu_helpers_behave() {
        assert_eq!(clampf(2.0, 0.0, 1.0), 1.0);
        assert_eq!(mixf(0.0, 10.0, 0.25), 2.5);
        assert_eq!(stepf(0.5, 0.5), 1.0);
        assert!((smoothstepf(0.0, 1.0, 0.5) - 0.5).abs() < 1e-6);
        assert!((length3([3.0, 4.0, 0.0]) - 5.0).abs() < 1e-6);
        assert_eq!(cross3([1.0,0.0,0.0],[0.0,1.0,0.0]), [0.0,0.0,1.0]);
    }

    #[test]
    fn descriptors_consistent() {
        for f in FUNCTIONS {
            assert!(!f.name.is_empty());
            assert!(function_named(f.name).is_some());
        }
        for s in STAGES {
            assert!(has_stage(s));
        }
    }
}

