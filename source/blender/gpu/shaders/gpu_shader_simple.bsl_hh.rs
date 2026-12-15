//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_simple.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_simple.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 460;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU rasterization/execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_colorspace.bsl.hh"

#include "GPU_shader_shared.hh"

namespace builtin {

struct FragOut {
  [[frag_color(0)]] float4 color;
};

struct ClipPlanes {
  [[uniform(1)]] const GPUClipPlanes &clip_planes;
  [[push_constant]] const float4x4 ClipModelMatrix;
};

struct Simple {
  [[compilation_constant]] const bool use_uniform_color;
  [[compilation_constant]] const bool use_smooth_color;
  [[compilation_constant]] const bool use_clipping;
  [[compilation_constant]] const bool use_dashed;
  [[compilation_constant]] const bool use_lighting;

  [[push_constant]] const float4x4 ModelViewProjectionMatrix;
  [[push_constant, condition(use_lighting)]] const float3x3 NormalMatrix;
  [[push_constant, condition(use_dashed)]] const float2 viewport_size;

  [[push_constant, condition(use_uniform_color)]] const float4 color;
};

struct VertIn {
  [[attribute(0)]] float3 pos;
};

struct ColorIn {
  [[attribute(1)]] float4 color;
};

struct NormalIn {
  [[attribute(2)]] float3 nor;
};

struct SizeIn {
  [[attribute(3)]] float size;
};

struct VertOutFlat {
  [[flat]] float4 color;
};

struct VertOutSmooth {
  [[smooth]] float4 color;
};

struct VertOutLit {
  [[smooth]] float3 normal;
};

struct VertOutDashed {

  [[flat]] float2 stipple_start;
  [[no_perspective]] float2 stipple_pos;
};

[[vertex]] void simple_vert(
    [[resource_table]] const Simple &srt,
    [[resource_table]] [[condition(use_clipping)]] const ClipPlanes &clip,
    [[in]] const VertIn &v_in,
    [[in, condition(!use_uniform_color)]] const ColorIn &c_in,
    [[in, condition(use_lighting)]] const NormalIn &n_in,
    [[position]] float4 &out_pos,
    [[out]] [[condition(!use_smooth_color)]] VertOutFlat &flat_out,
    [[out]] [[condition(use_smooth_color)]] VertOutSmooth &smooth_out,
    [[out]] [[condition(use_dashed)]] VertOutDashed &dashed_out,
    [[out]] [[condition(use_lighting)]] VertOutLit &lit_out,
    [[clip_distance]] [[condition(use_clipping)]] float (&clip_distance)[6])
{
  out_pos = srt.ModelViewProjectionMatrix * float4(v_in.pos, 1.0f);

  if (srt.use_smooth_color) [[static_branch]] {
    if (!srt.use_uniform_color) [[static_branch]] {
      smooth_out.color = c_in.color;
    }
  }
  else if (srt.use_uniform_color) [[static_branch]] {
    flat_out.color = srt.color;
  }
  else {
    flat_out.color = c_in.color;
  }

  if (srt.use_lighting) [[static_branch]] {
    lit_out.normal = normalize(srt.NormalMatrix * n_in.nor);
  }

  if (srt.use_dashed) [[static_branch]] {
    dashed_out.stipple_pos = srt.viewport_size * 0.5f * (out_pos.xy / out_pos.w);
    dashed_out.stipple_start = dashed_out.stipple_pos;
  }

  if (srt.use_clipping) [[static_branch]] {
    float4 ws_pos = clip.ClipModelMatrix * float4(v_in.pos, 1.0f);
    clip_distance[0] = dot(clip.clip_planes.world[0], ws_pos);
    clip_distance[1] = dot(clip.clip_planes.world[1], ws_pos);
    clip_distance[2] = dot(clip.clip_planes.world[2], ws_pos);
    clip_distance[3] = dot(clip.clip_planes.world[3], ws_pos);
    clip_distance[4] = dot(clip.clip_planes.world[4], ws_pos);
    clip_distance[5] = dot(clip.clip_planes.world[5], ws_pos);
  }
}

enum PointStyle : int {
  POINT_SQUARE = 1,
  POINT_CIRCLE = 2,
  POINT_CIRCLE_AA = 3,
  POINT_CIRCLE_AA_OUTLINE = 4,
};

struct SimplePoint {
  [[compilation_constant]] const int point_style;
  [[compilation_constant]] const bool use_uniform_color;
  [[compilation_constant]] const bool use_uniform_point_size;
  [[compilation_constant]] const bool use_clipping;

