//! Rust equivalent of upstream `source/blender/gpu/shaders/nodes/gpu_shader_common_color_utils.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/nodes/gpu_shader_common_color_utils.bsl.hh";
pub const ORIGINAL_LINES: u32 = 307;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_compat.hh"

[[node]]
void rgb_to_hsv(float4 rgb, float4 &outcol)
{
  float cmax, cmin, h, s, v, cdelta;
  float3 c;

  cmax = max(rgb[0], max(rgb[1], rgb[2]));
  cmin = min(rgb[0], min(rgb[1], rgb[2]));
  cdelta = cmax - cmin;

  v = cmax;
  if (cmax != 0.0f) {
    s = cdelta / cmax;
  }
  else {
    s = 0.0f;
    h = 0.0f;
  }

  if (s == 0.0f) {
    h = 0.0f;
  }
  else {
    c = (float3(cmax) - rgb.xyz) / cdelta;

    if (rgb.x == cmax) {
      h = c[2] - c[1];
    }
    else if (rgb.y == cmax) {
      h = 2.0f + c[0] - c[2];
    }
    else {
      h = 4.0f + c[1] - c[0];
    }

    h /= 6.0f;

    if (h < 0.0f) {
      h += 1.0f;
    }
  }

  outcol = float4(h, s, v, rgb.w);
}

[[node]]
void hsv_to_rgb(float4 hsv, float4 &outcol)
{
  float i, f, p, q, t, h, s, v;
  float3 rgb;

  h = hsv[0];
  s = hsv[1];
  v = hsv[2];

  if (s == 0.0f) {
    rgb = float3(v, v, v);
  }
  else {
    if (h == 1.0f) {
      h = 0.0f;
    }

    h *= 6.0f;
    i = floor(h);
    f = h - i;
    rgb = float3(f, f, f);
    p = v * (1.0f - s);
    q = v * (1.0f - (s * f));
    t = v * (1.0f - (s * (1.0f - f)));

    if (i == 0.0f) {
      rgb = float3(v, t, p);
    }
    else if (i == 1.0f) {
      rgb = float3(q, v, p);
    }
    else if (i == 2.0f) {
      rgb = float3(p, v, t);
    }
    else if (i == 3.0f) {
      rgb = float3(p, q, v);
    }
    else if (i == 4.0f) {
      rgb = float3(t, p, v);
    }
    else {
      rgb = float3(v, p, q);
    }
  }

  outcol = float4(rgb, hsv.w);
}

[[node]]
void rgb_to_hsl(float4 rgb, float4 &outcol)
{
  float cmax, cmin, h, s, l;

  cmax = max(rgb[0], max(rgb[1], rgb[2]));
  cmin = min(rgb[0], min(rgb[1], rgb[2]));
  l = min(1.0f, (cmax + cmin) / 2.0f);

  if (cmax == cmin) {
    h = s = 0.0f;
  }
  else {
    float cdelta = cmax - cmin;
    s = l > 0.5f ? cdelta / (2.0f - cmax - cmin) : cdelta / (cmax + cmin);
    if (cmax == rgb[0]) {
      h = (rgb[1] - rgb[2]) / cdelta + (rgb[1] < rgb[2] ? 6.0f : 0.0f);
    }
    else if (cmax == rgb[1]) {
      h = (rgb[2] - rgb[0]) / cdelta + 2.0f;
    }
    else {
      h = (rgb[0] - rgb[1]) / cdelta + 4.0f;
    }
  }
  h /= 6.0f;

  outcol = float4(h, s, l, rgb.w);
}

[[node]]
void hsl_to_rgb(float4 hsl, float4 &outcol)
{
  float nr, ng, nb, chroma, h, s, l;

  h = hsl[0];
  s = hsl[1];
  l = hsl[2];

  nr = abs(h * 6.0f - 3.0f) - 1.0f;
  ng = 2.0f - abs(h * 6.0f - 2.0f);
  nb = 2.0f - abs(h * 6.0f - 4.0f);

  nr = clamp(nr, 0.0f, 1.0f);
  nb = clamp(nb, 0.0f, 1.0f);
  ng = clamp(ng, 0.0f, 1.0f);

  chroma = (1.0f - abs(2.0f * l - 1.0f)) * s;

  outcol = float4(
      (nr - 0.5f) * chroma + l, (ng - 0.5f) * chroma + l, (nb - 0.5f) * chroma + l, hsl.w);
}

