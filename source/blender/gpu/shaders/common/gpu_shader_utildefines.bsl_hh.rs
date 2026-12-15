//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_utildefines.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_utildefines.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 111;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

#define FLT_11_MAX uintBitsToFloat(0x477E0000)
#define FLT_10_MAX uintBitsToFloat(0x477C0000)
#define FLT_11_11_10_MAX float3(FLT_11_MAX, FLT_11_MAX, FLT_10_MAX)

#define UNPACK2(a) (a)[0], (a)[1]
#define UNPACK3(a) (a)[0], (a)[1], (a)[2]
#define UNPACK4(a) (a)[0], (a)[1], (a)[2], (a)[3]

#define in_range_inclusive(val, min_v, max_v) (all(greaterThanEqual(val, min_v)) && all(lessThanEqual(val, max_v)))
#define in_range_exclusive(val, min_v, max_v) (all(greaterThan(val, min_v)) && all(lessThan(val, max_v)))
#define in_texture_range(texel, tex) (all(greaterThanEqual(texel, int2(0))) && all(lessThan(texel, textureSize(tex, 0).xy)))
#define in_image_range(texel, tex) (all(greaterThanEqual(texel, int2(0))) && all(lessThan(texel, imageSize(tex).xy)))

#define weighted_sum(val0, val1, val2, val3, weights) ((val0 * weights[0] + val1 * weights[1] + val2 * weights[2] + val3 * weights[3]) * safe_rcp(weights[0] + weights[1] + weights[2] + weights[3]))

bool flag_test(uint flag, uint val)
{
  return (flag & val) != 0u;
}
bool flag_test(int flag, uint val)
{
  return flag_test(uint(flag), val);
}
bool flag_test(int flag, int val)
{
  return (flag & val) != 0;
}

void set_flag_from_test(uint &value, bool test, uint flag)
{
  if (test) {
    value |= flag;
  }
  else {
    value &= ~flag;
  }
}
void set_flag_from_test(int &value, bool test, int flag)
{
  if (test) {
    value |= flag;
  }
  else {
    value &= ~flag;
  }
}

bool bitmask64_test(uint2 bitmask, uint bit_index)
{
  uint bitmask32 = (bit_index >= 32u) ? bitmask.y : bitmask.x;
  return flag_test(bitmask32, 1u << (bit_index & 0x1Fu));
}

uint packUvec2x16(uint2 a)
{
  a = (a & 0xFFFFu) << uint2(0u, 16u);
  return a.x | a.y;
}
uint2 unpackUvec2x16(uint a)
{
  return (uint2(a) >> uint2(0u, 16u)) & uint2(0xFFFFu);
}

uint packUvec4x8(uint4 a)
{
  a = (a & 0xFFu) << uint4(0u, 8u, 16u, 24u);
  return a.x | a.y | a.z | a.w;
}
uint4 unpackUvec4x8(uint a)
{
  return (uint4(a) >> uint4(0u, 8u, 16u, 24u)) & uint4(0xFFu);
}

int floatBitsToOrderedInt(float value)
{

  int int_value = floatBitsToInt(value);
  return (int_value < 0) ? (int_value ^ 0x7FFFFFFF) : int_value;
}
float orderedIntBitsToFloat(int int_value)
{
  return intBitsToFloat((int_value < 0) ? (int_value ^ 0x7FFFFFFF) : int_value);
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[
    "#define FLT_11_MAX uintBitsToFloat(0x477E0000)",
    "#define FLT_10_MAX uintBitsToFloat(0x477C0000)",
    "#define FLT_11_11_10_MAX float3(FLT_11_MAX, FLT_11_MAX, FLT_10_MAX)",
    "#define UNPACK2(a) (a)[0], (a)[1]",
    "#define UNPACK3(a) (a)[0], (a)[1], (a)[2]",
    "#define UNPACK4(a) (a)[0], (a)[1], (a)[2], (a)[3]",
    "#define in_range_inclusive(val, min_v, max_v) (all(greaterThanEqual(val, min_v)) && all(lessThanEqual(val, max_v)))",
    "#define in_range_exclusive(val, min_v, max_v) (all(greaterThan(val, min_v)) && all(lessThan(val, max_v)))",
    "#define in_texture_range(texel, tex) (all(greaterThanEqual(texel, int2(0))) && all(lessThan(texel, textureSize(tex, 0).xy)))",
    "#define in_image_range(texel, tex) (all(greaterThanEqual(texel, int2(0))) && all(lessThan(texel, imageSize(tex).xy)))",
    "#define weighted_sum(val0, val1, val2, val3, weights) ((val0 * weights[0] + val1 * weights[1] + val2 * weights[2] + val3 * weights[3]) * safe_rcp(weights[0] + weights[1] + weights[2] + weights[3]))",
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
    FunctionDesc { name: "flag_test", return_type: "bool", params: "uint flag, uint val", attributes: "" },
    FunctionDesc { name: "flag_test", return_type: "bool", params: "int flag, uint val", attributes: "" },
    FunctionDesc { name: "flag_test", return_type: "bool", params: "int flag, int val", attributes: "" },
    FunctionDesc { name: "set_flag_from_test", return_type: "void", params: "uint &value, bool test, uint flag", attributes: "" },
    FunctionDesc { name: "set_flag_from_test", return_type: "void", params: "int &value, bool test, int flag", attributes: "" },
    FunctionDesc { name: "bitmask64_test", return_type: "bool", params: "uint2 bitmask, uint bit_index", attributes: "" },
    FunctionDesc { name: "packUvec2x16", return_type: "uint", params: "uint2 a", attributes: "" },
    FunctionDesc { name: "unpackUvec2x16", return_type: "uint2", params: "uint a", attributes: "" },
    FunctionDesc { name: "packUvec4x8", return_type: "uint", params: "uint4 a", attributes: "" },
    FunctionDesc { name: "unpackUvec4x8", return_type: "uint4", params: "uint a", attributes: "" },
    FunctionDesc { name: "floatBitsToOrderedInt", return_type: "int", params: "float value", attributes: "" },
    FunctionDesc { name: "orderedIntBitsToFloat", return_type: "float", params: "int int_value", attributes: "" },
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

pub fn flag_test(flag: u32, val: u32) -> bool { (val & flag) != 0 }
pub fn float_bits_to_ordered_int(value: f32) -> i32 {
    let bits = value.to_bits() as i32;
    if bits < 0 { i32::MIN - bits } else { bits }
}
pub fn ordered_int_bits_to_float(v: i32) -> f32 {
    let bits = if v < 0 { i32::MIN - v } else { v };
    f32::from_bits(bits as u32)
}
pub fn in_range_inclusive2(val: Vec2, lo: Vec2, hi: Vec2) -> bool {
    val[0] >= lo[0] && val[1] >= lo[1] && val[0] <= hi[0] && val[1] <= hi[1]
}
pub const FLT_11_MAX: f32 = f32::from_bits(0x477E_0000);
pub const FLT_10_MAX: f32 = f32::from_bits(0x477C_0000);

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