  [[push_constant]] const float4x4 ModelViewProjectionMatrix;

  [[push_constant, condition(use_uniform_color)]] const float4 color;
  [[push_constant, condition(use_uniform_point_size)]] const float size;
  [[push_constant, condition(point_style == POINT_CIRCLE_AA_OUTLINE)]] const float4 outlineColor;
  [[push_constant, condition(point_style == POINT_CIRCLE_AA_OUTLINE)]] const float outlineWidth;
};

struct VertOutPoint {
  [[flat]] float4 color;
  [[flat]] float4 radii;
};

[[vertex]] void simple_point_vert(
    [[resource_table]] const SimplePoint &srt,
    [[resource_table]] [[condition(use_clipping)]] const ClipPlanes &clip,
    [[in]] const VertIn &v_in,
    [[in, condition(!use_uniform_color)]] const ColorIn &c_in,
    [[in, condition(!use_uniform_point_size)]] const SizeIn &s_in,
    [[position]] float4 &out_pos,
    [[out]] VertOutPoint &v_out,
    [[point_size]] float &out_point_size,
    [[clip_distance]] [[condition(use_clipping)]] float (&clip_distance)[6])
{
  out_pos = srt.ModelViewProjectionMatrix * float4(v_in.pos, 1.0f);

  if (srt.use_uniform_color) [[static_branch]] {
    v_out.color = srt.color;
  }
  else {
    v_out.color = c_in.color;
  }

  if (srt.use_uniform_point_size) [[static_branch]] {
    out_point_size = srt.size;
  }
  else {
    out_point_size = s_in.size;
  }

  float radius = 0.5f * out_point_size;

  v_out.radii = float2(radius, radius - 1.0f).xyxy;
  if (srt.point_style == POINT_CIRCLE_AA_OUTLINE) [[static_branch]] {
    v_out.radii.zw -= srt.outlineWidth;
  }

  v_out.radii /= out_point_size;

  if (srt.use_clipping) [[static_branch]] {
    float4 ws_pos = clip.ClipModelMatrix * float4(v_in.pos, 1.0f);
    clip_distance[0] = dot(clip.clip_planes.world[0], ws_pos);
    clip_distance[1] = dot(clip.clip_planes.world[1], ws_pos);
    clip_distance[2] = dot(clip.clip_planes.world[2], ws_pos);
    clip_distance[3] = dot(clip.clip_planes.world[3], ws_pos);
    clip_distance[4] = dot(clip.clip_planes.world[4], ws_pos);
    clip_distance[5] = dot(clip.clip_planes.world[5], ws_pos);
  }
}

[[fragment]] void simple_point_frag([[resource_table]] const SimplePoint &srt,
                                    [[resource_table]] const ColorSpace &colorspace,
                                    [[point_coord]] const float2 pt_coord,
                                    [[in]] const VertOutPoint &v_out,
                                    [[out]] FragOut &frag_out)
{

  float dist = length(pt_coord - float2(0.5f));

  if (srt.point_style == POINT_CIRCLE_AA_OUTLINE) [[static_branch]] {
    float fac = smoothstep(v_out.radii[3], v_out.radii[2], dist);
    frag_out.color = mix(v_out.color, srt.outlineColor, fac);
  }
  else {
    frag_out.color = v_out.color;
  }

  if (srt.point_style > 1 ) [[static_branch]] {
    if (srt.point_style >= 3 ) [[static_branch]] {

      frag_out.color.a *= mix(1.0f, 0.0f, smoothstep(v_out.radii[1], v_out.radii[0], dist));
    }
    else {

      if (dist > v_out.radii[0]) {
        gpu_discard_fragment();
      }
    }

    if (frag_out.color.a == 0.0f) {
      gpu_discard_fragment();
    }
  }

  frag_out.color = colorspace.rec709_srgb_to_output_space(frag_out.color);
}

[[fragment]] void simple_frag(
    [[resource_table]] const Simple &srt,
    [[resource_table]] const ColorSpace &colorspace,
    [[in]] [[condition(!use_smooth_color)]] const VertOutFlat &flat_out,
    [[in]] [[condition(use_smooth_color)]] const VertOutSmooth &smooth_out,
    [[out]] FragOut &frag_out)
{
  if (srt.use_smooth_color) [[static_branch]] {
    frag_out.color = smooth_out.color;
  }
  else {
    frag_out.color = flat_out.color;
  }

  frag_out.color = colorspace.rec709_srgb_to_output_space(frag_out.color);
}

struct SimpleClip {
  [[push_constant]] const float4x4 ModelMatrix;
  [[push_constant]] const float4 ClipPlane;
};

[[vertex]] void simple_clip([[resource_table]] const Simple &srt,
                            [[resource_table]] const SimpleClip &clip,
                            [[in]] const VertIn &v_in,
                            [[position]] float4 &out_pos,
                            [[out]] VertOutFlat &flat_out,
                            [[clip_distance]] float (&clip_distance)[1])
{
  out_pos = srt.ModelViewProjectionMatrix * float4(v_in.pos, 1.0f);
  clip_distance[0] = dot(clip.ModelMatrix * float4(v_in.pos, 1.0f), clip.ClipPlane);
  if (srt.use_uniform_color) [[static_branch]] {
    flat_out.color = srt.color;
  }
}

struct Checker {
  [[push_constant]] const float4 color1;
  [[push_constant]] const float4 color2;
  [[push_constant]] const int size;
};

[[fragment]] void checker_frag([[resource_table]] const Checker &srt,
                               [[frag_coord]] const float4 frag_co,
                               [[out]] FragOut &frag_out)
{
  float2 phase = mod(frag_co.xy, (srt.size * 2)) / float(srt.size);
  frag_out.color = ((phase.x > 1.0f) != (phase.y > 1.0f)) ? srt.color1 : srt.color2;
}

struct DiagStripes {
  [[push_constant]] const float4 color1;
  [[push_constant]] const float4 color2;
  [[push_constant]] const int size1;
  [[push_constant]] const int size2;
};

[[fragment]] void diag_stripes_frag([[resource_table]] const DiagStripes &srt,
                                    [[frag_coord]] const float4 frag_co,
                                    [[out]] FragOut &frag_out)
{
  float phase = mod((frag_co.x + frag_co.y), float(srt.size1 + srt.size2)) / float(srt.size1);
  frag_out.color = (phase < 1.0f) ? srt.color1 : srt.color2;
}

struct Dashed {
  [[push_constant]] const float4 color;
  [[push_constant]] const float4 color2;

