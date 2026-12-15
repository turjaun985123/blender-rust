//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_nodelink.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_nodelink.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 229;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU rasterization/execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

#include "GPU_shader_shared.hh"

#include "gpu_shader_attribute_load_lib.glsl"
#include "gpu_shader_math_vector_compare.bsl.hh"

namespace builtin::nodelink {

struct NodeLinkVertIn {
  [[attribute(0)]] float2 uv;
  [[attribute(1)]] float2 pos;
  [[attribute(2)]] float2 expand;
};

struct NodeLinkVertOut {
  [[smooth]] float4 final_color;
  [[smooth]] float2 line_uv;
  [[flat]] float line_length;
  [[flat]] float line_thickness;
  [[flat]] float dash_length;
  [[flat]] float dash_factor;
  [[flat]] float dash_alpha;
  [[flat]] float aspect;
  [[flat]] int has_back_link;
  [[flat]] int is_main_line;
};

struct NodeLinkFragOut {
  [[frag_color(0)]] float4 color;
};

struct NodeLinkSRT {
  [[push_constant]] float4x4 ModelViewProjectionMatrix;
  [[storage(0, read)]] NodeLinkData (&link_data_buf)[];
  [[uniform(0)]] NodeLinkUniformData &link_uniforms;
};

[[vertex]] void vert([[vertex_id]] const int gl_VertexID,
                     [[instance_index]] const int gpu_InstanceIndex,
                     [[resource_table]] const NodeLinkSRT &srt,
                     [[in]] const NodeLinkVertIn &v_in,
                     [[position]] float4 &gl_Position,
                     [[out]] NodeLinkVertOut &interp)
{
  constexpr float start_gradient_threshold = 0.35f;
  constexpr float end_gradient_threshold = 0.65f;

  const NodeLinkData link = srt.link_data_buf[gpu_InstanceIndex];

  const float2 P0 = link.bezier_P0;
  const float2 P1 = link.bezier_P1;
  const float2 P2 = link.bezier_P2;
  const float2 P3 = link.bezier_P3;

  const uint3 color_ids = gpu_attr_decode_uchar4_to_uint4(link.color_ids).xyz;

  const float4 color_start = (color_ids[0] < 3u) ? link.start_color :
                                                   srt.link_uniforms.colors[color_ids[0]];
  const float4 color_end = (color_ids[1] < 3u) ? link.end_color :
                                                 srt.link_uniforms.colors[color_ids[1]];
  const float4 color_shadow = srt.link_uniforms.colors[color_ids[2]];
  float line_thickness = link.thickness;

  constexpr int mid_vertex = 65;
  bool is_outline_pass = gl_VertexID < mid_vertex;

  interp.line_thickness = line_thickness;
  interp.is_main_line = (v_in.expand.y == 1.0f && !is_outline_pass) ? 1 : 0;
  interp.has_back_link = int(link.has_back_link);
  interp.aspect = srt.link_uniforms.aspect;

  interp.dash_length = link.dash_length;
  interp.dash_factor = link.dash_factor;
  interp.dash_alpha = link.dash_alpha;

  interp.line_length = distance(P0, P3);

  interp.line_uv = v_in.uv;

  if ((v_in.expand.y == 1.0f) && link.has_back_link) {

    line_thickness *= 1.7f;
  }

  if (is_outline_pass) {

    interp.final_color = color_shadow;
  }
  else {

    if (v_in.uv.x < start_gradient_threshold) {
      interp.final_color = color_start;
    }
    else if (v_in.uv.x > end_gradient_threshold) {
      interp.final_color = color_end;
    }
    else {
      float mixFactor = (v_in.uv.x - start_gradient_threshold) /
                        (end_gradient_threshold - start_gradient_threshold);
      interp.final_color = mix(color_start, color_end, mixFactor);
    }
    line_thickness *= 0.65f;
    if (link.do_muted) {
      interp.final_color[3] = 0.65f;
    }
  }
  interp.final_color.a *= link.dim_factor;

  float t = v_in.uv.x;
  float t2 = t * t;
  float t2_3 = 3.0f * t2;
  float one_minus_t = 1.0f - t;
  float one_minus_t2 = one_minus_t * one_minus_t;
  float one_minus_t2_3 = 3.0f * one_minus_t2;

  float2 point = (P0 * one_minus_t2 * one_minus_t + P1 * one_minus_t2_3 * t +
                  P2 * t2_3 * one_minus_t + P3 * t2 * t);

  float2 tangent = ((P1 - P0) * one_minus_t2_3 + (P2 - P1) * 6.0f * (t - t2) + (P3 - P2) * t2_3);

  tangent = is_zero(tangent) ? normalize(P3 - P0) : normalize(tangent);
  float2 normal = tangent.yx * float2(-1.0f, 1.0f);

  point += (v_in.pos.x * tangent + v_in.pos.y * normal) * srt.link_uniforms.arrow_size;

  gl_Position = srt.ModelViewProjectionMatrix * float4(point, 0.0f, 1.0f);

  float2 exp_axis = v_in.expand.x * tangent + v_in.expand.y * normal;

  exp_axis = srt.ModelViewProjectionMatrix[0].xy * exp_axis.xx +
             srt.ModelViewProjectionMatrix[1].xy * exp_axis.yy;

  float expand_dist = line_thickness * (v_in.uv.y * 2.0f - 1.0f);

  gl_Position.xy += exp_axis * srt.link_uniforms.aspect * expand_dist;

  if ((v_in.expand.x == 1.0f && !link.do_muted) ||
      (v_in.expand.y != 1.0f && (v_in.pos.x < 0.70f || v_in.pos.x > 0.71f) && !link.do_arrow))
  {
    gl_Position.xy *= 0.0f;
  }
}

#define ANTIALIAS 0.75f

float get_line_alpha(float2 line_uv, float line_thickness, float center, float relative_radius)
{
  float radius = relative_radius * line_thickness;
  float sdf = abs(line_thickness * (line_uv.y - center));
  return smoothstep(radius, radius - ANTIALIAS, sdf);
}

[[fragment]] void frag([[in]] const NodeLinkVertOut &interp, [[out]] NodeLinkFragOut &frag_out)
{
  float dash_frag_alpha = 1.0f;
  if (interp.dash_factor < 1.0f) {
    float distance_along_line = interp.line_length * interp.line_uv.x;

    float dash_center = interp.dash_length * interp.dash_factor * 0.5f;
    float normalized_distance_triangle =
        1.0f -
        abs((fract((distance_along_line - dash_center) / interp.dash_length)) * 2.0f - 1.0f);
    float t = interp.aspect * ANTIALIAS / interp.dash_length;
    float slope = 1.0f / (2.0f * t);

    float unclamped_alpha = 1.0f - slope * (normalized_distance_triangle - interp.dash_factor + t);
    float alpha = max(interp.dash_alpha, min(unclamped_alpha, 1.0f));

    dash_frag_alpha = alpha;
  }

  if (interp.is_main_line == 0) {
    frag_out.color = interp.final_color;
    frag_out.color.a *= get_line_alpha(interp.line_uv, interp.line_thickness, 0.5f, 0.5f) *
                        dash_frag_alpha;
    return;
  }

  if (interp.has_back_link == 0) {
    frag_out.color = interp.final_color;
    frag_out.color.a *= get_line_alpha(interp.line_uv, interp.line_thickness, 0.5f, 0.5f) *
                        dash_frag_alpha;
  }
  else {

    float4 main_link_color = interp.final_color;
    main_link_color.a *= get_line_alpha(interp.line_uv, interp.line_thickness, 0.75f, 0.3f);

    float4 back_link_color = float4(float3(0.8f), 1.0f);
    back_link_color.a *= get_line_alpha(interp.line_uv, interp.line_thickness, 0.2f, 0.25f);

    frag_out.color.rgb = main_link_color.rgb * main_link_color.a +
                         back_link_color.rgb * back_link_color.a;
    frag_out.color.a = main_link_color.a * dash_frag_alpha + back_link_color.a;
  }
}

}

