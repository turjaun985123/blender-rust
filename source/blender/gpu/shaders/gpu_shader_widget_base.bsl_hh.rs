//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_widget_base.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_widget_base.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 396;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU rasterization/execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

#include "gpu_shader_colorspace.bsl.hh"

static constexpr int MAX_PARAM = 12;
static constexpr int MAX_INSTANCE = 6;

namespace builtin::widget {

struct VertOut {
  [[flat]] float discard_fac;
  [[flat]] float line_width;
  [[flat]] float2 out_rect_size;
  [[flat]] float4 border_color;
  [[flat]] float4 emboss_color;
  [[flat]] float4 out_round_corners;
  [[no_perspective]] float but_co;
  [[no_perspective]] float2 uv_interp;
  [[no_perspective]] float4 inner_color;
};

struct [[host_shared]] WidgetRaw {
  float4 data[12];
};

struct [[host_shared]] Widget {
  float4 recti;
  float4 rect;

  float radsi;
  float rads;
  float2 faci;

  float4 round_corners;
  float4 color_inner1;
  float4 color_inner2;
  float4 color_edge;
  float4 color_emboss;
  float4 color_tria;

  float2 tria1_center;
  float2 tria2_center;

  float tria1_size;
  float tria2_size;
  float shade_dir;
  float alpha_discard;

  float tria_type;
  float _pad0;
  float _pad1;
  float _pad2;

  bool do_alpha_check() const
  {
    return alpha_discard < 0.0f;
  }
  float discard_factor() const
  {
    return abs(alpha_discard);
  }

  void do_widget(int vert_id, float2 &pos, VertOut &v_out)
  {

    const float2 ofs = float2(0.5f, -0.5f);
    v_out.line_width = abs(rect.x - recti.x);
    float2 emboss_ofs = float2(0.0f, -v_out.line_width);

    switch (vert_id) {
      default:
      case 0: {
        pos = rect.xz + emboss_ofs + ofs.yy;
        break;
      }
      case 1: {
        pos = rect.xw + ofs.yx;
        break;
      }
      case 2: {
        pos = rect.yz + emboss_ofs + ofs.xy;
        break;
      }
      case 3: {
        pos = rect.yw + ofs.xx;
        break;
      }
    }

    v_out.uv_interp = pos - rect.xz;
    v_out.out_rect_size = rect.yw - rect.xz;
    v_out.out_round_corners = rads * round_corners;

    float2 uv = v_out.uv_interp / v_out.out_rect_size;
    float fac = clamp((shade_dir > 0.0f) ? uv.y : uv.x, 0.0f, 1.0f);

    if (do_alpha_check()) {
      v_out.inner_color = color_inner1;
      v_out.but_co = uv.x;
    }
    else {
      v_out.inner_color = mix(color_inner2, color_inner1, fac);
      v_out.but_co = -abs(uv.x);
    }

    v_out.border_color = color_edge * float4(color_edge.aaa, 1.0f);
    v_out.emboss_color = color_emboss * float4(color_emboss.aaa, 1.0f);
  }

