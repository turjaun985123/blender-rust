//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_mix_color.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_mix_color.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 361;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: closure/light evaluation and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_common_color_utils.bsl.hh"
#include "gpu_shader_math_base.bsl.hh"
#include "gpu_shader_math_rotation.bsl.hh"
#include "gpu_shader_math_vector.bsl.hh"

[[node]]
void node_mix_blend(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol = endvalue_preserving_mix(col1, col2, fac);
}

[[node]]
void node_mix_add(float fac, float4 col1, float4 col2, float4 &outcol)
{

  outcol = col1 + fac * col2;
  outcol.a = col1.a;
}

[[node]]
void node_mix_mult(float fac, float4 col1, float4 col2, float4 &outcol)
{

  outcol = col1 * (float4(1.0f - fac) + fac * col2);
  outcol.a = col1.a;
}

[[node]]
void node_mix_screen(float fac, float4 col1, float4 col2, float4 &outcol)
{

  float facm = 1.0f - fac;

  outcol = float4(1.0f) - (float4(facm) + fac * (float4(1.0f) - col2)) * (float4(1.0f) - col1);
  outcol.a = col1.a;
}

[[node]]
void node_mix_overlay(float fac, float4 col1, float4 col2, float4 &outcol)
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
void node_mix_sub(float fac, float4 col1, float4 col2, float4 &outcol)
{

  outcol = col1 - fac * col2;
  outcol.a = col1.a;
}

[[node]]
void node_mix_div_fallback(float fac, float4 col1, float4 col2, float4 &outcol)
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
void node_mix_diff(float fac, float4 col1, float4 col2, float4 &outcol)
{

  outcol = mix(col1, abs(col1 - col2), fac);
  outcol.a = col1.a;
}

[[node]]
void node_mix_exclusion(float fac, float4 col1, float4 col2, float4 &outcol)
{

  outcol = max(mix(col1, col1 + col2 - 2.0f * col1 * col2, fac), 0.0f);
  outcol.a = col1.a;
}

[[node]]
void node_mix_dark(float fac, float4 col1, float4 col2, float4 &outcol)
{

  outcol.rgb = mix(col1.rgb, min(col1.rgb, col2.rgb), fac);
  outcol.a = col1.a;
}

[[node]]
void node_mix_light(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol.rgb = mix(col1.rgb, max(col1.rgb, col2.rgb), fac);
  outcol.a = col1.a;
}

[[node]]
void node_mix_dodge(float fac, float4 col1, float4 col2, float4 &outcol)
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
void node_mix_burn(float fac, float4 col1, float4 col2, float4 &outcol)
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
void node_mix_hue(float fac, float4 col1, float4 col2, float4 &outcol)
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
void node_mix_sat(float fac, float4 col1, float4 col2, float4 &outcol)
{

  outcol = col1;

  float4 hsv, hsv2;
  rgb_to_hsv(outcol, hsv);

  if (hsv.y != 0.0f) {
    rgb_to_hsv(col2, hsv2);

    hsv.y = (1.0f - fac) * hsv.y + fac * hsv2.y;
    hsv_to_rgb(hsv, outcol);
  }
}

[[node]]
void node_mix_val(float fac, float4 col1, float4 col2, float4 &outcol)
{

  float4 hsv, hsv2;
  rgb_to_hsv(col1, hsv);
  rgb_to_hsv(col2, hsv2);

  hsv.z = (1.0f - fac) * hsv.z + fac * hsv2.z;
  hsv_to_rgb(hsv, outcol);
}

[[node]]
void node_mix_color(float fac, float4 col1, float4 col2, float4 &outcol)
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
void node_mix_soft(float fac, float4 col1, float4 col2, float4 &outcol)
{

  float facm = 1.0f - fac;

  float4 one = float4(1.0f);
  float4 scr = one - (one - col2) * (one - col1);
  outcol = facm * col1 + fac * ((one - col1) * col2 * col1 + col1 * scr);
  outcol.a = col1.a;
}

[[node]]
void node_mix_linear(float fac, float4 col1, float4 col2, float4 &outcol)
{

  outcol = col1 + fac * (2.0f * (col2 - float4(0.5f)));
  outcol.a = col1.a;
}

[[node]]
void node_mix_float(float fac, float f1, float f2, float &outfloat)
{
  outfloat = endvalue_preserving_mix(f1, f2, fac);
}

[[node]]
void node_mix_vector(float fac, float3 v1, float3 v2, float3 &outvec)
{
  outvec = endvalue_preserving_mix(v1, v2, fac);
}

[[node]]
void node_mix_vector_non_uniform(float3 facvec, float3 v1, float3 v2, float3 &outvec)
{
  outvec = endvalue_preserving_mix(v1, v2, facvec);
}

