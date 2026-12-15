//! Rust equivalent of upstream `source/blender/gpu/shaders/material/gpu_shader_material_tex_gradient.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_tex_gradient.bsl.hh";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_compat.hh"
#include "gpu_shader_math_constants.bsl.hh"

float calc_gradient(float3 p, int gradient_type)
{
  float x, y, z;
  x = p.x;
  y = p.y;
  z = p.z;
  if (gradient_type == 0) {
    return x;
  }
  if (gradient_type == 1) {
    float r = max(x, 0.0f);
    return r * r;
  }
  if (gradient_type == 2) {
    float r = min(max(x, 0.0f), 1.0f);
    float t = r * r;
    return (3.0f * t - 2.0f * t * r);
  }
  if (gradient_type == 3) {
    return (x + y) * 0.5f;
  }
  if (gradient_type == 4) {
    return atan(y, x) / (M_PI * 2) + 0.5f;
  }

  float r = max(0.999999f - sqrt(x * x + y * y + z * z), 0.0f);
  if (gradient_type == 5) {
    return r * r;
  }
  if (gradient_type == 6) {
    return r;
  }
  return 0.0f;
}

[[node]]
void node_tex_gradient(float3 co, float gradient_type, float4 &color, float &fac)
{
  float f = calc_gradient(co, int(gradient_type));
  f = clamp(f, 0.0f, 1.0f);

  color = float4(f, f, f, 1.0f);
  fac = f;
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh", "gpu_shader_math_constants.bsl.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "calc_gradient", return_type: "float", params: "float3 p, int gradient_type", is_node: false },
    FunctionDesc { name: "node_tex_gradient", return_type: "void", params: "float3 co, float gradient_type, float4 &color, float &fac", is_node: true },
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
pub fn cpu_gradient_linear(p: Vec3) -> f32 { saturate(p[0]) }
pub fn cpu_gradient_spherical(p: Vec3) -> f32 { saturate(1.0-length3(p)) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn descriptor_consistent() { let d=descriptor(); assert_eq!(d.source_len, SHADER_SOURCE.len()); assert_eq!(d.function_count, FUNCTIONS.len()); assert!(!SHADER_SOURCE.is_empty()); }
    #[test] fn cpu_helpers() { assert_eq!(saturate(2.0),1.0); assert_eq!(mix(0.0,10.0,0.25),2.5); assert_eq!(dot3([1.0,2.0,3.0],[4.0,5.0,6.0]),32.0); assert!((length3([3.0,4.0,0.0])-5.0).abs()<1e-6); let h=hash_f32(42); assert!((0.0..1.0).contains(&h)); }
    #[test] fn first_function_findable() { assert!(find_function("calc_gradient").is_some()); }
}
