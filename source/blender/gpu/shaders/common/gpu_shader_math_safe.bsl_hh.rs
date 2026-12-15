//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_math_safe.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_math_safe.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 145;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

#include "gpu_shader_math_constants.bsl.hh"

float safe_mod(float a, float b)
{
  return (b != 0.0f) ? mod(a, b) : 0.0f;
}

float safe_divide(float a, float b)
{
  return (b != 0.0f) ? (a / b) : 0.0f;
}

float safe_rcp(float a)
{
  return (a != 0.0f) ? (1.0f / a) : 0.0f;
}

float safe_sqrt(float a)
{
  return sqrt(max(0.0f, a));
}

float safe_acos(float a)
{
  if (a <= -1.0f) {
    return M_PI;
  }
  else if (a >= 1.0f) {
    return 0.0f;
  }
  return acos(a);
}

float fallback_pow(float x, float y, float fallback)
{
  if (x < 0.0f || (x == 0.0f && y <= 0.0f)) {
    return fallback;
  }

  return pow(x, y);
}

float compatible_pow(float x, float y)
{
  if (y == 0.0f) {
    return 1.0f;
  }

  if (x < 0.0f) {
    if (mod(-y, 2.0f) == 0.0f) {
      return pow(-x, y);
    }
    else {
      return -pow(-x, y);
    }
  }
  else if (x == 0.0f) {
    return 0.0f;
  }

  return pow(x, y);
}

float compatible_mod(float a, float b)
{
  if (b != 0.0f) {
    int N = int(a / b);
    return a - N * b;
  }
  return 0.0f;
}

bool compatible_isnan(float a)
{
  return (floatBitsToUint(a) & 0x7FFFFFFFu) > 0x7F800000u;
}

bool compatible_isinf(float a)
{
  return (floatBitsToUint(a) & 0x7FFFFFFFu) == 0x7F800000u;
}

float wrap(float a, float b, float c)
{
  float range = b - c;

  float s = (a != b) ? floor((a - c) / range) : 1.0f;
  return (range != 0.0f) ? a - range * s : c;
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
    "gpu_shader_math_constants.bsl.hh",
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

pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "safe_mod", return_type: "float", params: "float a, float b", attributes: "" },
    FunctionDesc { name: "safe_divide", return_type: "float", params: "float a, float b", attributes: "" },
    FunctionDesc { name: "safe_rcp", return_type: "float", params: "float a", attributes: "" },
    FunctionDesc { name: "safe_sqrt", return_type: "float", params: "float a", attributes: "" },
    FunctionDesc { name: "safe_acos", return_type: "float", params: "float a", attributes: "" },
    FunctionDesc { name: "fallback_pow", return_type: "float", params: "float x, float y, float fallback", attributes: "" },
    FunctionDesc { name: "compatible_pow", return_type: "float", params: "float x, float y", attributes: "" },
    FunctionDesc { name: "compatible_mod", return_type: "float", params: "float a, float b", attributes: "" },
    FunctionDesc { name: "compatible_isnan", return_type: "bool", params: "float a", attributes: "" },
    FunctionDesc { name: "compatible_isinf", return_type: "bool", params: "float a", attributes: "" },
    FunctionDesc { name: "wrap", return_type: "float", params: "float a, float b, float c", attributes: "" },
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

pub fn safe_sqrt(x: f32) -> f32 { x.max(0.0).sqrt() }
pub fn safe_divide(a: f32, b: f32) -> f32 { if b == 0.0 { 0.0 } else { a / b } }
pub fn safe_rcp(x: f32) -> f32 { safe_divide(1.0, x) }
pub fn safe_acos(x: f32) -> f32 { clampf(x, -1.0, 1.0).acos() }
pub fn safe_asin(x: f32) -> f32 { clampf(x, -1.0, 1.0).asin() }
pub fn safe_normalize3(a: Vec3) -> Vec3 { normalize3(a) }
pub fn safe_log(x: f32) -> f32 { x.max(f32::MIN_POSITIVE).ln() }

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