[[node]]
void ycca_to_rgba_itu_601(float4 ycca, float4 &color)
{
  ycca.xyz *= 255.0f;
  ycca.xyz -= float3(16.0f, 128.0f, 128.0f);
  color.rgb = float3x3(1.164f, 1.164f, 1.164f, 0.0f, -0.392f, 2.017f, 1.596f, -0.813f, 0.0f) *
              ycca.xyz;
  color.rgb /= 255.0f;
  color.a = ycca.a;
}

[[node]]
void ycca_to_rgba_itu_709(float4 ycca, float4 &color)
{
  ycca.xyz *= 255.0f;
  ycca.xyz -= float3(16.0f, 128.0f, 128.0f);
  color.rgb = float3x3(1.164f, 1.164f, 1.164f, 0.0f, -0.213f, 2.115f, 1.793f, -0.534f, 0.0f) *
              ycca.xyz;
  color.rgb /= 255.0f;
  color.a = ycca.a;
}

[[node]]
void ycca_to_rgba_jpeg(float4 ycca, float4 &color)
{
  ycca.xyz *= 255.0f;
  color.rgb = float3x3(1.0f, 1.0f, 1.0f, 0.0f, -0.34414f, 1.772f, 1.402f, -0.71414f, 0.0f) *
              ycca.xyz;
  color.rgb += float3(-179.456f, 135.45984f, -226.816f);
  color.rgb /= 255.0f;
  color.a = ycca.a;
}

[[node]]
void rgba_to_ycca_itu_601(float4 rgba, float4 &ycca)
{
  rgba.rgb *= 255.0f;
  ycca.xyz = float3x3(0.257f, -0.148f, 0.439f, 0.504f, -0.291f, -0.368f, 0.098f, 0.439f, -0.071f) *
             rgba.rgb;
  ycca.xyz += float3(16.0f, 128.0f, 128.0f);
  ycca.xyz /= 255.0f;
  ycca.a = rgba.a;
}

[[node]]
void rgba_to_ycca_itu_709(float4 rgba, float4 &ycca)
{
  rgba.rgb *= 255.0f;
  ycca.xyz = float3x3(0.183f, -0.101f, 0.439f, 0.614f, -0.338f, -0.399f, 0.062f, 0.439f, -0.040f) *
             rgba.rgb;
  ycca.xyz += float3(16.0f, 128.0f, 128.0f);
  ycca.xyz /= 255.0f;
  ycca.a = rgba.a;
}

[[node]]
void rgba_to_ycca_jpeg(float4 rgba, float4 &ycca)
{
  rgba.rgb *= 255.0f;
  ycca.xyz = float3x3(
                 0.299f, -0.16874f, 0.5f, 0.587f, -0.33126f, -0.41869f, 0.114f, 0.5f, -0.08131f) *
             rgba.rgb;
  ycca.xyz += float3(0.0f, 128.0f, 128.0f);
  ycca.xyz /= 255.0f;
  ycca.a = rgba.a;
}

[[node]]
void yuva_to_rgba_itu_709(float4 yuva, float4 &color)
{
  color.rgb = float3x3(1.0f, 1.0f, 1.0f, 0.0f, -0.21482f, 2.12798f, 1.28033f, -0.38059f, 0.0f) *
              yuva.xyz;
  color.a = yuva.a;
}

[[node]]
void rgba_to_yuva_itu_709(float4 rgba, float4 &yuva)
{
  yuva.xyz =
      float3x3(
          0.2126f, -0.09991f, 0.615f, 0.7152f, -0.33609f, -0.55861f, 0.0722f, 0.436f, -0.05639f) *
      rgba.rgb;
  yuva.a = rgba.a;
}

[[node]]
void color_alpha_clear(float4 color, float4 &result)
{
  result = float4(color.rgb, 1.0f);
}

[[node]]
void color_alpha_premultiply(float4 color, float4 &result)
{
  result = float4(color.rgb * color.a, color.a);
}

