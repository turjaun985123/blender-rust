//! Rust equivalent of upstream `source/blender/gpu/shaders/material/gpu_shader_material_vector_math.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_vector_math.bsl.hh";
pub const ORIGINAL_LINES: u32 = 246;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_math_vector_safe.bsl.hh"

float3 vector_math_safe_normalize(float3 a)
{

  float length_sqr = dot(a, a);
  return (length_sqr > 1e-35f) ? a * inversesqrt(length_sqr) : float3(0.0f);
}

[[node]]
void vector_math_add(
    float3 a, float3 b, float3  , float  , float3 &outVector, float &  )
{
  outVector = a + b;
}

[[node]]
void vector_math_subtract(
    float3 a, float3 b, float3  , float  , float3 &outVector, float &  )
{
  outVector = a - b;
}

[[node]]
void vector_math_multiply(
    float3 a, float3 b, float3  , float  , float3 &outVector, float &  )
{
  outVector = a * b;
}

[[node]]
void vector_math_divide(
    float3 a, float3 b, float3  , float  , float3 &outVector, float &  )
{
  outVector = safe_divide(a, b);
}

[[node]]
void vector_math_divide_self(
    float3 a, float3  , float3  , float  , float3 &outVector, float &  )
{
  outVector = float3(notEqual(a, float3(0.0f)));
}

[[node]]
void vector_math_cross(
    float3 a, float3 b, float3  , float  , float3 &outVector, float &  )
{
  outVector = cross(a, b);
}

[[node]]
void vector_math_project(
    float3 a, float3 b, float3  , float  , float3 &outVector, float &  )
{
  float lenSquared = dot(b, b);
  outVector = (lenSquared != 0.0f) ? (dot(a, b) / lenSquared) * b : float3(0.0f);
}

[[node]]
void vector_math_reflect(
    float3 a, float3 b, float3  , float  , float3 &outVector, float &  )
{
  outVector = reflect(a, vector_math_safe_normalize(b));
}

[[node]]
void vector_math_dot(
    float3 a, float3 b, float3  , float  , float3 &  , float &outValue)
{
  outValue = dot(a, b);
}

[[node]]
void vector_math_distance(
    float3 a, float3 b, float3  , float  , float3 &  , float &outValue)
{
  outValue = distance(a, b);
}

[[node]]
void vector_math_length(
    float3 a, float3  , float3  , float  , float3 &  , float &outValue)
{
  outValue = length(a);
}

[[node]]
void vector_math_scale(
    float3 a, float3  , float3  , float scale, float3 &outVector, float &  )
{
  outVector = a * scale;
}

[[node]]
void vector_math_normalize(
    float3 a, float3  , float3  , float  , float3 &outVector, float &  )
{
  outVector = a;

  float lenSquared = dot(a, a);
  if (lenSquared > 0.0f) {
    outVector *= inversesqrt(lenSquared);
  }
}

[[node]]
void vector_math_snap(
    float3 a, float3 b, float3  , float  , float3 &outVector, float &  )
{
  outVector = floor(safe_divide(a, b)) * b;
}

[[node]]
void vector_math_snap_self(
    float3 a, float3  , float3  , float  , float3 &outVector, float &  )
{
  outVector = a;
}

[[node]]
void vector_math_floor(
    float3 a, float3  , float3  , float  , float3 &outVector, float &  )
{
  outVector = floor(a);
}

[[node]]
void vector_math_ceil(
    float3 a, float3  , float3  , float  , float3 &outVector, float &  )
{
  outVector = ceil(a);
}

[[node]]
void vector_math_modulo(
    float3 a, float3 b, float3  , float  , float3 &outVector, float &  )
{
  outVector = compatible_mod(a, b);
}

[[node]]
void vector_math_wrap(
    float3 a, float3 b, float3 c, float  , float3 &outVector, float &  )
{
  outVector = wrap(a, b, c);
}

[[node]]
void vector_math_fraction(
    float3 a, float3  , float3  , float  , float3 &outVector, float &  )
{
  outVector = fract(a);
}

[[node]]
void vector_math_absolute(
    float3 a, float3  , float3  , float  , float3 &outVector, float &  )
{
  outVector = abs(a);
}

[[node]]
void vector_math_power(
    float3 a, float3 b, float3  , float  , float3 &outVector, float &  )
{
  outVector = compatible_pow(a, b);
}

[[node]]
void vector_math_sign(
    float3 a, float3  , float3  , float  , float3 &outVector, float &  )
{
  outVector = sign(a);
}

[[node]]
void vector_math_round(
    float3 a, float3  , float3  , float  , float3 &outVector, float &  )
{
  outVector = floor(a + 0.5f);
}

[[node]]
void vector_math_minimum(
    float3 a, float3 b, float3  , float  , float3 &outVector, float &  )
{
  outVector = min(a, b);
}

[[node]]
void vector_math_maximum(
    float3 a, float3 b, float3  , float  , float3 &outVector, float &  )
{
  outVector = max(a, b);
}

[[node]]
void vector_math_sine(
    float3 a, float3  , float3  , float  , float3 &outVector, float &  )
{
  outVector = sin(a);
}