[[node]]
void node_mix_rgba(float fac, float4 col1, float4 col2, float4 &outcol)
{
  outcol = mix(col1, col2, fac);
}

[[node]]
void node_mix_clamp_color(float4 col, float4 min, float4 max, float4 &out_col)
{
  out_col = clamp(col, min, max);
}

[[node]]
void node_mix_clamp_vector(float3 vec, float3 min, float3 max, float3 &outvec)
{
  outvec = clamp(vec, min, max);
}

[[node]]
void node_mix_clamp_value(float value, float min, float max, float &outfloat)
{
  outfloat = clamp(value, min, max);
}

[[node]]
void node_mix_rotation(float fac, float4 rot1, float4 rot2, float4 &outrot)
{
  outrot =
      interpolate(Quaternion::from_float4(rot1), Quaternion::from_float4(rot2), fac).as_float4();
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_common_color_utils.bsl.hh",
    "gpu_shader_math_base.bsl.hh",
    "gpu_shader_math_rotation.bsl.hh",
    "gpu_shader_math_vector.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "node",
];
pub const STAGES: &[&str] = &[
    "node",
];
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

pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "node_mix_blend", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_add", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_mult", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_screen", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_overlay", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_sub", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_div_fallback", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_diff", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_exclusion", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_dark", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_light", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_dodge", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_burn", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_hue", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_sat", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_val", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_color", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_soft", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_linear", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_float", return_type: "void", params: "float fac, float f1, float f2, float &outfloat", attributes: "node" },
    FunctionDesc { name: "node_mix_vector", return_type: "void", params: "float fac, float3 v1, float3 v2, float3 &outvec", attributes: "node" },
    FunctionDesc { name: "node_mix_vector_non_uniform", return_type: "void", params: "float3 facvec, float3 v1, float3 v2, float3 &outvec", attributes: "node" },
    FunctionDesc { name: "node_mix_rgba", return_type: "void", params: "float fac, float4 col1, float4 col2, float4 &outcol", attributes: "node" },
    FunctionDesc { name: "node_mix_clamp_color", return_type: "void", params: "float4 col, float4 min, float4 max, float4 &out_col", attributes: "node" },
    FunctionDesc { name: "node_mix_clamp_vector", return_type: "void", params: "float3 vec, float3 min, float3 max, float3 &outvec", attributes: "node" },
    FunctionDesc { name: "node_mix_clamp_value", return_type: "void", params: "float value, float min, float max, float &outfloat", attributes: "node" },
    FunctionDesc { name: "node_mix_rotation", return_type: "void", params: "float fac, float4 rot1, float4 rot2, float4 &outrot", attributes: "node" },
];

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


pub fn mix_blend(a: Vec4, b: Vec4, fac: f32) -> Vec4 { mix4(a, b, saturate(fac)) }
pub fn mix_add(a: Vec4, b: Vec4, fac: f32) -> Vec4 {
    mix4(a, [a[0]+b[0], a[1]+b[1], a[2]+b[2], a[3]], saturate(fac))
}
pub fn mix_multiply(a: Vec4, b: Vec4, fac: f32) -> Vec4 {
    mix4(a, [a[0]*b[0], a[1]*b[1], a[2]*b[2], a[3]], saturate(fac))
}
pub fn mix_screen(a: Vec4, b: Vec4, fac: f32) -> Vec4 {
    let s = |x: f32, y: f32| 1.0 - (1.0 - x) * (1.0 - y);
    mix4(a, [s(a[0],b[0]), s(a[1],b[1]), s(a[2],b[2]), a[3]], saturate(fac))
}
pub fn mix_subtract(a: Vec4, b: Vec4, fac: f32) -> Vec4 {
    mix4(a, [a[0]-b[0], a[1]-b[1], a[2]-b[2], a[3]], saturate(fac))
}
pub fn mix_difference(a: Vec4, b: Vec4, fac: f32) -> Vec4 {
    mix4(a, [(a[0]-b[0]).abs(), (a[1]-b[1]).abs(), (a[2]-b[2]).abs(), a[3]], saturate(fac))
}
pub fn mix_darken(a: Vec4, b: Vec4, fac: f32) -> Vec4 {
    mix4(a, [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2]), a[3]], saturate(fac))
}
pub fn mix_lighten(a: Vec4, b: Vec4, fac: f32) -> Vec4 {
    mix4(a, [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2]), a[3]], saturate(fac))
}
pub fn mix_overlay_channel(x: f32, y: f32) -> f32 {
    if x < 0.5 { 2.0 * x * y } else { 1.0 - 2.0 * (1.0 - x) * (1.0 - y) }
}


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

