//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_attribute_load.bsl.hh`.
//!
//! Self-contained Rust mirror; not module-wired. Written, not run
//! (write-only program: no build or test execution in this batch).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_attribute_load.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 150;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: comment-stripped source embedded with descriptors and CPU mirror; GPU execution and full overload set not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

uint gpu_attr_load_index(uint vertex_index, int2 stride_and_offset)
{
  return vertex_index * uint(stride_and_offset.x) + uint(stride_and_offset.y);
}

float4 gpu_attr_decode_1010102_snorm(uint in_data)
{

  uint4 v_data = uint4(in_data) >> uint4(0, 10, 20, 30);
  bool4 v_sign = greaterThan(v_data & uint4(0x3FF, 0x3FF, 0x3FF, 0x3),
                             uint4(0x1FF, 0x1FF, 0x1FF, 0x1));
  uint4 v_data_u = floatBitsToUint(mix(uintBitsToFloat(v_data), uintBitsToFloat(~v_data), v_sign));
  float4 mag = float4(v_data_u & uint4(0x1FF, 0x1FF, 0x1FF, 0x1)) /
               float4(0x1FF, 0x1FF, 0x1FF, 0x1);
  return mix(mag, -mag, v_sign);
}

float4 gpu_attr_decode_short4_to_float4_snorm(uint data0, uint data1)
{
  return float4(unpackSnorm2x16(data0), unpackSnorm2x16(data1));
}

uint4 gpu_attr_decode_uchar4_to_uint4(uint in_data)
{
  return (uint4(in_data) >> uint4(0, 8, 16, 24)) & uint4(0xFF);
}

[[force_inline]] float3 gpu_attr_load_float3(const float (&data_buf)[],
                                             int2 stride_and_offset,
                                             uint i)
{
  uint index = gpu_attr_load_index(i, stride_and_offset);
  float3 v;
  v.x = data_buf[index + 0];
  v.y = data_buf[index + 1];
  v.z = data_buf[index + 2];
  return v;
}

[[force_inline]] float2 gpu_attr_load_float2(const float (&data_buf)[],
                                             int2 stride_and_offset,
                                             uint i)
{
  uint index = gpu_attr_load_index(i, stride_and_offset);
  float2 v;
  v.x = data_buf[index + 0];
  v.y = data_buf[index + 1];
  return v;
}

[[force_inline]] uint3 gpu_attr_load_uint3(const uint (&data_buf)[],
                                           int2 stride_and_offset,
                                           uint i)
{
  uint index = gpu_attr_load_index(i, stride_and_offset);
  uint3 v;
  v.x = data_buf[index + 0];
  v.y = data_buf[index + 1];
  v.z = data_buf[index + 2];
  return v;
}

[[force_inline]] uint2 gpu_attr_load_uint2(const uint (&data_buf)[],
                                           int2 stride_and_offset,
                                           uint i)
{
  uint index = gpu_attr_load_index(i, stride_and_offset);
  uint2 v;
  v.x = data_buf[index + 0];
  v.y = data_buf[index + 1];
  return v;
}

[[force_inline]] int3 gpu_attr_load_int3(const uint (&data_buf)[], int2 stride_and_offset, uint i)
{
  uint index = gpu_attr_load_index(i, stride_and_offset);
  int3 v;
  v.x = data_buf[index + 0];
  v.y = data_buf[index + 1];
  v.z = data_buf[index + 2];
  return v;
}

[[force_inline]] int2 gpu_attr_load_int2(const uint (&data_buf)[], int2 stride_and_offset, uint i)
{
  uint index = gpu_attr_load_index(i, stride_and_offset);
  int2 v;
  v.x = data_buf[index + 0];
  v.y = data_buf[index + 1];
  return v;
}

[[force_inline]] float4 gpu_attr_load_uint_1010102_snorm(const uint (&data_buf)[],
                                                         int2 stride_and_offset,
                                                         uint i)
{
  uint index = gpu_attr_load_index(i, stride_and_offset);
  uint v = data_buf[index];
  return gpu_attr_decode_1010102_snorm(v);
}

