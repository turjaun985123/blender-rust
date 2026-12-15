//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_math_quaternion.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_math_quaternion.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 74;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

struct Quaternion {
  float x, y, z, w;

  static Quaternion identity()
  {
    return {1, 0, 0, 0};
  }

  static Quaternion from_float4(float4 v)
  {
    return Quaternion{.x = v.x, .y = v.y, .z = v.z, .w = v.w};
  }

  float4 as_float4() const
  {
    return float4(this->x, this->y, this->z, this->w);
  }
};

Quaternion math_quaternion_multiply(Quaternion a, Quaternion b)
{
  Quaternion result;
  result.x = a.x * b.x - a.y * b.y - a.z * b.z - a.w * b.w;
  result.y = a.x * b.y + a.y * b.x + a.z * b.w - a.w * b.z;
  result.z = a.x * b.z - a.y * b.w + a.z * b.x + a.w * b.y;
  result.w = a.x * b.w + a.y * b.z - a.z * b.y + a.w * b.x;
  return result;
}

Quaternion quaternion_conjugate(Quaternion q)
{
  return {q.x, -q.y, -q.z, -q.w};
}

float3 transform_point_by_quaternion(Quaternion q, float3 v)
{
  const Quaternion v_quat = {0.0f, v.x, v.y, v.z};
  const Quaternion result = math_quaternion_multiply(math_quaternion_multiply(q, v_quat),
                                                     quaternion_conjugate(q));
  return float3(result.y, result.z, result.w);
}

float3x3 quaternion_to_float3x3(Quaternion q)
{
  float3x3 result;

  result[0][0] = 1.0f - 2.0f * (q.y * q.y + q.z * q.z);
  result[0][1] = 2.0f * (q.x * q.y + q.w * q.z);
  result[0][2] = 2.0f * (q.x * q.z - q.w * q.y);

  result[1][0] = 2.0f * (q.x * q.y - q.w * q.z);
  result[1][1] = 1.0f - 2.0f * (q.x * q.x + q.z * q.z);
  result[1][2] = 2.0f * (q.y * q.z + q.w * q.x);

  result[2][0] = 2.0f * (q.x * q.z + q.w * q.y);
  result[2][1] = 2.0f * (q.y * q.z - q.w * q.x);
  result[2][2] = 1.0f - 2.0f * (q.x * q.x + q.y * q.y);

  return result;
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[
    "Quaternion",
];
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
    FunctionDesc { name: "identity", return_type: "Quaternion", params: "", attributes: "" },
    FunctionDesc { name: "from_float4", return_type: "Quaternion", params: "float4 v", attributes: "" },
    FunctionDesc { name: "as_float4", return_type: "float4", params: "", attributes: "" },
    FunctionDesc { name: "math_quaternion_multiply", return_type: "Quaternion", params: "Quaternion a, Quaternion b", attributes: "" },
    FunctionDesc { name: "quaternion_conjugate", return_type: "Quaternion", params: "Quaternion q", attributes: "" },
    FunctionDesc { name: "transform_point_by_quaternion", return_type: "float3", params: "Quaternion q, float3 v", attributes: "" },
    FunctionDesc { name: "quaternion_to_float3x3", return_type: "float3x3", params: "Quaternion q", attributes: "" },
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

/// Quaternion stored as [w, x, y, z] in the x/y/z/w slots, as upstream.
pub type Quaternion = Vec4;
pub fn quaternion_conjugate(q: Quaternion) -> Quaternion { [q[0], -q[1], -q[2], -q[3]] }
pub fn math_quaternion_multiply(a: Quaternion, b: Quaternion) -> Quaternion {
    [
        a[0]*b[0] - a[1]*b[1] - a[2]*b[2] - a[3]*b[3],
        a[0]*b[1] + a[1]*b[0] + a[2]*b[3] - a[3]*b[2],
        a[0]*b[2] - a[1]*b[3] + a[2]*b[0] + a[3]*b[1],
        a[0]*b[3] + a[1]*b[2] - a[2]*b[1] + a[3]*b[0],
    ]
}
pub fn transform_point_by_quaternion(q: Quaternion, v: Vec3) -> Vec3 {
    let vq = [0.0, v[0], v[1], v[2]];
    let r = math_quaternion_multiply(math_quaternion_multiply(q, vq), quaternion_conjugate(q));
    [r[1], r[2], r[3]]
}
pub fn quaternion_normalize(q: Quaternion) -> Quaternion {
    let l = (q[0]*q[0] + q[1]*q[1] + q[2]*q[2] + q[3]*q[3]).sqrt();
    if l == 0.0 { [1.0, 0.0, 0.0, 0.0] } else { [q[0]/l, q[1]/l, q[2]/l, q[3]/l] }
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