  void do_tria(int vert_id, float2 &pos, VertOut &v_out)
  {
    int vidx = vert_id % 4;
    bool tria2 = vert_id > 7;

    pos = float2(0.0f);
    float size = (tria2) ? -tria2_size : tria1_size;
    float2 center = (tria2) ? tria2_center : tria1_center;

    float2 arrow_pos[] = {
        float2(0.0f, 0.6f), float2(0.6f, 0.0f), float2(-0.6f, 0.0f), float2(0.0f, -0.6f)};

    float2 arrow_uvs[] = {
        float2(0.0f, 0.85f), float2(0.85f, 0.85f), float2(0.0f, 0.0f), float2(0.0f, 0.85f)};

    float2 point_pos[] = {
        float2(-1.0f, -1.0f), float2(-1.0f, 1.0f), float2(1.0f, -1.0f), float2(1.0f, 1.0f)};
    float2 point_uvs[] = {
        float2(0.0f, 0.0f), float2(0.0f, 1.0f), float2(1.0f, 0.0f), float2(1.0f, 1.0f)};

    if (tria_type == 0.0f) {

      v_out.out_rect_size = v_out.uv_interp = pos = float2(0);
      v_out.out_round_corners = float4(0.01f);
    }
    else if (tria_type == 1.0f) {

      pos = arrow_pos[vidx];
      v_out.uv_interp = arrow_uvs[vidx];
      v_out.uv_interp -= float2(0.05f, 0.63f);
      v_out.out_rect_size = float2(0.74f, 0.17f);
      v_out.out_round_corners = float4(0.08f);
    }
    else if (tria_type == 2.0f) {

      pos = point_pos[vidx];
      v_out.uv_interp = point_uvs[vidx];
      v_out.out_rect_size = float2(1.0f);
      v_out.out_round_corners = float4(0.5f);
    }
    else if (tria_type == 3.0f) {

      pos = tria2 ? float2(0.0f) : arrow_pos[vidx];
      pos = float2(pos.y, -pos.x);
      pos += float2(-0.05f, 0.0f);
      size *= 0.8f;
      v_out.uv_interp = arrow_uvs[vidx];
      v_out.uv_interp -= float2(0.05f, 0.63f);
      v_out.out_rect_size = float2(0.74f, 0.17f);
      v_out.out_round_corners = float4(0.01f);
    }
    else if (tria_type == 4.0f) {

      pos = arrow_pos[min(vidx, 2)];
      pos.y = tria2 ? -pos.y : pos.y;
      pos = pos.x * float2(0.0872f, -0.996f) +
            pos.y * float2(0.996f, 0.0872f);
      pos += float2(-0.1f, 0.2f);
      center = tria1_center;
      size = tria1_size * 1.7f;
      v_out.uv_interp = arrow_uvs[vidx];
      v_out.uv_interp -= tria2 ? float2(0.4f, 0.65f) : float2(0.08f, 0.65f);
      v_out.out_rect_size = float2(0.74f, 0.14f);
      v_out.out_round_corners = float4(0.01f);
    }
    else if (tria_type == 5.0f) {

      pos = tria2 ? float2(0.0f) : arrow_pos[min(vidx, 2)];
      pos = pos.x * float2(0.707f, 0.707f) + pos.y * float2(-0.707f, 0.707f);
      pos += float2(-1.7f, 2.4f);
      size *= 0.4f;
      v_out.uv_interp = arrow_uvs[vidx];
      v_out.uv_interp -= float2(0.05f, 0.05f);
      v_out.out_rect_size = float2(0.75f);
      v_out.out_round_corners = float4(0.01f);
    }
    else if (tria_type == 6.0f) {

      pos = point_pos[vidx];
      v_out.uv_interp = point_uvs[vidx];
      v_out.uv_interp -= float2(0.2f, 0.45f);
      v_out.out_rect_size = float2(0.6f, 0.1f);
      v_out.out_round_corners = float4(0.01f);
    }

    v_out.uv_interp *= abs(size);
    v_out.out_rect_size *= abs(size);
    v_out.out_round_corners *= abs(size);

    pos = pos * size + center;

    v_out.inner_color = color_tria * float4(color_tria.aaa, 1.0f);

    v_out.line_width = 0.0f;
    v_out.border_color = float4(0.0f);
    v_out.emboss_color = float4(0.0f);

    v_out.but_co = -2.0f;
  }
};

union WidgetUnion {
  WidgetRaw raw;
  Widget data;
};

struct Resources {
  [[legacy_info]] ShaderCreateInfo gpu_srgb_to_framebuffer_space;

  [[push_constant]] const float4x4 ModelViewProjectionMatrix;
  [[push_constant]] const float3 checkerColorAndSize;

  [[compilation_constant]] const bool instanced;

  [[push_constant, condition(instanced)]] const float4 parameters_inst[MAX_PARAM * MAX_INSTANCE];
  [[push_constant, condition(!instanced)]] const float4 parameters[MAX_PARAM];

  Widget get_widget(int index)
  {

    WidgetRaw raw;
    if (instanced) [[static_branch]] {
      for (int i = 0; i < 12; i++) [[unroll]] {
        raw.data[i] = parameters_inst[index * MAX_PARAM + i];
      }
    }
    else {
      for (int i = 0; i < 12; i++) [[unroll]] {
        raw.data[i] = parameters[i];
      }
    }

    WidgetUnion widget;
    widget.raw = raw;
    return widget.data;
  }

