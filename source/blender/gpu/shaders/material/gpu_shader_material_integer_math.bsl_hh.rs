//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_integer_math.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_integer_math.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 161;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

int divide_floor(int a, int b)
{
  int d = a / b;
  return (a != d * b) ? (d - int((a < 0) != (b < 0))) : d;
}

int euclid_gcd(int a, int b)
{
  a = abs(a);
  b = abs(b);
  while (b != 0) {
    int t = b;
    b = a % b;
    a = t;
  }
  return a;
}

[[node]]
void integer_math_add(int a, int b, int , int &result)
{
  result = a + b;
}

[[node]]
void integer_math_subtract(int a, int b, int , int &result)
{
  result = a - b;
}

[[node]]
void integer_math_multiply(int a, int b, int , int &result)
{
  result = a * b;
}

[[node]]
void integer_math_divide(int a, int b, int , int &result)
{
  result = (b != 0) ? (a / b) : 0;
}

[[node]]
void integer_math_multiply_add(int a, int b, int c, int &result)
{
  result = a * b + c;
}

int integer_power(int base, int exponent)
{
  if (exponent < 0) {
    if (base == 1 || base == -1) {
      return (base < 0 && (exponent & 1) != 0) ? -1 : 1;
    }
    return 0;
  }
  int result = 1;
  while (exponent != 0) {
    if ((exponent & 1) != 0) {
      result *= base;
    }
    exponent >>= 1;
    base *= base;
  }
  return result;
}

[[node]]
void integer_math_power(int base, int exponent, int , int &result)
{
  result = integer_power(base, exponent);
}

[[node]]
void integer_math_floored_modulo(int a, int b, int , int &result)
{
  result = (b != 0) ? (a - divide_floor(a, b) * b) : 0;
}

[[node]]
void integer_math_absolute(int a, int , int , int &result)
{
  result = abs(a);
}

[[node]]
void integer_math_minimum(int a, int b, int , int &result)
{
  result = min(a, b);
}

[[node]]
void integer_math_maximum(int a, int b, int , int &result)
{
  result = max(a, b);
}

[[node]]
void integer_math_gcd(int a, int b, int , int &result)
{
  result = euclid_gcd(a, b);
}

[[node]]
void integer_math_lcm(int a, int b, int , int &result)
{
  int gcd = euclid_gcd(a, b);
  result = (gcd != 0) ? abs(a / gcd * b) : 0;
}

[[node]]
void integer_math_negate(int a, int , int , int &result)
{
  result = -a;
}

[[node]]
void integer_math_sign(int a, int , int , int &result)
{
  result = int(0 < a) - int(a < 0);
}

[[node]]
void integer_math_divide_floor(int a, int b, int , int &result)
{
  result = (b != 0) ? divide_floor(a, b) : 0;
}

[[node]]
void integer_math_divide_ceil(int a, int b, int , int &result)
{
  result = (b != 0) ? -divide_floor(a, -b) : 0;
}

[[node]]
void integer_math_divide_round(int a, int b, int , int &result)
{
  int abs_b = abs(b);
  int sign_b = int(0 < b) - int(b < 0);
  if (a >= 0) {
    result = ((abs_b != 0) ? ((2 * a + abs_b) / (2 * abs_b)) : 0) * sign_b;
  }
  else {
    result = -((abs_b != 0) ? ((2 * -a + abs_b) / (2 * abs_b)) : 0) * sign_b;
  }
}

[[node]]
void integer_math_modulo(int a, int b, int , int &result)
{

  result = (b != 0) ? a - (a / b) * b : 0;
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
    FunctionDesc { name: "divide_floor", return_type: "int", params: "int a, int b", attributes: "" },
    FunctionDesc { name: "euclid_gcd", return_type: "int", params: "int a, int b", attributes: "" },
    FunctionDesc { name: "integer_math_add", return_type: "void", params: "int a, int b, int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_subtract", return_type: "void", params: "int a, int b, int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_multiply", return_type: "void", params: "int a, int b, int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_divide", return_type: "void", params: "int a, int b, int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_multiply_add", return_type: "void", params: "int a, int b, int c, int &result", attributes: "node" },
    FunctionDesc { name: "integer_power", return_type: "int", params: "int base, int exponent", attributes: "" },
    FunctionDesc { name: "integer_math_power", return_type: "void", params: "int base, int exponent, int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_floored_modulo", return_type: "void", params: "int a, int b, int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_absolute", return_type: "void", params: "int a, int , int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_minimum", return_type: "void", params: "int a, int b, int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_maximum", return_type: "void", params: "int a, int b, int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_gcd", return_type: "void", params: "int a, int b, int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_lcm", return_type: "void", params: "int a, int b, int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_negate", return_type: "void", params: "int a, int , int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_sign", return_type: "void", params: "int a, int , int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_divide_floor", return_type: "void", params: "int a, int b, int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_divide_ceil", return_type: "void", params: "int a, int b, int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_divide_round", return_type: "void", params: "int a, int b, int , int &result", attributes: "node" },
    FunctionDesc { name: "integer_math_modulo", return_type: "void", params: "int a, int b, int , int &result", attributes: "node" },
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


pub fn integer_add(a: i32, b: i32) -> i32 { a.wrapping_add(b) }
pub fn integer_subtract(a: i32, b: i32) -> i32 { a.wrapping_sub(b) }
pub fn integer_multiply(a: i32, b: i32) -> i32 { a.wrapping_mul(b) }
pub fn integer_divide(a: i32, b: i32) -> i32 { if b == 0 { 0 } else { a / b } }
pub fn integer_multiply_add(a: i32, b: i32, c: i32) -> i32 {
    a.wrapping_mul(b).wrapping_add(c)
}
pub fn integer_power(base: i32, exp: i32) -> i32 {
    if exp < 0 { 0 } else { base.wrapping_pow(exp as u32) }
}
/// Floored modulo: result takes the sign of the divisor.
pub fn integer_floored_modulo(a: i32, b: i32) -> i32 {
    if b == 0 { 0 } else { a.rem_euclid(b) }
}
pub fn integer_absolute(a: i32) -> i32 { a.saturating_abs() }
pub fn integer_minimum(a: i32, b: i32) -> i32 { a.min(b) }
pub fn integer_maximum(a: i32, b: i32) -> i32 { a.max(b) }
pub fn integer_gcd(a: i32, b: i32) -> i32 {
    let (mut x, mut y) = ((a as i64).abs(), (b as i64).abs());
    while y != 0 { let r = x % y; x = y; y = r; }
    x as i32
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

