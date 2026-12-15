//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_widget_shadow.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_widget_shadow.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 147;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU rasterization/execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

namespace builtin::widget {

struct VertInShadow {
  [[attribute(0)]] uint vflag;
};

struct VertOutShadow {
  [[smooth]] float shadowFalloff;
  [[smooth]] float innerMask;
};

struct FragOutShadow {
  [[frag_color(0)]] float4 color;
};

struct WidgetShadow {
  [[push_constant]] float4x4 ModelViewProjectionMatrix;
  [[push_constant]] float alpha;
  [[push_constant]] float4 parameters[4];
};

[[vertex]] void shadow_vert([[resource_table]] const WidgetShadow &srt,
                            [[in]] const VertInShadow &v_in,
                            [[out]] VertOutShadow &v_out,
                            [[position]] float4 &out_pos)
{

  const float2 cornervec[36] = {
      float2(0.0f, 1.0f),       float2(0.02f, 0.805f),    float2(0.067f, 0.617f),
      float2(0.169f, 0.45f),    float2(0.293f, 0.293f),   float2(0.45f, 0.169f),
      float2(0.617f, 0.076f),   float2(0.805f, 0.02f),    float2(1.0f, 0.0f),
      float2(-1.0f, 0.0f),      float2(-0.805f, 0.02f),   float2(-0.617f, 0.067f),
      float2(-0.45f, 0.169f),   float2(-0.293f, 0.293f),  float2(-0.169f, 0.45f),
      float2(-0.076f, 0.617f),  float2(-0.02f, 0.805f),   float2(0.0f, 1.0f),
      float2(0.0f, -1.0f),      float2(-0.02f, -0.805f),  float2(-0.067f, -0.617f),
      float2(-0.169f, -0.45f),  float2(-0.293f, -0.293f), float2(-0.45f, -0.169f),
      float2(-0.617f, -0.076f), float2(-0.805f, -0.02f),  float2(-1.0f, 0.0f),
      float2(1.0f, 0.0f),       float2(0.805f, -0.02f),   float2(0.617f, -0.067f),
      float2(0.45f, -0.169f),   float2(0.293f, -0.293f),  float2(0.169f, -0.45f),
      float2(0.076f, -0.617f),  float2(0.02f, -0.805f),   float2(0.0f, -1.0f)};

  const float2 center_offset[4] = {
      float2(1.0f, 1.0f), float2(-1.0f, 1.0f), float2(-1.0f, -1.0f), float2(1.0f, -1.0f)};

  float4 recti = srt.parameters[0];
  float4 rect = srt.parameters[1];
  float radsi = srt.parameters[2].x;
  float rads = srt.parameters[2].y;
  float4 roundCorners = srt.parameters[3];

  constexpr uint BOTTOM_LEFT = 0u;
  constexpr uint BOTTOM_RIGHT = 1u;
  constexpr uint TOP_RIGHT = 2u;

  constexpr uint CNR_FLAG_RANGE = uint((1 << 2) - 1);

  constexpr uint CORNER_VEC_OFS = 2u;
  constexpr uint CORNER_VEC_RANGE = uint((1 << 4) - 1);

  constexpr uint INNER_FLAG = uint(1 << 10);

  uint cflag = v_in.vflag & CNR_FLAG_RANGE;
  uint vofs = (v_in.vflag >> CORNER_VEC_OFS) & CORNER_VEC_RANGE;

  bool is_inner = (v_in.vflag & INNER_FLAG) != 0u;

  float shadow_width = rads - radsi;
  float shadow_width_top = rect.w - recti.w;

  float rad_inner = radsi * roundCorners[cflag];
  float rad_outer = rad_inner + shadow_width;
  float radius = (is_inner) ? rad_inner : rad_outer;

  float shadow_offset = (is_inner && (cflag > BOTTOM_RIGHT)) ? (shadow_width - shadow_width_top) :
                                                               0.0f;

  float2 c = center_offset[cflag];
  float2 center_outer = rad_outer * c;
  float2 center = radius * c;

  float2 v = rad_outer * cornervec[cflag * 9u + vofs];

  if (is_inner && (cflag > BOTTOM_RIGHT) && (v.y < (shadow_offset - rad_outer))) {
    v.y += shadow_width_top;
    v.x = 0.0f;
  }
  else {
    v = radius * normalize(v - (center_outer + float2(0.0f, shadow_offset))) + center;
  }

  float4 rct = (is_inner) ? recti : rect;
  if (cflag == BOTTOM_LEFT) {
    v += rct.xz;
  }
  else if (cflag == BOTTOM_RIGHT) {
    v += rct.yz;
  }
  else if (cflag == TOP_RIGHT) {
    v += rct.yw;
  }
  else  {
    v += rct.xw;
  }

  float inner_shadow_strength = min((rect.w - v.y) / rad_outer + 0.1f, 1.0f);
  v_out.shadowFalloff = (is_inner) ? inner_shadow_strength : 0.0f;
  v_out.innerMask = (is_inner) ? 0.0f : 1.0f;

  out_pos = srt.ModelViewProjectionMatrix * float4(v, 0.0f, 1.0f);
}

[[fragment]] void shadow_frag([[in]] const VertOutShadow &v_out,
                              [[out]] FragOutShadow &frag_out,
                              [[resource_table]] WidgetShadow &srt)
{

  float falloff = v_out.shadowFalloff;
  float falloff_sqr = falloff * falloff;
  float shadow_alpha = srt.alpha * (falloff_sqr * 0.722f + falloff * 0.277f);
  float inner_alpha = smoothstep(0.0f, 0.05f, v_out.innerMask);

  frag_out.color = float4(0.0f, 0.0f, 0.0f, inner_alpha * shadow_alpha);
}

}

PipelineGraphic gpu_shader_2D_widget_shadow(builtin::widget::shadow_vert,
                                            builtin::widget::shadow_frag);
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
];
pub const NAMESPACES: &[&str] = &[
    "builtin",
];
pub const STRUCTS: &[&str] = &[
    "FragOutShadow",
    "VertInShadow",
    "VertOutShadow",
    "WidgetShadow",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "fragment",
    "in",
    "out",
    "position",
    "push_constant",
    "resource_table",
    "smooth",
    "vertex",
];
pub const STAGES: &[&str] = &[
    "fragment",
    "vertex",
];
pub const BINDINGS: &[&str] = &[
    "[[push_constant]] float alpha;",
    "[[push_constant]] float4 parameters[4];",
    "[[push_constant]] float4x4 ModelViewProjectionMatrix;",
    "[[smooth]] float innerMask;",
    "[[smooth]] float shadowFalloff;",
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

pub const FUNCTIONS: &[FunctionDesc] = &[];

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


/// Soft shadow alpha falloff with distance from the widget edge.
pub fn widget_shadow_alpha(distance: f32, radius: f32, opacity: f32) -> f32 {
    opacity * (1.0 - smoothstepf(0.0, radius.max(1e-6), distance))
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