[[force_inline]] float4 gpu_attr_load_short4_snorm(const uint (&data_buf)[],
                                                   int2 stride_and_offset,
                                                   uint i)
{
  uint index = gpu_attr_load_index(i, stride_and_offset);
  uint v0 = data_buf[index + 0];
  uint v1 = data_buf[index + 1];
  return gpu_attr_decode_short4_to_float4_snorm(v0, v1);
}

[[force_inline]] uint4 gpu_attr_load_uchar4(const uint (&data_buf)[], uint i)
{
  uint index = gpu_attr_load_index(i >> 2u, int2(1, 0));
  return gpu_attr_decode_uchar4_to_uint4(data_buf[index]);
}

[[force_inline]] uint gpu_attr_load_uchar(const uint (&data_buf)[], uint i)
{
  uint index = gpu_attr_load_index(i >> 2u, int2(1, 0));
  uint4 v = gpu_attr_decode_uchar4_to_uint4(data_buf[index]);
  return v[i & 3u];
}

[[force_inline]] bool gpu_attr_load_bool(const uint (&data)[], uint i)
{
  uint v = gpu_attr_load_uchar(data, i);
  return v != 0u;
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "force_inline",
];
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
    FunctionDesc { name: "gpu_attr_load_index", return_type: "uint", params: "uint vertex_index, int2 stride_and_offset", attributes: "" },
    FunctionDesc { name: "gpu_attr_decode_1010102_snorm", return_type: "float4", params: "uint in_data", attributes: "" },
    FunctionDesc { name: "gpu_attr_decode_short4_to_float4_snorm", return_type: "float4", params: "uint data0, uint data1", attributes: "" },
    FunctionDesc { name: "gpu_attr_decode_uchar4_to_uint4", return_type: "uint4", params: "uint in_data", attributes: "" },
    FunctionDesc { name: "gpu_attr_load_float3", return_type: "float3", params: "const float (&data_buf)[], int2 stride_and_offset, uint i", attributes: "force_inline" },
    FunctionDesc { name: "gpu_attr_load_float2", return_type: "float2", params: "const float (&data_buf)[], int2 stride_and_offset, uint i", attributes: "force_inline" },
    FunctionDesc { name: "gpu_attr_load_uint3", return_type: "uint3", params: "const uint (&data_buf)[], int2 stride_and_offset, uint i", attributes: "force_inline" },
    FunctionDesc { name: "gpu_attr_load_uint2", return_type: "uint2", params: "const uint (&data_buf)[], int2 stride_and_offset, uint i", attributes: "force_inline" },
    FunctionDesc { name: "gpu_attr_load_int3", return_type: "int3", params: "const uint (&data_buf)[], int2 stride_and_offset, uint i", attributes: "force_inline" },
    FunctionDesc { name: "gpu_attr_load_int2", return_type: "int2", params: "const uint (&data_buf)[], int2 stride_and_offset, uint i", attributes: "force_inline" },
    FunctionDesc { name: "gpu_attr_load_uint_1010102_snorm", return_type: "float4", params: "const uint (&data_buf)[], int2 stride_and_offset, uint i", attributes: "force_inline" },
    FunctionDesc { name: "gpu_attr_load_short4_snorm", return_type: "float4", params: "const uint (&data_buf)[], int2 stride_and_offset, uint i", attributes: "force_inline" },
    FunctionDesc { name: "gpu_attr_load_uchar4", return_type: "uint4", params: "const uint (&data_buf)[], uint i", attributes: "force_inline" },
    FunctionDesc { name: "gpu_attr_load_uchar", return_type: "uint", params: "const uint (&data_buf)[], uint i", attributes: "force_inline" },
    FunctionDesc { name: "gpu_attr_load_bool", return_type: "bool", params: "const uint (&data)[], uint i", attributes: "force_inline" },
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