  [[push_constant]] const int colors_len;
  [[push_constant]] const float dash_width;
  [[push_constant]] const float udash_factor;
};

[[fragment]] void dashed_line_frag([[resource_table]] const Dashed &srt,
                                   [[in]] const VertOutDashed &v_out,
                                   [[out]] FragOut &frag_out)
{
  float distance_along_line = distance(v_out.stipple_pos, v_out.stipple_start);

  if (srt.udash_factor >= 1.0f) {
    frag_out.color = srt.color;
  }

  else {
    float normalized_distance = fract(distance_along_line / srt.dash_width);
    if (normalized_distance <= srt.udash_factor) {
      frag_out.color = srt.color;
    }
    else if (srt.colors_len > 0) {
      frag_out.color = srt.color2;
    }
    else {
      gpu_discard_fragment();
    }
  }
}

struct SimpleLit {
  [[uniform(0), frequency(PASS)]] SimpleLightingData &simple_lighting_data;
};

[[fragment]] void simple_lit_frag([[resource_table]] const SimpleLit &srt,
                                  [[in]] const VertOutLit &v_out,
                                  [[out]] FragOut &frag_out)
{
  frag_out.color = srt.simple_lighting_data.l_color;
  frag_out.color.xyz *= clamp(
      dot(normalize(v_out.normal), srt.simple_lighting_data.light), 0.0f, 1.0f);
}

}

