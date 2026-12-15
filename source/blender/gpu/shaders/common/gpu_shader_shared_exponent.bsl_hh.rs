//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_shared_exponent.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_shared_exponent.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 82;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

#define RGB9E5_EXPONENT_BITS 5
#define RGB9E5_MANTISSA_BITS 9
#define RGB9E5_EXP_BIAS 15
#define RGB9E5_MAX_VALID_BIASED_EXP 31

#define MAX_RGB9E5_EXP (RGB9E5_MAX_VALID_BIASED_EXP - RGB9E5_EXP_BIAS)
#define RGB9E5_MANTISSA_VALUES (1 << RGB9E5_MANTISSA_BITS)
#define MAX_RGB9E5_MANTISSA (RGB9E5_MANTISSA_VALUES - 1)

int rgb9e5_floor_log2(float x)
{

  int biased_exponent = floatBitsToInt(x) >> 23;
  return biased_exponent - 127;
}

float rgb9e5_exponent_factor(int exponent)
{

  return exp2(float(exponent - RGB9E5_EXP_BIAS - RGB9E5_MANTISSA_BITS));
}

struct rgb9e5_t {
  uint exp_shared;
  uint3 mantissa;
};

rgb9e5_t rgb9e5_from_float3(float3 color)
{
  constexpr float max_rgb9e5 = float(0xFF80u);
  color = clamp(color, 0.0f, max_rgb9e5);

  float max_component = max(max(color.r, color.g), color.b);
  int log2_floored = rgb9e5_floor_log2(max_component);
  int exp_shared = max(-RGB9E5_EXP_BIAS - 1, log2_floored) + (1 + RGB9E5_EXP_BIAS);
  float denom = rgb9e5_exponent_factor(exp_shared);
  int maxm = int(max_component / denom + 0.5f);
  if (maxm == MAX_RGB9E5_MANTISSA + 1) {
    denom *= 2.0f;
    exp_shared += 1;
  }

  rgb9e5_t result;
  result.exp_shared = uint(exp_shared);
  result.mantissa = uint3(color / denom + 0.5f);
  return result;
}

uint rgb9e5_encode(float3 color)
{
  rgb9e5_t result = rgb9e5_from_float3(color);
  result.exp_shared <<= RGB9E5_MANTISSA_BITS * 3;
  result.mantissa <<= RGB9E5_MANTISSA_BITS * uint3(0, 1, 2);
  return result.mantissa.r | result.mantissa.g | result.mantissa.b | result.exp_shared;
}

float3 rgb9e5_decode(uint data)
{
  int exp_shared = int(data >> (RGB9E5_MANTISSA_BITS * 3));
  uint3 mantissa = (uint3(data) >> (RGB9E5_MANTISSA_BITS * uint3(0, 1, 2))) &
                   uint(MAX_RGB9E5_MANTISSA);
  return float3(mantissa) * rgb9e5_exponent_factor(exp_shared);
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[
    "rgb9e5_t",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[
    "#define RGB9E5_EXPONENT_BITS 5",
    "#define RGB9E5_MANTISSA_BITS 9",
    "#define RGB9E5_EXP_BIAS 15",
    "#define RGB9E5_MAX_VALID_BIASED_EXP 31",
    "#define MAX_RGB9E5_EXP (RGB9E5_MAX_VALID_BIASED_EXP - RGB9E5_EXP_BIAS)",
    "#define RGB9E5_MANTISSA_VALUES (1 << RGB9E5_MANTISSA_BITS)",
    "#define MAX_RGB9E5_MANTISSA (RGB9E5_MANTISSA_VALUES - 1)",
];

/// One declared function in the embedded source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDesc {
    pub name: &'static str,
    pub return_type: &'static str,
    pub params: &'static str,
    pub attributes: &'static str,
}

pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "rgb9e5_floor_log2", return_type: "int", params: "float x", attributes: "" },
    FunctionDesc { name: "rgb9e5_exponent_factor", return_type: "float", params: "int exponent", attributes: "" },
    FunctionDesc { name: "rgb9e5_from_float3", return_type: "rgb9e5_t", params: "float3 color", attributes: "" },
    FunctionDesc { name: "rgb9e5_encode", return_type: "uint", params: "float3 color", attributes: "" },
    FunctionDesc { name: "rgb9e5_decode", return_type: "float3", params: "uint data", attributes: "" },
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

pub const RGB9E5_EXPONENT_BITS: u32 = 5;
pub const RGB9E5_MANTISSA_BITS: u32 = 9;
pub const RGB9E5_EXP_BIAS: i32 = 15;
pub fn rgb9e5_floor_log2(x: f32) -> i32 {
    (((x.to_bits() >> 23) & 0xFF) as i32) - 127
}
pub fn rgb9e5_exponent_factor(exponent: i32) -> f32 {
    ((exponent - RGB9E5_EXP_BIAS - RGB9E5_MANTISSA_BITS as i32) as f32).exp2()
}
/// Pack an RGB color into the shared-exponent RGB9_E5 layout.
pub fn rgb9e5_pack(color: Vec3) -> u32 {
    let max_v = 0xFF80u32 as f32;
    let c = [clampf(color[0], 0.0, max_v), clampf(color[1], 0.0, max_v), clampf(color[2], 0.0, max_v)];
    let max_component = c[0].max(c[1]).max(c[2]);
    let log2_floored = rgb9e5_floor_log2(max_component);
    let mut exp_shared = (-RGB9E5_EXP_BIAS - 1).max(log2_floored) + (1 + RGB9E5_EXP_BIAS);
    let mut denom = rgb9e5_exponent_factor(exp_shared);
    let maxm = (max_component / denom + 0.5) as i32;
    if maxm == 512 { denom *= 2.0; exp_shared += 1; }
    let m = [
        (c[0] / denom + 0.5) as u32 & 0x1FF,
        (c[1] / denom + 0.5) as u32 & 0x1FF,
        (c[2] / denom + 0.5) as u32 & 0x1FF,
    ];
    m[0] | (m[1] << 9) | (m[2] << 18) | (((exp_shared as u32) & 0x1F) << 27)
}
pub fn rgb9e5_unpack(packed: u32) -> Vec3 {
    let exp_shared = ((packed >> 27) & 0x1F) as i32;
    let scale = rgb9e5_exponent_factor(exp_shared);
    [(packed & 0x1FF) as f32 * scale,
     ((packed >> 9) & 0x1FF) as f32 * scale,
     ((packed >> 18) & 0x1FF) as f32 * scale]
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
