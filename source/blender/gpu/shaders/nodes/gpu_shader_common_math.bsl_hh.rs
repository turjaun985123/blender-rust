//! Rust equivalent of upstream `source/blender/gpu/shaders/nodes/gpu_shader_common_math.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/nodes/gpu_shader_common_math.bsl.hh";
pub const ORIGINAL_LINES: u32 = 288;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_compat.hh"

#include "gpu_shader_math_safe.bsl.hh"

[[node]]
void math_add(float a, float b, float  , float &result)
{
  result = a + b;
}

[[node]]
void math_subtract(float a, float b, float  , float &result)
{
  result = a - b;
}

[[node]]
void math_multiply(float a, float b, float  , float &result)
{
  result = a * b;
}

[[node]]
void math_divide(float a, float b, float  , float &result)
{
  result = safe_divide(a, b);
}

[[node]]
void math_power(float a, float b, float  , float &result)
{
  if (a >= 0.0f) {
    result = compatible_pow(a, b);
  }
  else {
    float fraction = mod(abs(b), 1.0f);
    if (fraction > 0.999f || fraction < 0.001f) {
      result = compatible_pow(a, floor(b + 0.5f));
    }
    else {
      result = 0.0f;
    }
  }
}

[[node]]
void math_logarithm(float a, float b, float  , float &result)
{
  result = (a > 0.0f && b > 0.0f) ? log2(a) / log2(b) : 0.0f;
}

[[node]]
void math_sqrt(float a, float  , float  , float &result)
{
  result = (a > 0.0f) ? sqrt(a) : 0.0f;
}

[[node]]
void math_inversesqrt(float a, float  , float  , float &result)
{
  result = inversesqrt(a);
}

[[node]]
void math_absolute(float a, float  , float  , float &result)
{
  result = abs(a);
}

[[node]]
void math_radians(float a, float  , float  , float &result)
{
  result = radians(a);
}

[[node]]
void math_degrees(float a, float  , float  , float &result)
{
  result = degrees(a);
}

[[node]]
void math_minimum(float a, float b, float  , float &result)
{
  result = min(a, b);
}

[[node]]
void math_maximum(float a, float b, float  , float &result)
{
  result = max(a, b);
}

[[node]]
void math_less_than(float a, float b, float  , float &result)
{
  result = (a < b) ? 1.0f : 0.0f;
}

[[node]]
void math_greater_than(float a, float b, float  , float &result)
{
  result = (a > b) ? 1.0f : 0.0f;
}

[[node]]
void math_round(float a, float  , float  , float &result)
{
  result = floor(a + 0.5f);
}

[[node]]
void math_floor(float a, float  , float  , float &result)
{
  result = floor(a);
}

[[node]]
void math_ceil(float a, float  , float  , float &result)
{
  result = ceil(a);
}

[[node]]
void math_fraction(float a, float  , float  , float &result)
{
  result = a - floor(a);
}

[[node]]
void math_modulo(float a, float b, float  , float &result)
{
  result = compatible_mod(a, b);
}

[[node]]
void math_floored_modulo(float a, float b, float  , float &result)
{
  result = (b != 0.0f) ? a - floor(a / b) * b : 0.0f;
}

[[node]]
void math_trunc(float a, float  , float  , float &result)
{
  result = trunc(a);
}

[[node]]
void math_snap(float a, float b, float  , float &result)
{
  result = floor(safe_divide(a, b)) * b;
}

[[node]]
void math_pingpong(float a, float b, float  , float &result)
{
  result = (b != 0.0f) ? abs(fract((a - b) / (b * 2.0f)) * b * 2.0f - b) : 0.0f;
}

[[node]]
void math_wrap(float a, float b, float c, float &result)
{
  result = wrap(a, b, c);
}

[[node]]
void math_sine(float a, float  , float  , float &result)
{
  result = sin(a);
}

[[node]]
void math_cosine(float a, float  , float  , float &result)
{
  result = cos(a);
}

[[node]]
void math_tangent(float a, float  , float  , float &result)
{
  result = tan(a);
}

[[node]]
void math_sinh(float a, float  , float  , float &result)
{
  result = sinh(a);
}

[[node]]
void math_cosh(float a, float  , float  , float &result)
{
  result = cosh(a);
}

[[node]]
void math_tanh(float a, float  , float  , float &result)
{
  result = tanh(a);
}