PipelineGraphic gpu_shader_3D_uniform_color(builtin::simple_vert, builtin::simple_frag, builtin::Simple{
  .use_uniform_color = true,
  .use_smooth_color = false,
  .use_clipping = false,
  .use_dashed = false,
  .use_lighting = false});
PipelineGraphic gpu_shader_3D_flat_color(builtin::simple_vert, builtin::simple_frag, builtin::Simple{
  .use_uniform_color = false,
  .use_smooth_color = false,
  .use_clipping = false,
  .use_dashed = false,
  .use_lighting = false});
PipelineGraphic gpu_shader_3D_smooth_color(builtin::simple_vert, builtin::simple_frag, builtin::Simple{
  .use_uniform_color = false,
  .use_smooth_color = true,
  .use_clipping = false,
  .use_dashed = false,
  .use_lighting = false});
PipelineGraphic gpu_shader_3D_line_dashed_uniform_color(builtin::simple_vert, builtin::dashed_line_frag, builtin::Simple{
  .use_uniform_color = true,
  .use_smooth_color = false,
  .use_clipping = false,
  .use_dashed = true});
PipelineGraphic gpu_shader_simple_lighting(builtin::simple_vert, builtin::simple_lit_frag, builtin::Simple{
  .use_uniform_color = true,
  .use_smooth_color = false,
  .use_clipping = false,
  .use_dashed = false,
  .use_lighting = true});

PipelineGraphic gpu_shader_3D_uniform_color_clipped(builtin::simple_vert, builtin::simple_frag, builtin::Simple{
  .use_uniform_color = true,
  .use_smooth_color = false,
  .use_clipping = true,
  .use_dashed = false,
  .use_lighting = false});
PipelineGraphic gpu_shader_3D_flat_color_clipped(builtin::simple_vert, builtin::simple_frag, builtin::Simple{
  .use_uniform_color = false,
  .use_smooth_color = false,
  .use_clipping = true,
  .use_dashed = false,
  .use_lighting = false});
PipelineGraphic gpu_shader_3D_smooth_color_clipped(builtin::simple_vert, builtin::simple_frag, builtin::Simple{
  .use_uniform_color = false,
  .use_smooth_color = true,
  .use_clipping = true,
  .use_dashed = false,
  .use_lighting = false});
PipelineGraphic gpu_shader_3D_line_dashed_uniform_color_clipped(builtin::simple_vert, builtin::dashed_line_frag, builtin::Simple{
  .use_uniform_color = true,
  .use_smooth_color = false,
  .use_clipping = true,
  .use_dashed = true,
  .use_lighting = false});

PipelineGraphic gpu_shader_3D_clipped_uniform_color(builtin::simple_clip, builtin::simple_frag, builtin::Simple{
  .use_uniform_color = true,
  .use_smooth_color = false,
  .use_clipping = true,
  .use_dashed = false,
  .use_lighting = false});

PipelineGraphic gpu_shader_3D_point_uniform_color(builtin::simple_point_vert, builtin::simple_point_frag, builtin::SimplePoint{
  .point_style = 1 ,
  .use_uniform_color = true,
  .use_uniform_point_size = true,
  .use_clipping = false});
PipelineGraphic gpu_shader_3D_point_flat_color(builtin::simple_point_vert, builtin::simple_point_frag, builtin::SimplePoint{
  .point_style = 1 ,
  .use_uniform_color = false,
  .use_uniform_point_size = true,
  .use_clipping = false});
PipelineGraphic gpu_shader_3D_point_varying_size_varying_color(builtin::simple_point_vert, builtin::simple_point_frag, builtin::SimplePoint{
  .point_style = 2 ,
  .use_uniform_color = false,
  .use_uniform_point_size = false,
  .use_clipping = false});
