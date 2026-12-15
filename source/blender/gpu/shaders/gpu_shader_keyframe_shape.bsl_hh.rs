//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_keyframe_shape.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_keyframe_shape.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 186;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU rasterization/execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "GPU_shader_shared.hh"
#include "gpu_shader_utildefines.bsl.hh"

namespace builtin::keyframe {

struct VertIn {
  [[attribute(0)]] float4 color;
  [[attribute(1)]] float4 outlineColor;
  [[attribute(2)]] float2 pos;
  [[attribute(3)]] float size;
  [[attribute(4)]] uint flags;
};

struct VertOut {
  [[flat]] float4 finalColor;
  [[flat]] float4 finalOutlineColor;
  [[flat]] float4 radii;
  [[flat]] float4 thresholds;
  [[flat]] uint finalFlags;
};

struct FragOut {
  [[frag_color(0)]] float4 color;
};

struct Resources {
  [[push_constant]] float4x4 ModelViewProjectionMatrix;
  [[push_constant]] float2 ViewportSize;
  [[push_constant]] float outline_scale;
};

#define line_falloff 1.0f
#define circle_scale sqrt(2.0f / 3.1416f)
#define square_scale sqrt(0.5f)
#define diagonal_scale sqrt(0.5f)

#define minmax_bias 0.7f
#define minmax_scale sqrt(1.0f / (1.0f + 1.0f / minmax_bias))

float2 line_thresholds(float width)
{
  return float2(max(0.0f, width - line_falloff), width);
}

[[vertex]] void vert_main([[resource_table]] const Resources &srt,
                          [[in]] const VertIn &v_in,
                          [[out]] VertOut &v_out,
                          [[position]] float4 &out_pos,
                          [[point_size]] float &out_pt_size)
{
  out_pos = srt.ModelViewProjectionMatrix * float4(v_in.pos, 0.0f, 1.0f);

  if (srt.ViewportSize.x > 0) {
    float2 scale = srt.ViewportSize * 0.5f;
    float2 px_pos = (out_pos.xy + 1) * scale;
    float2 adj_pos = round(px_pos - 0.5f) + 0.5f;
    out_pos.xy = adj_pos / scale - 1;
  }

  v_out.finalColor = v_in.color;
  v_out.finalOutlineColor = v_in.outlineColor;
  v_out.finalFlags = v_in.flags;

  if (!flag_test(v_in.flags,
                 GPU_KEYFRAME_SHAPE_DIAMOND | GPU_KEYFRAME_SHAPE_CIRCLE |
                     GPU_KEYFRAME_SHAPE_CLIPPED_VERTICAL | GPU_KEYFRAME_SHAPE_CLIPPED_HORIZONTAL))
  {
    v_out.finalFlags |= GPU_KEYFRAME_SHAPE_DIAMOND;
  }

  float half_width = (0.06f + (v_in.size - 10) * 0.04f);
  float line_width = half_width + line_falloff;

  v_out.thresholds.xy = line_thresholds(line_width * srt.outline_scale);

  v_out.thresholds.zw = line_thresholds(line_width * 1.6f);

  float ext_radius = round(0.5f * v_in.size) + v_out.thresholds.x;

  out_pt_size = ceil(ext_radius + v_out.thresholds.y) * 2 + 1;

  v_out.radii[0] = ext_radius * diagonal_scale;

  v_out.radii[1] = ext_radius * circle_scale;

  v_out.radii[2] = round(ext_radius * square_scale);

  v_out.radii[3] = -line_falloff;

  v_out.radii /= out_pt_size;
  v_out.thresholds /= out_pt_size;
}

[[fragment]] void frag_main([[point_coord]] const float2 pt_coord,
                            [[in]] const VertOut &v_out,
                            [[out]] FragOut &frag_out)
{
  float2 pos = pt_coord - float2(0.5f);
  float2 absPos = abs(pos);
  float radius = (absPos.x + absPos.y) * diagonal_scale;

  float outline_dist = -1.0f;

  if (flag_test(v_out.finalFlags, GPU_KEYFRAME_SHAPE_DIAMOND)) {
    outline_dist = max(outline_dist, radius - v_out.radii[0]);
  }

  if (flag_test(v_out.finalFlags, GPU_KEYFRAME_SHAPE_CIRCLE)) {
    radius = length(absPos);

    outline_dist = max(outline_dist, radius - v_out.radii[1]);
  }

  if (flag_test(v_out.finalFlags, GPU_KEYFRAME_SHAPE_CLIPPED_VERTICAL)) {
    outline_dist = max(outline_dist, absPos.y - v_out.radii[2]);
  }

  if (flag_test(v_out.finalFlags, GPU_KEYFRAME_SHAPE_CLIPPED_HORIZONTAL)) {
    outline_dist = max(outline_dist, absPos.x - v_out.radii[2]);
  }

  float alpha = 1 - smoothstep(v_out.thresholds[0], v_out.thresholds[1], abs(outline_dist));

  if (outline_dist < 0) {

    if (flag_test(v_out.finalFlags, GPU_KEYFRAME_SHAPE_INNER_DOT)) {
      alpha = max(alpha, 1 - smoothstep(v_out.thresholds[2], v_out.thresholds[3], length(absPos)));
    }

    if (flag_test(v_out.finalFlags,
                  GPU_KEYFRAME_SHAPE_ARROW_END_MAX | GPU_KEYFRAME_SHAPE_ARROW_END_MIN))
    {
      float ypos = -1.0f;

      if (flag_test(v_out.finalFlags, GPU_KEYFRAME_SHAPE_ARROW_END_MAX)) {
        ypos = max(ypos, pos.y);
      }

      if (flag_test(v_out.finalFlags, GPU_KEYFRAME_SHAPE_ARROW_END_MIN)) {
        ypos = max(ypos, -pos.y);
      }

      float minmax_dist = (ypos - v_out.radii[3]) - absPos.x * minmax_bias;
      float minmax_step = smoothstep(
          v_out.thresholds[0], v_out.thresholds[1], minmax_dist * minmax_scale);

      float minmax_alpha = flag_test(v_out.finalFlags, GPU_KEYFRAME_SHAPE_ARROW_END_MIXED) ?
                               0.55f :
                               0.85f;

      alpha = max(alpha, minmax_step * minmax_alpha);
    }

    frag_out.color = mix(v_out.finalColor, v_out.finalOutlineColor, alpha);
  }

  else {
    frag_out.color = float4(v_out.finalOutlineColor.rgb, v_out.finalOutlineColor.a * alpha);
  }
}
}

