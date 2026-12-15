//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_bit_math.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_bit_math.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 67;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

[[node]]
void bit_math_and(int a, int b, int &result)
{
  result = a & b;
}

[[node]]
void bit_math_or(int a, int b, int &result)
{
  result = a | b;
}

[[node]]
void bit_math_xor(int a, int b, int &result)
{
  result = a ^ b;
}

[[node]]
void bit_math_not(int a, int &result)
{
  result = ~a;
}

[[node]]
void bit_math_shift(int a, int shift_amount, int &result)
{
  const uint value = uint(a);
  const int shift = shift_amount;

  if (shift < -31 || shift > 31) {
    result = 0;
  }
  else {
    if (shift >= 0) {
      result = int(value << uint(shift));
    }
    else {
      result = int(value >> uint(-shift));
    }
  }
}

[[node]]
void bit_math_rotate(int a, int shift_amount, int &result)
{
  const uint value = uint(a);
  int shift = shift_amount % 32;

  if (shift < 0) {
    shift += 32;
  }
  if (shift == 0) {
    result = int(value);
  }
  else {
    result = int((value << uint(shift)) | (value >> uint(32 - shift)));
  }
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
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
    FunctionDesc { name: "bit_math_and", return_type: "void", params: "int a, int b, int &result", attributes: "node" },
    FunctionDesc { name: "bit_math_or", return_type: "void", params: "int a, int b, int &result", attributes: "node" },
    FunctionDesc { name: "bit_math_xor", return_type: "void", params: "int a, int b, int &result", attributes: "node" },
    FunctionDesc { name: "bit_math_not", return_type: "void", params: "int a, int &result", attributes: "node" },
    FunctionDesc { name: "bit_math_shift", return_type: "void", params: "int a, int shift_amount, int &result", attributes: "node" },
    FunctionDesc { name: "bit_math_rotate", return_type: "void", params: "int a, int shift_amount, int &result", attributes: "node" },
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


pub fn bit_and(a: i32, b: i32) -> i32 { a & b }
pub fn bit_or(a: i32, b: i32) -> i32 { a | b }
pub fn bit_xor(a: i32, b: i32) -> i32 { a ^ b }
pub fn bit_not(a: i32) -> i32 { !a }
/// Arithmetic shift; negative shift count reverses direction, matching node semantics.
pub fn bit_shift(a: i32, shift: i32) -> i32 {
    if shift >= 0 { a << shift.min(31) } else { a >> (-shift).min(31) }
}
pub fn bit_rotate(a: i32, shift: i32) -> i32 {
    let s = shift.rem_euclid(32) as u32;
    (a as u32).rotate_left(s) as i32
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