[[node]]
void math_arcsine(float a, float  , float  , float &result)
{
  result = (a <= 1.0f && a >= -1.0f) ? asin(a) : 0.0f;
}

[[node]]
void math_arccosine(float a, float  , float  , float &result)
{
  result = (a <= 1.0f && a >= -1.0f) ? acos(a) : 0.0f;
}

[[node]]
void math_arctangent(float a, float  , float  , float &result)
{
  result = atan(a);
}

[[node]]
void math_arctan2(float a, float b, float  , float &result)
{
  result = ((a == 0.0f && b == 0.0f) ? 0.0f : atan(a, b));
}

[[node]]
void math_sign(float a, float  , float  , float &result)
{
  result = sign(a);
}

[[node]]
void math_exponent(float a, float  , float  , float &result)
{
  result = exp(a);
}

[[node]]
void math_compare(float a, float b, float c, float &result)
{
  result = (abs(a - b) <= max(c, 1e-5f)) ? 1.0f : 0.0f;
}

[[node]]
void math_multiply_add(float a, float b, float c, float &result)
{
  result = a * b + c;
}

[[node]]
void math_smoothmin(float a, float b, float c, float &result)
{
  if (c != 0.0f) {
    float h = max(c - abs(a - b), 0.0f) / c;
    result = min(a, b) - h * h * h * c * (1.0f / 6.0f);
  }
  else {
    result = min(a, b);
  }
}

[[node]]
void math_smoothmax(float a, float b, float c, float &result)
{
  math_smoothmin(-a, -b, c, result);
  result = -result;
}

float math_reduce_max(float3 a)
{
  return max(a.x, max(a.y, a.z));
}

float math_average(float3 a)
{
  return (a.x + a.y + a.z) * (1.0f / 3.0f);
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh", "gpu_shader_math_safe.bsl.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "math_add", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_subtract", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_multiply", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_divide", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_power", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_logarithm", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_sqrt", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_inversesqrt", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_absolute", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_radians", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_degrees", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_minimum", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_maximum", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_less_than", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_greater_than", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_round", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_floor", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_ceil", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_fraction", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_modulo", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_floored_modulo", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_trunc", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_snap", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_pingpong", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_wrap", return_type: "void", params: "float a, float b, float c, float &result", is_node: true },
    FunctionDesc { name: "math_sine", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_cosine", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_tangent", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_sinh", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_cosh", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_tanh", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_arcsine", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_arccosine", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_arctangent", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_arctan2", return_type: "void", params: "float a, float b, float , float &result", is_node: true },
    FunctionDesc { name: "math_sign", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_exponent", return_type: "void", params: "float a, float , float , float &result", is_node: true },
    FunctionDesc { name: "math_compare", return_type: "void", params: "float a, float b, float c, float &result", is_node: true },
    FunctionDesc { name: "math_multiply_add", return_type: "void", params: "float a, float b, float c, float &result", is_node: true },
    FunctionDesc { name: "math_smoothmin", return_type: "void", params: "float a, float b, float c, float &result", is_node: true },
    FunctionDesc { name: "math_smoothmax", return_type: "void", params: "float a, float b, float c, float &result", is_node: true },
    FunctionDesc { name: "math_reduce_max", return_type: "float", params: "float3 a", is_node: false },
    FunctionDesc { name: "math_average", return_type: "float", params: "float3 a", is_node: false },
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
pub fn cpu_safe_divide(a: f32,b: f32)->f32{if b==0.0{0.0}else{a/b}}
pub fn cpu_smoothstep(e0:f32,e1:f32,x:f32)->f32{let t=saturate((x-e0)/(e1-e0));t*t*(3.0-2.0*t)}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn descriptor_consistent() { let d=descriptor(); assert_eq!(d.source_len, SHADER_SOURCE.len()); assert_eq!(d.function_count, FUNCTIONS.len()); assert!(!SHADER_SOURCE.is_empty()); }
    #[test] fn cpu_helpers() { assert_eq!(saturate(2.0),1.0); assert_eq!(mix(0.0,10.0,0.25),2.5); assert_eq!(dot3([1.0,2.0,3.0],[4.0,5.0,6.0]),32.0); assert!((length3([3.0,4.0,0.0])-5.0).abs()<1e-6); let h=hash_f32(42); assert!((0.0..1.0).contains(&h)); }
    #[test] fn first_function_findable() { assert!(find_function("math_add").is_some()); }
}