  float4 do_checkerboard(float2 frag_co)
  {
    float size = checkerColorAndSize.z;
    float2 phase = mod(frag_co.xy, size * 2.0f);

    if ((phase.x > size && phase.y < size) || (phase.x < size && phase.y > size)) {
      return float4(checkerColorAndSize.xxx, 1.0f);
    }
    return float4(checkerColorAndSize.yyy, 1.0f);
  }
};

[[vertex]] void vert([[vertex_id]] const int vert_id,
                     [[instance_index]] const int inst_id,
                     [[resource_table]] Resources &srt,
                     [[out]] VertOut &v_out,
                     [[position]] float4 &position)
{
  Widget widget = srt.get_widget(inst_id);

  bool is_tria = (vert_id > 3);
  float2 pos;
  if (is_tria) {
    widget.do_tria(vert_id, pos, v_out);
  }
  else {
    widget.do_widget(vert_id, pos, v_out);
  }

  v_out.discard_fac = widget.discard_factor();

  position = srt.ModelViewProjectionMatrix * float4(pos, 0.0f, 1.0f);
}

struct FragOut {
  [[frag_color(0)]] float4 color;
};

[[fragment]] void frag([[resource_table]] const ColorSpace &colorspace,
                       [[in]] const VertOut &v_out,
                       [[out]] FragOut &frag_out,
                       [[frag_coord]] const float4 frag_co,
                       [[resource_table]] Resources &srt)
{
  if (min(1.0f, -v_out.but_co) > v_out.discard_fac) {
    gpu_discard_fragment();
  }

  float2 uv = v_out.uv_interp;

  bool upper_half = uv.y > v_out.out_rect_size.y * 0.5f;
  bool right_half = uv.x > v_out.out_rect_size.x * 0.5f;
  float corner_rad;

  float ratio = (v_out.but_co != -2.0f) ? abs(gpu_dfdy(uv.y) / gpu_dfdx(uv.x)) : 1.0f;
  float2 uv_sdf = uv;
  uv_sdf.x *= ratio;

  if (right_half) {
    uv_sdf.x = v_out.out_rect_size.x * ratio - uv_sdf.x;
  }
  if (upper_half) {
    uv_sdf.y = v_out.out_rect_size.y - uv_sdf.y;
    corner_rad = right_half ? v_out.out_round_corners.z : v_out.out_round_corners.w;
  }
  else {
    corner_rad = right_half ? v_out.out_round_corners.y : v_out.out_round_corners.x;
  }

  float emboss_size = upper_half ? 0.0f : min(1.0f, uv_sdf.x / (corner_rad * ratio));

  uv_sdf -= corner_rad;
  float inner_sdf = max(0.0f, min(uv_sdf.x, uv_sdf.y));
  float outer_sdf = -length(min(uv_sdf, 0.0f));
  float sdf = inner_sdf + outer_sdf + corner_rad;

  float line_width = (v_out.line_width > 0.0f) ? max(gpu_fwidth(uv.y), v_out.line_width) : 0.0f;

  constexpr float aa_radius = 0.5f;
  float3 masks;
  masks.x = smoothstep(-aa_radius, aa_radius, sdf);
  masks.y = smoothstep(-aa_radius, aa_radius, sdf - line_width);
  masks.z = smoothstep(-aa_radius, aa_radius, sdf + line_width * emboss_size);

  masks.zx = max(float2(0.0f), masks.zx - masks.xy);

  if (v_out.but_co > 0.0f) {

    if (v_out.but_co > 0.5f) {
      float4 checker = srt.do_checkerboard(frag_co.xy);
      frag_out.color = mix(checker, v_out.inner_color, v_out.inner_color.a);
    }
    else {

      frag_out.color = v_out.inner_color;
    }
    frag_out.color.a = 1.0f;
  }
  else {

    frag_out.color = v_out.inner_color * float4(v_out.inner_color.aaa, 1.0f);
  }
  frag_out.color *= masks.y;
  frag_out.color += masks.x * v_out.border_color;
  frag_out.color += masks.z * v_out.emboss_color;

  if (frag_out.color.a > 0.0f) {
    frag_out.color.rgb /= frag_out.color.a;
  }

  frag_out.color = colorspace.rec709_srgb_to_output_space(frag_out.color);
}

}

PipelineGraphic gpu_shader_2D_widget_base(builtin::widget::vert,
                                          builtin::widget::frag,
                                          builtin::widget::Resources{.instanced = false});
PipelineGraphic gpu_shader_2D_widget_base_inst(builtin::widget::vert,
                                               builtin::widget::frag,
                                               builtin::widget::Resources{.instanced = true});
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
    "gpu_shader_colorspace.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[
    "builtin",
];
pub const STRUCTS: &[&str] = &[
    "FragOut",
    "Resources",
    "VertOut",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "compilation_constant",
    "flat",
    "frag_coord",
    "fragment",
    "host_shared",
    "in",
    "instance_index",
    "legacy_info",
    "no_perspective",
    "out",
    "position",
    "push_constant",
    "resource_table",
    "static_branch",
    "unroll",
    "vertex",
    "vertex_id",
];
pub const STAGES: &[&str] = &[
    "fragment",
    "vertex",
];
pub const BINDINGS: &[&str] = &[
    "[[compilation_constant]] const bool instanced;",
    "[[flat]] float discard_fac;",
    "[[flat]] float line_width;",
    "[[flat]] float2 out_rect_size;",
    "[[flat]] float4 border_color;",
    "[[flat]] float4 emboss_color;",
    "[[flat]] float4 out_round_corners;",
    "[[no_perspective]] float but_co;",
    "[[no_perspective]] float2 uv_interp;",
    "[[no_perspective]] float4 inner_color;",
    "[[push_constant]] const float3 checkerColorAndSize;",
    "[[push_constant]] const float4x4 ModelViewProjectionMatrix;",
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
    FunctionDesc { name: "do_alpha_check", return_type: "bool", params: "", attributes: "" },
    FunctionDesc { name: "discard_factor", return_type: "float", params: "", attributes: "" },
    FunctionDesc { name: "do_widget", return_type: "void", params: "int vert_id, float2 &pos, VertOut &v_out", attributes: "" },
    FunctionDesc { name: "do_tria", return_type: "void", params: "int vert_id, float2 &pos, VertOut &v_out", attributes: "" },
    FunctionDesc { name: "get_widget", return_type: "Widget", params: "int index", attributes: "" },
    FunctionDesc { name: "do_checkerboard", return_type: "float4", params: "float2 frag_co", attributes: "" },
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

