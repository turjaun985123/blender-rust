//! Rust equivalent of upstream `source/blender/gpu/shaders/nodes/gpu_shader_common_hash.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/nodes/gpu_shader_common_hash.bsl.hh";
pub const ORIGINAL_LINES: u32 = 329;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_compat.hh"

void hash_mix(uint &a, uint &b, uint &c)
{
  a -= c;
  a ^= (((c) << (4)) | ((c) >> (32 - (4))));
  c += b;
  b -= a;
  b ^= (((a) << (6)) | ((a) >> (32 - (6))));
  a += c;
  c -= b;
  c ^= (((b) << (8)) | ((b) >> (32 - (8))));
  b += a;
  a -= c;
  a ^= (((c) << (16)) | ((c) >> (32 - (16))));
  c += b;
  b -= a;
  b ^= (((a) << (19)) | ((a) >> (32 - (19))));
  a += c;
  c -= b;
  c ^= (((b) << (4)) | ((b) >> (32 - (4))));
  b += a;
}

void hash_final(uint &a, uint &b, uint &c)
{
  c ^= b;
  c -= (((b) << (14)) | ((b) >> (32 - (14))));
  a ^= c;
  a -= (((c) << (11)) | ((c) >> (32 - (11))));
  b ^= a;
  b -= (((a) << (25)) | ((a) >> (32 - (25))));
  c ^= b;
  c -= (((b) << (16)) | ((b) >> (32 - (16))));
  a ^= c;
  a -= (((c) << (4)) | ((c) >> (32 - (4))));
  b ^= a;
  b -= (((a) << (14)) | ((a) >> (32 - (14))));
  c ^= b;
  c -= (((b) << (24)) | ((b) >> (32 - (24))));
}

uint hash_uint(uint kx)
{
  uint a, b, c;
  a = b = c = 0xdeadbeefu + (1u << 2u) + 13u;

  a += kx;
  hash_final(a, b, c);

  return c;
}

uint hash_uint2(uint kx, uint ky)
{
  uint a, b, c;
  a = b = c = 0xdeadbeefu + (2u << 2u) + 13u;

  b += ky;
  a += kx;
  hash_final(a, b, c);

  return c;
}

uint hash_uint3(uint kx, uint ky, uint kz)
{
  uint a, b, c;
  a = b = c = 0xdeadbeefu + (3u << 2u) + 13u;

  c += kz;
  b += ky;
  a += kx;
  hash_final(a, b, c);

  return c;
}

uint hash_uint4(uint kx, uint ky, uint kz, uint kw)
{
  uint a, b, c;
  a = b = c = 0xdeadbeefu + (4u << 2u) + 13u;

  a += kx;
  b += ky;
  c += kz;
  hash_mix(a, b, c);

  a += kw;
  hash_final(a, b, c);

  return c;
}

uint hash_int(int kx)
{
  return hash_uint(uint(kx));
}

uint hash_int2(int kx, int ky)
{
  return hash_uint2(uint(kx), uint(ky));
}

uint hash_int3(int kx, int ky, int kz)
{
  return hash_uint3(uint(kx), uint(ky), uint(kz));
}

uint hash_int4(int kx, int ky, int kz, int kw)
{
  return hash_uint4(uint(kx), uint(ky), uint(kz), uint(kw));
}

int2 hash_pcg2d_i(int2 v)
{
  v = v * 1664525 + 1013904223;
  v.x += v.y * 1664525;
  v.y += v.x * 1664525;
  v = v ^ (v >> 16);
  v.x += v.y * 1664525;
  v.y += v.x * 1664525;
  return v;
}

int3 hash_pcg3d_i(int3 v)
{
  v = v * 1664525 + 1013904223;
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  v = v ^ (v >> 16);
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  return v;
}

int4 hash_pcg4d_i(int4 v)
{
  v = v * 1664525 + 1013904223;
  v.x += v.y * v.w;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  v.w += v.y * v.z;
  v = v ^ (v >> 16);
  v.x += v.y * v.w;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  v.w += v.y * v.z;
  return v;
}

float hash_uint_to_float(uint kx)
{
  return float(hash_uint(kx)) / float(0xFFFFFFFFu);
}

float hash_uint2_to_float(uint kx, uint ky)
{
  return float(hash_uint2(kx, ky)) / float(0xFFFFFFFFu);
}

float hash_uint3_to_float(uint kx, uint ky, uint kz)
{
  return float(hash_uint3(kx, ky, kz)) / float(0xFFFFFFFFu);
}

float hash_uint4_to_float(uint kx, uint ky, uint kz, uint kw)
{
  return float(hash_uint4(kx, ky, kz, kw)) / float(0xFFFFFFFFu);
}