PipelineGraphic gpu_shader_keyframe_shape(builtin::keyframe::vert_main,
                                          builtin::keyframe::frag_main);
"###;

pub const INCLUDES: &[&str] = &[
    "GPU_shader_shared.hh",
    "gpu_shader_utildefines.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[
    "builtin",
];
pub const STRUCTS: &[&str] = &[
    "FragOut",
    "Resources",
    "VertIn",
    "VertOut",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "flat",
    "fragment",
    "in",
    "out",
    "point_coord",
    "point_size",
    "position",
    "push_constant",
    "resource_table",
    "vertex",
];
pub const STAGES: &[&str] = &[
    "fragment",
    "vertex",
];
pub const BINDINGS: &[&str] = &[
    "[[flat]] float4 finalColor;",
    "[[flat]] float4 finalOutlineColor;",
    "[[flat]] float4 radii;",
    "[[flat]] float4 thresholds;",
    "[[flat]] uint finalFlags;",
    "[[push_constant]] float outline_scale;",
    "[[push_constant]] float2 ViewportSize;",
    "[[push_constant]] float4x4 ModelViewProjectionMatrix;",
];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[
    "#define line_falloff 1.0f",
    "#define circle_scale sqrt(2.0f / 3.1416f)",
    "#define square_scale sqrt(0.5f)",
    "#define diagonal_scale sqrt(0.5f)",
    "#define minmax_bias 0.7f",
    "#define minmax_scale sqrt(1.0f / (1.0f + 1.0f / minmax_bias))",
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
    FunctionDesc { name: "line_thresholds", return_type: "float2", params: "float width", attributes: "" },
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