pub fn gpu_attr_load_index(vertex_index: u32, stride_and_offset: [i32; 2]) -> u32 {
    vertex_index.wrapping_mul(stride_and_offset[0] as u32)
        .wrapping_add(stride_and_offset[1] as u32)
}
fn snorm_from_bits(v: u32, bits: u32) -> f32 {
    let mask = (1u32 << bits) - 1;
    let half = (1u32 << (bits - 1)) - 1;
    let field = v & mask;
    if field > half {
        -((!v & half) as f32) / half as f32
    } else {
        field as f32 / half as f32
    }
}
pub fn gpu_attr_decode_1010102_snorm(in_data: u32) -> Vec4 {
    [
        snorm_from_bits(in_data, 10),
        snorm_from_bits(in_data >> 10, 10),
        snorm_from_bits(in_data >> 20, 10),
        snorm_from_bits(in_data >> 30, 2),
    ]
}
pub fn unpack_snorm2x16(data: u32) -> Vec2 {
    [snorm_from_bits(data, 16), snorm_from_bits(data >> 16, 16)]
}
pub fn gpu_attr_decode_short4_to_float4_snorm(data0: u32, data1: u32) -> Vec4 {
    let a = unpack_snorm2x16(data0);
    let b = unpack_snorm2x16(data1);
    [a[0], a[1], b[0], b[1]]
}
pub fn gpu_attr_decode_uchar4_to_uint4(in_data: u32) -> [u32; 4] {
    [in_data & 0xFF, (in_data >> 8) & 0xFF, (in_data >> 16) & 0xFF, (in_data >> 24) & 0xFF]
}
pub fn gpu_attr_load_float3(data: &[f32], stride_and_offset: [i32; 2], i: u32) -> Vec3 {
    let idx = gpu_attr_load_index(i, stride_and_offset) as usize;
    [data[idx], data[idx + 1], data[idx + 2]]
}
pub fn gpu_attr_load_float2(data: &[f32], stride_and_offset: [i32; 2], i: u32) -> Vec2 {
    let idx = gpu_attr_load_index(i, stride_and_offset) as usize;
    [data[idx], data[idx + 1]]
}
pub fn gpu_attr_load_uint3(data: &[u32], stride_and_offset: [i32; 2], i: u32) -> [u32; 3] {
    let idx = gpu_attr_load_index(i, stride_and_offset) as usize;
    [data[idx], data[idx + 1], data[idx + 2]]
}
pub fn gpu_attr_load_uint2(data: &[u32], stride_and_offset: [i32; 2], i: u32) -> [u32; 2] {
    let idx = gpu_attr_load_index(i, stride_and_offset) as usize;
    [data[idx], data[idx + 1]]
}
pub fn gpu_attr_load_int3(data: &[u32], stride_and_offset: [i32; 2], i: u32) -> [i32; 3] {
    let v = gpu_attr_load_uint3(data, stride_and_offset, i);
    [v[0] as i32, v[1] as i32, v[2] as i32]
}
pub fn gpu_attr_load_int2(data: &[u32], stride_and_offset: [i32; 2], i: u32) -> [i32; 2] {
    let v = gpu_attr_load_uint2(data, stride_and_offset, i);
    [v[0] as i32, v[1] as i32]
}
pub fn gpu_attr_load_uint_1010102_snorm(data: &[u32], stride_and_offset: [i32; 2], i: u32) -> Vec4 {
    gpu_attr_decode_1010102_snorm(data[gpu_attr_load_index(i, stride_and_offset) as usize])
}
pub fn gpu_attr_load_short4_snorm(data: &[u32], stride_and_offset: [i32; 2], i: u32) -> Vec4 {
    let idx = gpu_attr_load_index(i, stride_and_offset) as usize;
    gpu_attr_decode_short4_to_float4_snorm(data[idx], data[idx + 1])
}
pub fn gpu_attr_load_uchar4(data: &[u32], i: u32) -> [u32; 4] {
    gpu_attr_decode_uchar4_to_uint4(data[gpu_attr_load_index(i >> 2, [1, 0]) as usize])
}
pub fn gpu_attr_load_uchar(data: &[u32], i: u32) -> u32 {
    gpu_attr_load_uchar4(data, i)[(i & 3) as usize]
}
pub fn gpu_attr_load_bool(data: &[u32], i: u32) -> bool { gpu_attr_load_uchar(data, i) != 0 }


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