float hash_float_to_float(float k)
{
  return hash_uint_to_float(floatBitsToUint(k));
}

float hash_vec2_to_float(float2 k)
{
  return hash_uint2_to_float(floatBitsToUint(k.x), floatBitsToUint(k.y));
}

float hash_vec3_to_float(float3 k)
{
  return hash_uint3_to_float(floatBitsToUint(k.x), floatBitsToUint(k.y), floatBitsToUint(k.z));
}

float hash_vec4_to_float(float4 k)
{
  return hash_uint4_to_float(
      floatBitsToUint(k.x), floatBitsToUint(k.y), floatBitsToUint(k.z), floatBitsToUint(k.w));
}

float2 hash_vec2_to_vec2(float2 k)
{
  return float2(hash_vec2_to_float(k), hash_vec3_to_float(float3(k, 1.0f)));
}

float3 hash_vec3_to_vec3(float3 k)
{
  return float3(hash_vec3_to_float(k),
                hash_vec4_to_float(float4(k, 1.0f)),
                hash_vec4_to_float(float4(k, 2.0f)));
}

float4 hash_vec4_to_vec4(float4 k)
{
  return float4(hash_vec4_to_float(k.xyzw),
                hash_vec4_to_float(k.wxyz),
                hash_vec4_to_float(k.zwxy),
                hash_vec4_to_float(k.yzwx));
}

float2 hash_int2_to_vec2(int2 k)
{
  int2 h = hash_pcg2d_i(k);
  return float2(h & 0x7fffffff) * (1.0f / float(0x7fffffff));
}

float3 hash_int3_to_vec3(int3 k)
{
  int3 h = hash_pcg3d_i(k);
  return float3(h & 0x7fffffff) * (1.0f / float(0x7fffffff));
}

float4 hash_int4_to_vec4(int4 k)
{
  int4 h = hash_pcg4d_i(k);
  return float4(h & 0x7fffffff) * (1.0f / float(0x7fffffff));
}

float3 hash_int2_to_vec3(int2 k)
{
  return hash_int3_to_vec3(int3(k.x, k.y, 0));
}

float3 hash_int4_to_vec3(int4 k)
{
  return hash_int4_to_vec4(k).xyz;
}

float3 hash_float_to_vec3(float k)
{
  return float3(hash_float_to_float(k),
                hash_vec2_to_float(float2(k, 1.0f)),
                hash_vec2_to_float(float2(k, 2.0f)));
}

float3 hash_vec2_to_vec3(float2 k)
{
  return float3(hash_vec2_to_float(k),
                hash_vec3_to_float(float3(k, 1.0f)),
                hash_vec3_to_float(float3(k, 2.0f)));
}

float3 hash_vec4_to_vec3(float4 k)
{
  return float3(
      hash_vec4_to_float(k.xyzw), hash_vec4_to_float(k.zxwy), hash_vec4_to_float(k.wzyx));
}

float2 hash_float_to_vec2(float k)
{
  return float2(hash_float_to_float(k), hash_vec2_to_float(float2(k, 1.0f)));
}

float2 hash_vec3_to_vec2(float3 k)
{
  return float2(hash_vec3_to_float(k.xyz), hash_vec3_to_float(k.zxy));
}

float2 hash_vec4_to_vec2(float4 k)
{
  return float2(hash_vec4_to_float(k.xyzw), hash_vec4_to_float(k.zxwy));
}

float integer_noise(int n)
{

  uint nn;
  nn = (uint(n) + 1013u) & 0x7fffffffu;
  nn = (nn >> 13u) ^ nn;
  nn = (uint(nn * (nn * nn * 60493u + 19990303u)) + 1376312589u) & 0x7fffffffu;
  return 0.5f * (float(nn) / 1073741824.0f);
}

