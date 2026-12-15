//! Rust equivalent of upstream `source/blender/gpu/shaders/nodes/gpu_shader_common_mix_rgb.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/nodes/gpu_shader_common_mix_rgb.bsl.hh";
pub const ORIGINAL_LINES: u32 = 331;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_compat.hh"

#include "gpu_shader_common_color_utils.bsl.hh"

[[node]]
void mix_blend(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol = mix(col1, col2, fac);
  outcol.a = col1.a;
}

[[node]]
void mix_add(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol = mix(col1, col1 + col2, fac);
  outcol.a = col1.a;
}

[[node]]
void mix_mult(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol = mix(col1, col1 * col2, fac);
  outcol.a = col1.a;
}

[[node]]
void mix_screen(float fac, float4 col1, float4 col2, float4 &outcol)
{
  float facm = 1.0f - fac;

  outcol = float4(1.0f) - (float4(facm) + fac * (float4(1.0f) - col2)) * (float4(1.0f) - col1);
  outcol.a = col1.a;
}

[[node]]
void mix_overlay(float fac, float4 col1, float4 col2, float4 &outcol)
{
  float facm = 1.0f - fac;

  outcol = col1;

  if (outcol.r < 0.5f) {
    outcol.r *= facm + 2.0f * fac * col2.r;
  }
  else {
    outcol.r = 1.0f - (facm + 2.0f * fac * (1.0f - col2.r)) * (1.0f - outcol.r);
  }

  if (outcol.g < 0.5f) {
    outcol.g *= facm + 2.0f * fac * col2.g;
  }
  else {
    outcol.g = 1.0f - (facm + 2.0f * fac * (1.0f - col2.g)) * (1.0f - outcol.g);
  }

  if (outcol.b < 0.5f) {
    outcol.b *= facm + 2.0f * fac * col2.b;
  }
  else {
    outcol.b = 1.0f - (facm + 2.0f * fac * (1.0f - col2.b)) * (1.0f - outcol.b);
  }
}

[[node]]
void mix_sub(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol = mix(col1, col1 - col2, fac);
  outcol.a = col1.a;
}

[[node]]
void mix_div(float fac, float4 col1, float4 col2, float4 &outcol)
{
  float facm = 1.0f - fac;

  outcol = float4(float3(0.0f), col1.a);

  if (col2.r != 0.0f) {
    outcol.r = facm * col1.r + fac * col1.r / col2.r;
  }
  if (col2.g != 0.0f) {
    outcol.g = facm * col1.g + fac * col1.g / col2.g;
  }
  if (col2.b != 0.0f) {
    outcol.b = facm * col1.b + fac * col1.b / col2.b;
  }
}

[[node]]
void mix_div_fallback(float fac, float4 col1, float4 col2, float4 &outcol)
{
  float facm = 1.0f - fac;

  outcol = col1;

  if (col2.r != 0.0f) {
    outcol.r = facm * outcol.r + fac * outcol.r / col2.r;
  }
  if (col2.g != 0.0f) {
    outcol.g = facm * outcol.g + fac * outcol.g / col2.g;
  }
  if (col2.b != 0.0f) {
    outcol.b = facm * outcol.b + fac * outcol.b / col2.b;
  }
}

[[node]]
void mix_diff(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol = mix(col1, abs(col1 - col2), fac);
  outcol.a = col1.a;
}

[[node]]
void mix_exclusion(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol = max(mix(col1, col1 + col2 - 2.0f * col1 * col2, fac), 0.0f);
  outcol.a = col1.a;
}

[[node]]
void mix_dark(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol.rgb = mix(col1.rgb, min(col1.rgb, col2.rgb), fac);
  outcol.a = col1.a;
}

[[node]]
void mix_light(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol.rgb = mix(col1.rgb, max(col1.rgb, col2.rgb), fac);
  outcol.a = col1.a;
}

[[node]]
void mix_dodge(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol = col1;

  if (outcol.r != 0.0f) {
    float tmp = 1.0f - fac * col2.r;
    if (tmp <= 0.0f) {
      outcol.r = 1.0f;
    }
    else if ((tmp = outcol.r / tmp) > 1.0f) {
      outcol.r = 1.0f;
    }
    else {
      outcol.r = tmp;
    }
  }
  if (outcol.g != 0.0f) {
    float tmp = 1.0f - fac * col2.g;
    if (tmp <= 0.0f) {
      outcol.g = 1.0f;
    }
    else if ((tmp = outcol.g / tmp) > 1.0f) {
      outcol.g = 1.0f;
    }
    else {
      outcol.g = tmp;
    }
  }
  if (outcol.b != 0.0f) {
    float tmp = 1.0f - fac * col2.b;
    if (tmp <= 0.0f) {
      outcol.b = 1.0f;
    }
    else if ((tmp = outcol.b / tmp) > 1.0f) {
      outcol.b = 1.0f;
    }
    else {
      outcol.b = tmp;
    }
  }
}