[[node]]
void color_alpha_unpremultiply(float4 color, float4 &result)
{
  if (color.a == 0.0f || color.a == 1.0f) {
    result = color;
  }
  else {
    result = float4(color.rgb / color.a, color.a);
  }
}

float linear_rgb_to_srgb(float color)
{
  if (color < 0.0031308f) {
    return (color < 0.0f) ? 0.0f : color * 12.92f;
  }

  return 1.055f * pow(color, 1.0f / 2.4f) - 0.055f;
}

float3 linear_rgb_to_srgb(float3 color)
{
  return float3(
      linear_rgb_to_srgb(color.r), linear_rgb_to_srgb(color.g), linear_rgb_to_srgb(color.b));
}

float srgb_to_linear_rgb(float color)
{
  if (color < 0.04045f) {
    return (color < 0.0f) ? 0.0f : color * (1.0f / 12.92f);
  }

  return pow((color + 0.055f) * (1.0f / 1.055f), 2.4f);
}

float3 srgb_to_linear_rgb(float3 color)
{
  return float3(
      srgb_to_linear_rgb(color.r), srgb_to_linear_rgb(color.g), srgb_to_linear_rgb(color.b));
}

float get_luminance(float3 color, float3 luminance_coefficients)
{
  return dot(color, luminance_coefficients);
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "rgb_to_hsv", return_type: "void", params: "float4 rgb, float4 &outcol", is_node: true },
    FunctionDesc { name: "hsv_to_rgb", return_type: "void", params: "float4 hsv, float4 &outcol", is_node: true },
    FunctionDesc { name: "rgb_to_hsl", return_type: "void", params: "float4 rgb, float4 &outcol", is_node: true },
    FunctionDesc { name: "hsl_to_rgb", return_type: "void", params: "float4 hsl, float4 &outcol", is_node: true },
    FunctionDesc { name: "ycca_to_rgba_itu_601", return_type: "void", params: "float4 ycca, float4 &color", is_node: true },
    FunctionDesc { name: "ycca_to_rgba_itu_709", return_type: "void", params: "float4 ycca, float4 &color", is_node: true },
    FunctionDesc { name: "ycca_to_rgba_jpeg", return_type: "void", params: "float4 ycca, float4 &color", is_node: true },
    FunctionDesc { name: "rgba_to_ycca_itu_601", return_type: "void", params: "float4 rgba, float4 &ycca", is_node: true },
    FunctionDesc { name: "rgba_to_ycca_itu_709", return_type: "void", params: "float4 rgba, float4 &ycca", is_node: true },
    FunctionDesc { name: "rgba_to_ycca_jpeg", return_type: "void", params: "float4 rgba, float4 &ycca", is_node: true },
    FunctionDesc { name: "yuva_to_rgba_itu_709", return_type: "void", params: "float4 yuva, float4 &color", is_node: true },
    FunctionDesc { name: "rgba_to_yuva_itu_709", return_type: "void", params: "float4 rgba, float4 &yuva", is_node: true },
    FunctionDesc { name: "color_alpha_clear", return_type: "void", params: "float4 color, float4 &result", is_node: true },
    FunctionDesc { name: "color_alpha_premultiply", return_type: "void", params: "float4 color, float4 &result", is_node: true },
    FunctionDesc { name: "color_alpha_unpremultiply", return_type: "void", params: "float4 color, float4 &result", is_node: true },
    FunctionDesc { name: "linear_rgb_to_srgb", return_type: "float", params: "float color", is_node: false },
    FunctionDesc { name: "linear_rgb_to_srgb", return_type: "float3", params: "float3 color", is_node: false },
    FunctionDesc { name: "srgb_to_linear_rgb", return_type: "float", params: "float color", is_node: false },
    FunctionDesc { name: "srgb_to_linear_rgb", return_type: "float3", params: "float3 color", is_node: false },
    FunctionDesc { name: "get_luminance", return_type: "float", params: "float3 color, float3 luminance_coefficients", is_node: false },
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
    #[test] fn first_function_findable() { assert!(find_function("rgb_to_hsv").is_some()); }
}
