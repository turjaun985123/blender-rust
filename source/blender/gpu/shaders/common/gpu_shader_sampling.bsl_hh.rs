//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_sampling.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_sampling.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 307;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_math_base.bsl.hh"
#include "gpu_shader_math_constants.bsl.hh"
#include "gpu_shader_math_safe.bsl.hh"

namespace random {

namespace detail {

float van_der_corput_radical_inverse(uint bits)
{
#if 0
  bits = (bits << 16u) | (bits >> 16u);
  bits = ((bits & 0x55555555u) << 1u) | ((bits & 0xAAAAAAAAu) >> 1u);
  bits = ((bits & 0x33333333u) << 2u) | ((bits & 0xCCCCCCCCu) >> 2u);
  bits = ((bits & 0x0F0F0F0Fu) << 4u) | ((bits & 0xF0F0F0F0u) >> 4u);
  bits = ((bits & 0x00FF00FFu) << 8u) | ((bits & 0xFF00FF00u) >> 8u);
#else
  bits = bitfieldReverse(bits);
#endif

  return float(bits) * 2.3283064365386963e-10f;
}

float interleaved_gradient(float2 v, float offset = 0.0f)
{
  return fract(offset + 52.9829189f * fract(0.06711056f * v.x + 0.00583715f * v.y));
}

uint pcg(uint u)
{
  uint state = u * 747796405u + 2891336453u;
  uint word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
  return (word >> 22u) ^ word;
}

static constexpr float pcg_rcp = 1.0f / float(0xffffffffU);

}

float interleaved_gradient(float2 pixel, float seed, float offset)
{
  pixel += seed * (float2(47, 17) * 0.695f);
  return detail::interleaved_gradient(pixel, offset);
}

float2 interleaved_gradient_2d(float2 pixel, float2 seed, float2 offset)
{
  return float2(interleaved_gradient(pixel, seed.x, offset.x),
                interleaved_gradient(pixel, seed.y, offset.y));
}

float3 interleaved_gradient_3d(float2 pixel, float3 seed, float3 offset)
{
  return float3(interleaved_gradient(pixel, seed.x, offset.x),
                interleaved_gradient(pixel, seed.y, offset.y),
                interleaved_gradient(pixel, seed.z, offset.z));
}

float pcg(float v)
{
  return detail::pcg(floatBitsToUint(v)) * detail::pcg_rcp;
}

float pcg(float2 v)
{
  uint2 u = floatBitsToUint(v);
  return detail::pcg(detail::pcg(u.x) + u.y) * detail::pcg_rcp;
}

float pcg(float3 v)
{
  uint3 u = floatBitsToUint(v);
  return detail::pcg(detail::pcg(detail::pcg(u.x) + u.y) + u.z) * detail::pcg_rcp;
}

float3 pcg_3d(float3 v)
{
  uint3 u = floatBitsToUint(v);

  u = u * 1664525u + 1013904223u;

  u.x += u.y * u.z;
  u.y += u.z * u.x;
  u.z += u.x * u.y;

  u ^= u >> 16u;

  u.x += u.y * u.z;
  u.y += u.z * u.x;
  u.z += u.x * u.y;

  return float3(u) * detail::pcg_rcp;
}

float4 pcg_4d(float4 v)
{
  uint4 u = floatBitsToUint(v);

  u = u * 1664525u + 1013904223u;

  u.x += u.y * u.w;
  u.y += u.z * u.x;
  u.z += u.x * u.y;
  u.w += u.y * u.z;

  u ^= u >> 16u;

  u.x += u.y * u.w;
  u.y += u.z * u.x;
  u.z += u.x * u.y;
  u.w += u.y * u.z;

  return float4(u) * detail::pcg_rcp;
}

template<typename T> float2 hammersley_2d(T i, T sample_count)
{
  float2 rand;
  rand.x = float(i) / float(sample_count);
  rand.y = detail::van_der_corput_radical_inverse(uint(i));
  return rand;
}
template float2 hammersley_2d<float>(float i, float sample_count);
template float2 hammersley_2d<uint>(uint i, uint sample_count);
template float2 hammersley_2d<int>(int i, int sample_count);

}

float2 sample_circle(float rand)
{
  float phi = (rand - 0.5f) * M_TAU;
  float cos_phi = cos(phi);
  float sin_phi = sqrt(1.0f - square(cos_phi)) * sign(phi);
  return float2(cos_phi, sin_phi);
}

float2 sample_disk(float2 rand)
{
  return sample_circle(rand.y) * sqrt(rand.x);
}

float3 sample_cylinder(float2 rand)
{
  return float3(rand.x, sample_circle(rand.y));
}

float3 sample_sphere(float2 rand)
{
  float cos_theta = rand.x * 2.0f - 1.0f;
  float sin_theta = safe_sqrt(1.0f - cos_theta * cos_theta);
  return float3(sin_theta * sample_circle(rand.y), cos_theta);
}

float3 sample_ball(float3 rand)
{

  return sample_sphere(rand.xy) * sqrt(sqrt(rand.z));
}

float3 sample_hemisphere(float2 rand)
{
  float cos_theta = rand.x;
  float sin_theta = safe_sqrt(1.0f - square(cos_theta));
  return float3(sin_theta * sample_circle(rand.y), cos_theta);
}

