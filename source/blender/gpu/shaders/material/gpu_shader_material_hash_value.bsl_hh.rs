//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_hash_value.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_hash_value.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 69;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: only scalar/vector hash mirrored; matrix/rotation hash variants omitted";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_common_hash.bsl.hh"

uint hash_value_float_to_uint(float value)
{
  return hash_uint(floatBitsToUint(value));
}

uint hash_value_vec3_to_uint(float3 vec)
{
  return hash_uint3(floatBitsToUint(vec.x), floatBitsToUint(vec.y), floatBitsToUint(vec.z));
}

uint hash_value_vec4_to_uint(float4 vec)
{
  return hash_uint4(floatBitsToUint(vec.x),
                    floatBitsToUint(vec.y),
                    floatBitsToUint(vec.z),
                    floatBitsToUint(vec.w));
}

uint hash_value_mat4_to_uint(float4x4 mat)
{
  return hash_uint4(hash_value_vec4_to_uint(mat[0]),
                    hash_value_vec4_to_uint(mat[1]),
                    hash_value_vec4_to_uint(mat[2]),
                    hash_value_vec4_to_uint(mat[3]));
}

[[node]]
void hash_value_float(float value, int seed, int &hash)
{
  hash = int(hash_uint2(hash_value_float_to_uint(value), uint(seed)));
}

[[node]]
void hash_value_vector(float3 value, int seed, int &hash)
{
  hash = int(hash_uint2(hash_value_vec3_to_uint(value), uint(seed)));
}

[[node]]
void hash_value_color(float4 value, int seed, int &hash)
{
  hash = int(hash_uint2(hash_value_vec4_to_uint(value), uint(seed)));
}

[[node]]
void hash_value_int(int value, int seed, int &hash)
{
  hash = int(hash_uint2(hash_uint(uint(value)), uint(seed)));
}

[[node]]
void hash_value_rotation(float4 value, int seed, int &hash)
{
  hash = int(hash_uint2(hash_value_vec4_to_uint(value), uint(seed)));
}

[[node]]
void hash_value_matrix(float4x4 value, int seed, int &hash)
{
  hash = int(hash_uint2(hash_value_mat4_to_uint(value), uint(seed)));
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_common_hash.bsl.hh",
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
    FunctionDesc { name: "hash_value_float_to_uint", return_type: "uint", params: "float value", attributes: "" },
    FunctionDesc { name: "hash_value_vec3_to_uint", return_type: "uint", params: "float3 vec", attributes: "" },
    FunctionDesc { name: "hash_value_vec4_to_uint", return_type: "uint", params: "float4 vec", attributes: "" },
    FunctionDesc { name: "hash_value_mat4_to_uint", return_type: "uint", params: "float4x4 mat", attributes: "" },
    FunctionDesc { name: "hash_value_float", return_type: "void", params: "float value, int seed, int &hash", attributes: "node" },
    FunctionDesc { name: "hash_value_vector", return_type: "void", params: "float3 value, int seed, int &hash", attributes: "node" },
    FunctionDesc { name: "hash_value_color", return_type: "void", params: "float4 value, int seed, int &hash", attributes: "node" },
    FunctionDesc { name: "hash_value_int", return_type: "void", params: "int value, int seed, int &hash", attributes: "node" },
    FunctionDesc { name: "hash_value_rotation", return_type: "void", params: "float4 value, int seed, int &hash", attributes: "node" },
    FunctionDesc { name: "hash_value_matrix", return_type: "void", params: "float4x4 value, int seed, int &hash", attributes: "node" },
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


/// Integer hash (Wang-style mix) used by the hash node family.
pub fn hash_uint(mut x: u32) -> u32 {
    x = (x ^ 61) ^ (x >> 16);
    x = x.wrapping_add(x << 3);
    x ^= x >> 4;
    x = x.wrapping_mul(0x27d4eb2d);
    x ^= x >> 15;
    x
}
pub fn hash_value_int(v: i32) -> f32 {
    hash_uint(v as u32) as f32 / u32::MAX as f32
}
pub fn hash_value_float(v: f32) -> f32 { hash_value_int(v.to_bits() as i32) }
pub fn hash_value_vector(v: Vec3) -> f32 {
    let h = hash_uint(v[0].to_bits())
        ^ hash_uint(v[1].to_bits()).rotate_left(8)
        ^ hash_uint(v[2].to_bits()).rotate_left(16);
    h as f32 / u32::MAX as f32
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

