//! Rust equivalent of upstream `source/blender/gpu/shaders/material/gpu_shader_material_vector_rotate.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_vector_rotate.bsl.hh";
pub const ORIGINAL_LINES: u32 = 93;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_math_euler.bsl.hh"
#include "gpu_shader_math_matrix_construct.bsl.hh"

float3 rotate_around_axis(float3 p, float3 axis, float angle)
{
  float costheta = cos(angle);
  float sintheta = sin(angle);
  float3 r;

  r.x = ((costheta + (1.0f - costheta) * axis.x * axis.x) * p.x) +
        (((1.0f - costheta) * axis.x * axis.y - axis.z * sintheta) * p.y) +
        (((1.0f - costheta) * axis.x * axis.z + axis.y * sintheta) * p.z);

  r.y = (((1.0f - costheta) * axis.x * axis.y + axis.z * sintheta) * p.x) +
        ((costheta + (1.0f - costheta) * axis.y * axis.y) * p.y) +
        (((1.0f - costheta) * axis.y * axis.z - axis.x * sintheta) * p.z);

  r.z = (((1.0f - costheta) * axis.x * axis.z - axis.y * sintheta) * p.x) +
        (((1.0f - costheta) * axis.y * axis.z + axis.x * sintheta) * p.y) +
        ((costheta + (1.0f - costheta) * axis.z * axis.z) * p.z);

  return r;
}

[[node]]
void node_vector_rotate_axis_angle(float3 vector_in,
                                   float3 center,
                                   float3 axis,
                                   float angle,
                                   float3  ,
                                   float invert,
                                   float3 &vec)
{
  vec = (length(axis) != 0.0f) ?
            rotate_around_axis(vector_in - center, normalize(axis), angle * invert) + center :
            vector_in;
}

[[node]]
void node_vector_rotate_axis_x(float3 vector_in,
                               float3 center,
                               float3  ,
                               float angle,
                               float3  ,
                               float invert,
                               float3 &vec)
{
  vec = rotate_around_axis(vector_in - center, float3(1.0f, 0.0f, 0.0f), angle * invert) + center;
}

[[node]]
void node_vector_rotate_axis_y(float3 vector_in,
                               float3 center,
                               float3  ,
                               float angle,
                               float3  ,
                               float invert,
                               float3 &vec)
{
  vec = rotate_around_axis(vector_in - center, float3(0.0f, 1.0f, 0.0f), angle * invert) + center;
}

[[node]]
void node_vector_rotate_axis_z(float3 vector_in,
                               float3 center,
                               float3  ,
                               float angle,
                               float3  ,
                               float invert,
                               float3 &vec)
{
  vec = rotate_around_axis(vector_in - center, float3(0.0f, 0.0f, 1.0f), angle * invert) + center;
}

[[node]]
void node_vector_rotate_euler_xyz(float3 vector_in,
                                  float3 center,
                                  float3  ,
                                  float  ,
                                  float3 rotation,
                                  float invert,
                                  float3 &vec)
{
  float3x3 rmat = (invert < 0.0f) ? transpose(from_rotation(EulerXYZ::from_float3(rotation))) :
                                    from_rotation(EulerXYZ::from_float3(rotation));
  vec = rmat * (vector_in - center) + center;
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_math_euler.bsl.hh", "gpu_shader_math_matrix_construct.bsl.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "rotate_around_axis", return_type: "float3", params: "float3 p, float3 axis, float angle", is_node: false },
    FunctionDesc { name: "node_vector_rotate_axis_angle", return_type: "void", params: "float3 vector_in, float3 center, float3 axis, float angle, float3 , float invert, float3 &vec", is_node: true },
    FunctionDesc { name: "node_vector_rotate_axis_x", return_type: "void", params: "float3 vector_in, float3 center, float3 , float angle, float3 , float invert, float3 &vec", is_node: true },
    FunctionDesc { name: "node_vector_rotate_axis_y", return_type: "void", params: "float3 vector_in, float3 center, float3 , float angle, float3 , float invert, float3 &vec", is_node: true },
    FunctionDesc { name: "node_vector_rotate_axis_z", return_type: "void", params: "float3 vector_in, float3 center, float3 , float angle, float3 , float invert, float3 &vec", is_node: true },
    FunctionDesc { name: "node_vector_rotate_euler_xyz", return_type: "void", params: "float3 vector_in, float3 center, float3 , float , float3 rotation, float invert, float3 &vec", is_node: true },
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
pub fn cpu_rotate_axis_angle(v: Vec3, axis: Vec3, angle: f32) -> Vec3 { let k=normalize3(axis); let (s,c)=(angle.sin(),angle.cos()); let cr=[k[1]*v[2]-k[2]*v[1],k[2]*v[0]-k[0]*v[2],k[0]*v[1]-k[1]*v[0]]; let d=dot3(k,v)*(1.0-c); [v[0]*c+cr[0]*s+k[0]*d, v[1]*c+cr[1]*s+k[1]*d, v[2]*c+cr[2]*s+k[2]*d] }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn descriptor_consistent() { let d=descriptor(); assert_eq!(d.source_len, SHADER_SOURCE.len()); assert_eq!(d.function_count, FUNCTIONS.len()); assert!(!SHADER_SOURCE.is_empty()); }
    #[test] fn cpu_helpers() { assert_eq!(saturate(2.0),1.0); assert_eq!(mix(0.0,10.0,0.25),2.5); assert_eq!(dot3([1.0,2.0,3.0],[4.0,5.0,6.0]),32.0); assert!((length3([3.0,4.0,0.0])-5.0).abs()<1e-6); let h=hash_f32(42); assert!((0.0..1.0).contains(&h)); }
    #[test] fn first_function_findable() { assert!(find_function("rotate_around_axis").is_some()); }
}