[[node]]
void mix_burn(float fac, float4 col1, float4 col2, float4 &outcol)
{
  float tmp, facm = 1.0f - fac;

  outcol = col1;

  tmp = facm + fac * col2.r;
  if (tmp <= 0.0f) {
    outcol.r = 0.0f;
  }
  else if ((tmp = (1.0f - (1.0f - outcol.r) / tmp)) < 0.0f) {
    outcol.r = 0.0f;
  }
  else if (tmp > 1.0f) {
    outcol.r = 1.0f;
  }
  else {
    outcol.r = tmp;
  }

  tmp = facm + fac * col2.g;
  if (tmp <= 0.0f) {
    outcol.g = 0.0f;
  }
  else if ((tmp = (1.0f - (1.0f - outcol.g) / tmp)) < 0.0f) {
    outcol.g = 0.0f;
  }
  else if (tmp > 1.0f) {
    outcol.g = 1.0f;
  }
  else {
    outcol.g = tmp;
  }

  tmp = facm + fac * col2.b;
  if (tmp <= 0.0f) {
    outcol.b = 0.0f;
  }
  else if ((tmp = (1.0f - (1.0f - outcol.b) / tmp)) < 0.0f) {
    outcol.b = 0.0f;
  }
  else if (tmp > 1.0f) {
    outcol.b = 1.0f;
  }
  else {
    outcol.b = tmp;
  }
}

[[node]]
void mix_hue(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol = col1;

  float4 hsv, hsv2, tmp;
  rgb_to_hsv(col2, hsv2);

  if (hsv2.y != 0.0f) {
    rgb_to_hsv(outcol, hsv);
    hsv.x = hsv2.x;
    hsv_to_rgb(hsv, tmp);

    outcol = mix(outcol, tmp, fac);
    outcol.a = col1.a;
  }
}

[[node]]
void mix_sat(float fac, float4 col1, float4 col2, float4 &outcol)
{
  float facm = 1.0f - fac;

  outcol = col1;

  float4 hsv, hsv2;
  rgb_to_hsv(outcol, hsv);

  if (hsv.y != 0.0f) {
    rgb_to_hsv(col2, hsv2);

    hsv.y = facm * hsv.y + fac * hsv2.y;
    hsv_to_rgb(hsv, outcol);
  }
}

[[node]]
void mix_val(float fac, float4 col1, float4 col2, float4 &outcol)
{
  float facm = 1.0f - fac;

  float4 hsv, hsv2;
  rgb_to_hsv(col1, hsv);
  rgb_to_hsv(col2, hsv2);

  hsv.z = facm * hsv.z + fac * hsv2.z;
  hsv_to_rgb(hsv, outcol);
}

[[node]]
void mix_color(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol = col1;

  float4 hsv, hsv2, tmp;
  rgb_to_hsv(col2, hsv2);

  if (hsv2.y != 0.0f) {
    rgb_to_hsv(outcol, hsv);
    hsv.x = hsv2.x;
    hsv.y = hsv2.y;
    hsv_to_rgb(hsv, tmp);

    outcol = mix(outcol, tmp, fac);
    outcol.a = col1.a;
  }
}

[[node]]
void mix_soft(float fac, float4 col1, float4 col2, float4 &outcol)
{
  float facm = 1.0f - fac;

  float4 one = float4(1.0f);
  float4 scr = one - (one - col2) * (one - col1);
  outcol = facm * col1 + fac * ((one - col1) * col2 * col1 + col1 * scr);
  outcol.a = col1.a;
}

[[node]]
void mix_linear(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol = col1 + fac * (2.0f * (col2 - float4(0.5f)));
  outcol.a = col1.a;
}

[[node]]
void clamp_color(float4 vec, const float4 min, const float4 max, float4 &out_vec)
{
  out_vec = clamp(vec, min, max);
}

[[node]]
void multiply_by_alpha(float factor, float4 color, float &result)
{
  result = factor * color.a;
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh", "gpu_shader_common_color_utils.bsl.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "mix_blend", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_add", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_mult", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_screen", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_overlay", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_sub", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_div", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_div_fallback", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_diff", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_exclusion", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_dark", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_light", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_dodge", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_burn", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_hue", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_sat", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_val", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_color", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_soft", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "mix_linear", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", is_node: true },
    FunctionDesc { name: "clamp_color", return_type: "void", params: "float4 vec, const float4 min, const float4 max, float4 &out_vec", is_node: true },
    FunctionDesc { name: "multiply_by_alpha", return_type: "void", params: "float factor, float4 color, float &result", is_node: true },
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
pub fn cpu_mix_rgb(a: Vec4,b: Vec4,f: f32)->Vec4{let mut o=[0.0;4];for i in 0..4{o[i]=mix(a[i],b[i],saturate(f));}o}
pub fn cpu_blend_multiply(a: Vec4,b: Vec4)->Vec4{[a[0]*b[0],a[1]*b[1],a[2]*b[2],a[3]]}
pub fn cpu_blend_screen(a: Vec4,b: Vec4)->Vec4{let mut o=a;for i in 0..3{o[i]=1.0-(1.0-a[i])*(1.0-b[i]);}o}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn descriptor_consistent() { let d=descriptor(); assert_eq!(d.source_len, SHADER_SOURCE.len()); assert_eq!(d.function_count, FUNCTIONS.len()); assert!(!SHADER_SOURCE.is_empty()); }
    #[test] fn cpu_helpers() { assert_eq!(saturate(2.0),1.0); assert_eq!(mix(0.0,10.0,0.25),2.5); assert_eq!(dot3([1.0,2.0,3.0],[4.0,5.0,6.0]),32.0); assert!((length3([3.0,4.0,0.0])-5.0).abs()<1e-6); let h=hash_f32(42); assert!((0.0..1.0).contains(&h)); }
    #[test] fn first_function_findable() { assert!(find_function("mix_blend").is_some()); }
}