float wang_hash_noise(uint s)
{
  s = (s ^ 61u) ^ (s >> 16u);
  s *= 9u;
  s = s ^ (s >> 4u);
  s *= 0x27d4eb2du;
  s = s ^ (s >> 15u);

  return fract(float(s) / 4294967296.0f);
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "hash_mix", return_type: "void", params: "uint &a, uint &b, uint &c", is_node: false },
    FunctionDesc { name: "hash_final", return_type: "void", params: "uint &a, uint &b, uint &c", is_node: false },
    FunctionDesc { name: "hash_uint", return_type: "uint", params: "uint kx", is_node: false },
    FunctionDesc { name: "hash_uint2", return_type: "uint", params: "uint kx, uint ky", is_node: false },
    FunctionDesc { name: "hash_uint3", return_type: "uint", params: "uint kx, uint ky, uint kz", is_node: false },
    FunctionDesc { name: "hash_uint4", return_type: "uint", params: "uint kx, uint ky, uint kz, uint kw", is_node: false },
    FunctionDesc { name: "hash_int", return_type: "uint", params: "int kx", is_node: false },
    FunctionDesc { name: "hash_int2", return_type: "uint", params: "int kx, int ky", is_node: false },
    FunctionDesc { name: "hash_int3", return_type: "uint", params: "int kx, int ky, int kz", is_node: false },
    FunctionDesc { name: "hash_int4", return_type: "uint", params: "int kx, int ky, int kz, int kw", is_node: false },
    FunctionDesc { name: "hash_pcg2d_i", return_type: "int2", params: "int2 v", is_node: false },
    FunctionDesc { name: "hash_pcg3d_i", return_type: "int3", params: "int3 v", is_node: false },
    FunctionDesc { name: "hash_pcg4d_i", return_type: "int4", params: "int4 v", is_node: false },
    FunctionDesc { name: "hash_uint_to_float", return_type: "float", params: "uint kx", is_node: false },
    FunctionDesc { name: "hash_uint2_to_float", return_type: "float", params: "uint kx, uint ky", is_node: false },
    FunctionDesc { name: "hash_uint3_to_float", return_type: "float", params: "uint kx, uint ky, uint kz", is_node: false },
    FunctionDesc { name: "hash_uint4_to_float", return_type: "float", params: "uint kx, uint ky, uint kz, uint kw", is_node: false },
    FunctionDesc { name: "hash_float_to_float", return_type: "float", params: "float k", is_node: false },
    FunctionDesc { name: "hash_vec2_to_float", return_type: "float", params: "float2 k", is_node: false },
    FunctionDesc { name: "hash_vec3_to_float", return_type: "float", params: "float3 k", is_node: false },
    FunctionDesc { name: "hash_vec4_to_float", return_type: "float", params: "float4 k", is_node: false },
    FunctionDesc { name: "hash_vec2_to_vec2", return_type: "float2", params: "float2 k", is_node: false },
    FunctionDesc { name: "hash_vec3_to_vec3", return_type: "float3", params: "float3 k", is_node: false },
    FunctionDesc { name: "hash_vec4_to_vec4", return_type: "float4", params: "float4 k", is_node: false },
    FunctionDesc { name: "hash_int2_to_vec2", return_type: "float2", params: "int2 k", is_node: false },
    FunctionDesc { name: "hash_int3_to_vec3", return_type: "float3", params: "int3 k", is_node: false },
    FunctionDesc { name: "hash_int4_to_vec4", return_type: "float4", params: "int4 k", is_node: false },
    FunctionDesc { name: "hash_int2_to_vec3", return_type: "float3", params: "int2 k", is_node: false },
    FunctionDesc { name: "hash_int4_to_vec3", return_type: "float3", params: "int4 k", is_node: false },
    FunctionDesc { name: "hash_float_to_vec3", return_type: "float3", params: "float k", is_node: false },
    FunctionDesc { name: "hash_vec2_to_vec3", return_type: "float3", params: "float2 k", is_node: false },
    FunctionDesc { name: "hash_vec4_to_vec3", return_type: "float3", params: "float4 k", is_node: false },
    FunctionDesc { name: "hash_float_to_vec2", return_type: "float2", params: "float k", is_node: false },
    FunctionDesc { name: "hash_vec3_to_vec2", return_type: "float2", params: "float3 k", is_node: false },
    FunctionDesc { name: "hash_vec4_to_vec2", return_type: "float2", params: "float4 k", is_node: false },
    FunctionDesc { name: "integer_noise", return_type: "float", params: "int n", is_node: false },
    FunctionDesc { name: "wang_hash_noise", return_type: "float", params: "uint s", is_node: false },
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
pub fn cpu_hash_int(mut x: u32) -> u32 { x^=x>>16; x=x.wrapping_mul(0x7feb352d); x^=x>>15; x=x.wrapping_mul(0x846ca68b); x^=x>>16; x }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn descriptor_consistent() { let d=descriptor(); assert_eq!(d.source_len, SHADER_SOURCE.len()); assert_eq!(d.function_count, FUNCTIONS.len()); assert!(!SHADER_SOURCE.is_empty()); }
    #[test] fn cpu_helpers() { assert_eq!(saturate(2.0),1.0); assert_eq!(mix(0.0,10.0,0.25),2.5); assert_eq!(dot3([1.0,2.0,3.0],[4.0,5.0,6.0]),32.0); assert!((length3([3.0,4.0,0.0])-5.0).abs()<1e-6); let h=hash_f32(42); assert!((0.0..1.0).contains(&h)); }
    #[test] fn first_function_findable() { assert!(find_function("hash_mix").is_some()); }
}