[[node]]
void vector_math_cosine(
    float3 a, float3  , float3  , float  , float3 &outVector, float &  )
{
  outVector = cos(a);
}

[[node]]
void vector_math_tangent(
    float3 a, float3  , float3  , float  , float3 &outVector, float &  )
{
  outVector = tan(a);
}

[[node]]
void vector_math_refract(
    float3 a, float3 b, float3  , float scale, float3 &outVector, float &  )
{
  outVector = refract(a, vector_math_safe_normalize(b), scale);
}

[[node]]
void vector_math_faceforward(
    float3 a, float3 b, float3 c, float  , float3 &outVector, float &  )
{
  outVector = faceforward(a, b, c);
}

[[node]]
void vector_math_multiply_add(
    float3 a, float3 b, float3 c, float  , float3 &outVector, float &  )
{
  outVector = a * b + c;
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_math_vector_safe.bsl.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "vector_math_safe_normalize", return_type: "float3", params: "float3 a", is_node: false },
    FunctionDesc { name: "vector_math_add", return_type: "void", params: "float3 a, float3 b, float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_subtract", return_type: "void", params: "float3 a, float3 b, float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_multiply", return_type: "void", params: "float3 a, float3 b, float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_divide", return_type: "void", params: "float3 a, float3 b, float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_divide_self", return_type: "void", params: "float3 a, float3 , float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_cross", return_type: "void", params: "float3 a, float3 b, float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_project", return_type: "void", params: "float3 a, float3 b, float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_reflect", return_type: "void", params: "float3 a, float3 b, float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_dot", return_type: "void", params: "float3 a, float3 b, float3 , float , float3 & , float &outValue", is_node: true },
    FunctionDesc { name: "vector_math_distance", return_type: "void", params: "float3 a, float3 b, float3 , float , float3 & , float &outValue", is_node: true },
    FunctionDesc { name: "vector_math_length", return_type: "void", params: "float3 a, float3 , float3 , float , float3 & , float &outValue", is_node: true },
    FunctionDesc { name: "vector_math_scale", return_type: "void", params: "float3 a, float3 , float3 , float scale, float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_normalize", return_type: "void", params: "float3 a, float3 , float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_snap", return_type: "void", params: "float3 a, float3 b, float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_snap_self", return_type: "void", params: "float3 a, float3 , float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_floor", return_type: "void", params: "float3 a, float3 , float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_ceil", return_type: "void", params: "float3 a, float3 , float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_modulo", return_type: "void", params: "float3 a, float3 b, float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_wrap", return_type: "void", params: "float3 a, float3 b, float3 c, float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_fraction", return_type: "void", params: "float3 a, float3 , float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_absolute", return_type: "void", params: "float3 a, float3 , float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_power", return_type: "void", params: "float3 a, float3 b, float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_sign", return_type: "void", params: "float3 a, float3 , float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_round", return_type: "void", params: "float3 a, float3 , float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_minimum", return_type: "void", params: "float3 a, float3 b, float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_maximum", return_type: "void", params: "float3 a, float3 b, float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_sine", return_type: "void", params: "float3 a, float3 , float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_cosine", return_type: "void", params: "float3 a, float3 , float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_tangent", return_type: "void", params: "float3 a, float3 , float3 , float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_refract", return_type: "void", params: "float3 a, float3 b, float3 , float scale, float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_faceforward", return_type: "void", params: "float3 a, float3 b, float3 c, float , float3 &outVector, float &", is_node: true },
    FunctionDesc { name: "vector_math_multiply_add", return_type: "void", params: "float3 a, float3 b, float3 c, float , float3 &outVector, float &", is_node: true },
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
pub fn cpu_vector_add(a: Vec3,b: Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn cpu_vector_cross(a: Vec3,b: Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn cpu_vector_reflect(v: Vec3,n: Vec3)->Vec3{let d=2.0*dot3(v,n);[v[0]-d*n[0],v[1]-d*n[1],v[2]-d*n[2]]}
pub fn cpu_vector_project(a: Vec3,b: Vec3)->Vec3{let d=dot3(b,b);if d==0.0{[0.0;3]}else{let s=dot3(a,b)/d;[b[0]*s,b[1]*s,b[2]*s]}}
pub fn cpu_vector_snap(v: Vec3,inc: Vec3)->Vec3{[snap(v[0],inc[0]),snap(v[1],inc[1]),snap(v[2],inc[2])]}
pub fn snap(v: f32,inc: f32)->f32{if inc==0.0{v}else{(v/inc).round()*inc}}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn descriptor_consistent() { let d=descriptor(); assert_eq!(d.source_len, SHADER_SOURCE.len()); assert_eq!(d.function_count, FUNCTIONS.len()); assert!(!SHADER_SOURCE.is_empty()); }
    #[test] fn cpu_helpers() { assert_eq!(saturate(2.0),1.0); assert_eq!(mix(0.0,10.0,0.25),2.5); assert_eq!(dot3([1.0,2.0,3.0],[4.0,5.0,6.0]),32.0); assert!((length3([3.0,4.0,0.0])-5.0).abs()<1e-6); let h=hash_f32(42); assert!((0.0..1.0).contains(&h)); }
    #[test] fn first_function_findable() { assert!(find_function("vector_math_safe_normalize").is_some()); }
}
