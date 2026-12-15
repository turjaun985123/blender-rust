//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_colorspace.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_colorspace.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 69;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

namespace builtin {

struct ColorSpace {
  [[push_constant]] const bool srgbTarget;

  float4 rec709_srgb_to_output_space(float4 srgb_color) const
  {

    if (!srgbTarget) {

      return srgb_color;
    }

    float3 c = max(srgb_color.rgb, float3(0.0f));
    float3 c1 = c * (1.0f / 12.92f);
    float3 c2 = pow((c + 0.055f) * (1.0f / 1.055f), float3(2.4f));
    float4 linear_color;
    linear_color.rgb = mix(c1, c2, step(float3(0.04045f), c));
    linear_color.a = srgb_color.a;
    return linear_color;
  }

  static float4 scene_linear_to_rec709_srgb(float3x3 scene_linear_to_rec709,
                                            float4 scene_linear_color)
  {
    float3 rec709_linear = scene_linear_to_rec709 * scene_linear_color.rgb;

    float3 c = max(rec709_linear, float3(0.0f));
    float3 c1 = c * 12.92f;
    float3 c2 = 1.055f * pow(c, float3(1.0f / 2.4f)) - 0.055f;
    float4 srgb_color;
    srgb_color.rgb = mix(c1, c2, step(float3(0.0031308f), c));
    srgb_color.a = scene_linear_color.a;
    return srgb_color;
  }
};

}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
];
pub const NAMESPACES: &[&str] = &[
    "builtin",
];
pub const STRUCTS: &[&str] = &[
    "ColorSpace",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "push_constant",
];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[
    "[[push_constant]] const bool srgbTarget;",
];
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
    FunctionDesc { name: "rec709_srgb_to_output_space", return_type: "float4", params: "float4 srgb_color", attributes: "" },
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


/// sRGB channel to linear (IEC 61966-2-1 piecewise curve).
pub fn srgb_to_linear(c: f32) -> f32 {
    let c = c.max(0.0);
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}
/// Linear channel to sRGB.
pub fn linear_to_srgb(c: f32) -> f32 {
    let c = c.max(0.0);
    if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}
/// Mirror of the push-constant gated conversion: identity unless the
/// framebuffer target will re-encode to sRGB in hardware.
pub fn rec709_srgb_to_output_space(srgb_target: bool, color: Vec4) -> Vec4 {
    if !srgb_target { return color; }
    [srgb_to_linear(color[0]), srgb_to_linear(color[1]), srgb_to_linear(color[2]), color[3]]
}
/// Scene-linear (already matrix-transformed to Rec.709 linear) to sRGB.
pub fn rec709_linear_to_srgb(color: Vec4) -> Vec4 {
    [linear_to_srgb(color[0]), linear_to_srgb(color[1]), linear_to_srgb(color[2]), color[3]]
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