float3 sample_uniform_cone(float2 rand, float cos_angle)
{
  float cos_theta = mix(cos_angle, 1.0f, rand.x);
  float sin_theta = safe_sqrt(1.0f - square(cos_theta));
  return float3(sin_theta * sample_circle(rand.y), cos_theta);
}

float3 sample_cos_hemisphere(const float2 rand)
{
  const float cos_theta = safe_sqrt(rand.x);
  const float sin_theta = safe_sqrt(1.0f - rand.x);
  return float3(sin_theta * sample_circle(rand.y), cos_theta);
}

float3 sample_cos_hemisphere(const float3 rand_cylinder)
{
  const float cos_theta = safe_sqrt(rand_cylinder.x);
  return float3(rand_cylinder.yz * sin_from_cos(cos_theta), cos_theta);
}

float3 sample_cos_hemisphere(const float3 rand_cylinder, float &pdf)
{
  const float3 dir = sample_cos_hemisphere(rand_cylinder);
  pdf = dir.z * M_1_PI;
  return dir;
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_math_base.bsl.hh",
    "gpu_shader_math_constants.bsl.hh",
    "gpu_shader_math_safe.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[
    "random",
    "detail",
];
pub const STRUCTS: &[&str] = &[];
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
    FunctionDesc { name: "van_der_corput_radical_inverse", return_type: "float", params: "uint bits", attributes: "" },
    FunctionDesc { name: "interleaved_gradient", return_type: "float", params: "float2 v, float offset = 0.0f", attributes: "" },
    FunctionDesc { name: "pcg", return_type: "uint", params: "uint u", attributes: "" },
    FunctionDesc { name: "interleaved_gradient", return_type: "float", params: "float2 pixel, float seed, float offset", attributes: "" },
    FunctionDesc { name: "interleaved_gradient_2d", return_type: "float2", params: "float2 pixel, float2 seed, float2 offset", attributes: "" },
    FunctionDesc { name: "interleaved_gradient_3d", return_type: "float3", params: "float2 pixel, float3 seed, float3 offset", attributes: "" },
    FunctionDesc { name: "pcg", return_type: "float", params: "float v", attributes: "" },
    FunctionDesc { name: "pcg", return_type: "float", params: "float2 v", attributes: "" },
    FunctionDesc { name: "pcg", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "pcg_3d", return_type: "float3", params: "float3 v", attributes: "" },
    FunctionDesc { name: "pcg_4d", return_type: "float4", params: "float4 v", attributes: "" },
    FunctionDesc { name: "hammersley_2d", return_type: "float2", params: "T i, T sample_count", attributes: "" },
    FunctionDesc { name: "sample_circle", return_type: "float2", params: "float rand", attributes: "" },
    FunctionDesc { name: "sample_disk", return_type: "float2", params: "float2 rand", attributes: "" },
    FunctionDesc { name: "sample_cylinder", return_type: "float3", params: "float2 rand", attributes: "" },
    FunctionDesc { name: "sample_sphere", return_type: "float3", params: "float2 rand", attributes: "" },
    FunctionDesc { name: "sample_ball", return_type: "float3", params: "float3 rand", attributes: "" },
    FunctionDesc { name: "sample_hemisphere", return_type: "float3", params: "float2 rand", attributes: "" },
    FunctionDesc { name: "sample_uniform_cone", return_type: "float3", params: "float2 rand, float cos_angle", attributes: "" },
    FunctionDesc { name: "sample_cos_hemisphere", return_type: "float3", params: "const float2 rand", attributes: "" },
    FunctionDesc { name: "sample_cos_hemisphere", return_type: "float3", params: "const float3 rand_cylinder", attributes: "" },
    FunctionDesc { name: "sample_cos_hemisphere", return_type: "float3", params: "const float3 rand_cylinder, float &pdf", attributes: "" },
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

/// Van der Corput radical inverse in base 2.
pub fn radical_inverse_vdc(mut bits: u32) -> f32 {
    bits = (bits << 16) | (bits >> 16);
    bits = ((bits & 0x5555_5555) << 1) | ((bits & 0xAAAA_AAAA) >> 1);
    bits = ((bits & 0x3333_3333) << 2) | ((bits & 0xCCCC_CCCC) >> 2);
    bits = ((bits & 0x0F0F_0F0F) << 4) | ((bits & 0xF0F0_F0F0) >> 4);
    bits = ((bits & 0x00FF_00FF) << 8) | ((bits & 0xFF00_FF00) >> 8);
    bits as f32 * 2.328_306_4e-10
}
pub fn hammersley_2d(i: u32, n: u32) -> Vec2 {
    [i as f32 / n.max(1) as f32, radical_inverse_vdc(i)]
}
/// Cosine-weighted hemisphere sample from two uniform values in [0,1).
pub fn sample_cosine_hemisphere(u: Vec2) -> Vec3 {
    let r = u[0].sqrt();
    let phi = 2.0 * std::f32::consts::PI * u[1];
    [r * phi.cos(), r * phi.sin(), (1.0 - u[0]).max(0.0).sqrt()]
}
pub fn fibonacci_sphere(i: u32, n: u32) -> Vec3 {
    let golden = std::f32::consts::PI * (3.0 - 5.0f32.sqrt());
    let y = 1.0 - (i as f32 / (n.max(1) - 1).max(1) as f32) * 2.0;
    let r = (1.0 - y * y).max(0.0).sqrt();
    let theta = golden * i as f32;
    [theta.cos() * r, y, theta.sin() * r]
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