PipelineGraphic gpu_shader_2D_nodelink(builtin::nodelink::vert, builtin::nodelink::frag);
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
    "GPU_shader_shared.hh",
    "gpu_shader_attribute_load_lib.glsl",
    "gpu_shader_math_vector_compare.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[
    "builtin",
];
pub const STRUCTS: &[&str] = &[
    "NodeLinkFragOut",
    "NodeLinkSRT",
    "NodeLinkVertIn",
    "NodeLinkVertOut",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "flat",
    "fragment",
    "in",
    "instance_index",
    "out",
    "position",
    "push_constant",
    "resource_table",
    "smooth",
    "vertex",
    "vertex_id",
];
pub const STAGES: &[&str] = &[
    "fragment",
    "vertex",
];
pub const BINDINGS: &[&str] = &[
    "[[flat]] float aspect;",
    "[[flat]] float dash_alpha;",
    "[[flat]] float dash_factor;",
    "[[flat]] float dash_length;",
    "[[flat]] float line_length;",
    "[[flat]] float line_thickness;",
    "[[flat]] int has_back_link;",
    "[[flat]] int is_main_line;",
    "[[push_constant]] float4x4 ModelViewProjectionMatrix;",
    "[[smooth]] float2 line_uv;",
    "[[smooth]] float4 final_color;",
];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[
    "#define ANTIALIAS 0.75f",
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
    FunctionDesc { name: "get_line_alpha", return_type: "float", params: "float2 line_uv, float line_thickness, float center, float relative_radius", attributes: "" },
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

