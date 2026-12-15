//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_debug_gradients.bsl.hh`.
//!
//! Self-contained Rust mirror; not module-wired. Written, not run
//! (write-only program: no build or test execution in this batch).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_debug_gradients.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 36;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: comment-stripped source embedded with descriptors and CPU mirror; GPU execution and full overload set not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

float3 neon_gradient(float t)
{
  float tt = abs(0.43f - t) * 1.7f;
  return clamp(float3(t * 1.3f + 0.1f, tt * tt, (1.0f - t) * 1.7f), 0.0f, 1.0f);
}
float3 heatmap_gradient(float t)
{
  float a = pow(t, 1.5f) * 0.8f + 0.2f;
  float b = smoothstep(0.0f, 0.35f, t) + t * 0.5f;
  float c = smoothstep(0.5f, 1.0f, t);
  float d = max(1.0f - t * 1.7f, t * 7.0f - 6.0f);
  return clamp(a * float3(b, c, d), float3(0.0f), float3(1.0f));
}
float3 hue_gradient(float t)
{
  float3 p = abs(fract(t + float3(1.0f, 2.0f / 3.0f, 1.0f / 3.0f)) * 6.0f - 3.0f);
  return (clamp(p - 1.0f, 0.0f, 1.0f));
}
float3 green_to_red_gradient(float t)
{
  return mix(float3(0.0f, 1.0f, 0.0f), float3(1.0f, 0.0f, 0.0f), t);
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
    FunctionDesc { name: "neon_gradient", return_type: "float3", params: "float t", attributes: "" },
    FunctionDesc { name: "heatmap_gradient", return_type: "float3", params: "float t", attributes: "" },
    FunctionDesc { name: "hue_gradient", return_type: "float3", params: "float t", attributes: "" },
    FunctionDesc { name: "green_to_red_gradient", return_type: "float3", params: "float t", attributes: "" },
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


fn clamp3(v: Vec3) -> Vec3 { [clampf(v[0],0.0,1.0), clampf(v[1],0.0,1.0), clampf(v[2],0.0,1.0)] }
pub fn neon_gradient(t: f32) -> Vec3 {
    let tt = (0.43 - t).abs() * 1.7;
    clamp3([t * 1.3 + 0.1, tt * tt, (1.0 - t) * 1.7])
}
pub fn heatmap_gradient(t: f32) -> Vec3 {
    let a = t.powf(1.5) * 0.8 + 0.2;
    let b = smoothstepf(0.0, 0.35, t) + t * 0.5;
    let c = smoothstepf(0.5, 1.0, t);
    let d = (1.0 - t * 1.7).max(t * 7.0 - 6.0);
    clamp3([a * b, a * c, a * d])
}
pub fn hue_gradient(t: f32) -> Vec3 {
    let offs = [1.0f32, 2.0 / 3.0, 1.0 / 3.0];
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let p = ((t + offs[i]).fract() * 6.0 - 3.0).abs();
        out[i] = clampf(p - 1.0, 0.0, 1.0);
    }
    out
}
pub fn green_to_red_gradient(t: f32) -> Vec3 { mix3([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], t) }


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