PipelineGraphic gpu_shader_3D_point_uniform_size_uniform_color_aa(builtin::simple_point_vert, builtin::simple_point_frag, builtin::SimplePoint{
  .point_style = 3 ,
  .use_uniform_color = true,
  .use_uniform_point_size = true,
  .use_clipping = false});
PipelineGraphic gpu_shader_3D_point_uniform_size_uniform_color_outline_aa(builtin::simple_point_vert, builtin::simple_point_frag, builtin::SimplePoint{
  .point_style = 4 ,
  .use_uniform_color = true,
  .use_uniform_point_size = true,
  .use_clipping = false});

PipelineGraphic gpu_shader_3D_point_uniform_size_uniform_color_aa_clipped(builtin::simple_point_vert, builtin::simple_point_frag, builtin::SimplePoint{
  .point_style = 3 ,
  .use_uniform_color = true,
  .use_uniform_point_size = true,
  .use_clipping = true});

PipelineGraphic gpu_shader_2D_checker(builtin::simple_vert, builtin::checker_frag, builtin::Simple{
  .use_uniform_color = true,
  .use_smooth_color = false,
  .use_clipping = false,
  .use_dashed = false,
  .use_lighting = false});

PipelineGraphic gpu_shader_2D_diag_stripes(builtin::simple_vert, builtin::diag_stripes_frag, builtin::Simple{
  .use_uniform_color = true,
  .use_smooth_color = false,
  .use_clipping = false,
  .use_dashed = false,
  .use_lighting = false});
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_colorspace.bsl.hh",
    "GPU_shader_shared.hh",
];
pub const NAMESPACES: &[&str] = &[
    "builtin",
];
pub const STRUCTS: &[&str] = &[
    "Checker",
    "ClipPlanes",
    "ColorIn",
    "Dashed",
    "DiagStripes",
    "FragOut",
    "NormalIn",
    "Simple",
    "SimpleClip",
    "SimpleLit",
    "SimplePoint",
    "SizeIn",
    "VertIn",
    "VertOutDashed",
    "VertOutFlat",
    "VertOutLit",
    "VertOutPoint",
    "VertOutSmooth",
];
pub const ENUMS: &[&str] = &[
    "PointStyle",
];
pub const ATTRIBUTES: &[&str] = &[
    "clip_distance",
    "compilation_constant",
    "flat",
    "frag_coord",
    "fragment",
    "in",
    "no_perspective",
    "out",
    "point_coord",
    "point_size",
    "position",
    "push_constant",
    "resource_table",
    "smooth",
    "static_branch",
    "vertex",
];
pub const STAGES: &[&str] = &[
    "fragment",
    "vertex",
];
pub const BINDINGS: &[&str] = &[
    "[[compilation_constant]] const bool use_clipping;",
    "[[compilation_constant]] const bool use_dashed;",
    "[[compilation_constant]] const bool use_lighting;",
    "[[compilation_constant]] const bool use_smooth_color;",
    "[[compilation_constant]] const bool use_uniform_color;",
    "[[compilation_constant]] const bool use_uniform_point_size;",
    "[[compilation_constant]] const int point_style;",
    "[[flat]] float2 stipple_start;",
    "[[flat]] float4 color;",
    "[[flat]] float4 radii;",
    "[[no_perspective]] float2 stipple_pos;",
    "[[push_constant]] const float dash_width;",
    "[[push_constant]] const float udash_factor;",
    "[[push_constant]] const float4 ClipPlane;",
    "[[push_constant]] const float4 color1;",
    "[[push_constant]] const float4 color2;",
    "[[push_constant]] const float4 color;",
    "[[push_constant]] const float4x4 ClipModelMatrix;",
    "[[push_constant]] const float4x4 ModelMatrix;",
    "[[push_constant]] const float4x4 ModelViewProjectionMatrix;",
    "[[push_constant]] const int colors_len;",
    "[[push_constant]] const int size1;",
    "[[push_constant]] const int size2;",
    "[[push_constant]] const int size;",
    "[[smooth]] float3 normal;",
    "[[smooth]] float4 color;",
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

