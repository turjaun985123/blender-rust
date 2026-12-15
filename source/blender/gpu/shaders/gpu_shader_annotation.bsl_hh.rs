//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_annotation.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_annotation.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 378;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: vertex/geometry/fragment stage execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "GPU_shader_shared.hh"

#define GPENCIL_FLATCAP 1

namespace builtin::annotation {

float get_Z_depth(float4 point)
{
  return (point.z / point.w);
}

bool is_equal(float4 p1, float4 p2)
{
  float limit = 0.0001f;
  float x = abs(p1.x - p2.x);
  float y = abs(p1.y - p2.y);
  float z = abs(p1.z - p2.z);

  if ((x < limit) && (y < limit) && (z < limit)) {
    return true;
  }

  return false;
}

struct VertOut {
  float4 gpu_position;
  float4 final_color;
  float final_thickness;
};

struct GeomOut {
  float4 gpu_position;
  float2 tex_coord;
  float4 final_color;
};

struct Resources {
  [[storage(0, read), frequency(GEOMETRY)]] const GreasePencilStrokeData (&gp_vert_data)[];
  [[uniform(0)]] const GPencilStrokeData gpencil_stroke_data;

  [[push_constant]] float4x4 ModelViewProjectionMatrix;
  [[push_constant]] float4x4 ProjectionMatrix;

  float2 to_screen_space(float4 vert) const
  {
    return float2(vert.xy / vert.w) * gpencil_stroke_data.viewport;
  }

  GreasePencilStrokeData input_assembly(uint in_vertex_id) const
  {

    return gp_vert_data[in_vertex_id];
  }

  VertOut vertex_main(GreasePencilStrokeData vert_in) const
  {
    float thickness_scale = 1 / gpencil_stroke_data.pixsize;

    VertOut vert_out;
    vert_out.gpu_position = ModelViewProjectionMatrix * float4(vert_in.position, 1.0f);
    vert_out.final_color = vert_in.stroke_color;

    float size = (ProjectionMatrix[3][3] == 0.0f) ?
                     (vert_in.stroke_thickness * thickness_scale / vert_out.gpu_position.z) :
                     (vert_in.stroke_thickness * thickness_scale);
    vert_out.final_thickness = max(size * gpencil_stroke_data.objscale, 1.0f);
    return vert_out;
  }

  void strip_emit_vertex(GeomOut &selected_vert,
                         const uint strip_index,
                         uint out_vertex_id,
                         uint out_primitive_id,
                         GeomOut geom_out) const
  {
    bool is_odd_primitive = (out_primitive_id & 1u) != 0u;

    uint out_strip_index = (is_odd_primitive ? (2u - out_vertex_id) : out_vertex_id) +
                           out_primitive_id;

    if (out_strip_index == strip_index) {
      selected_vert = geom_out;
    }
  }

  void geometry_main(GeomOut &selected_vert,
                     VertOut geom_in[4],
                     uint out_vertex_id,
                     uint out_primitive_id) const
  {
    constexpr float MiterLimit = 0.75f;

    float4 P0 = geom_in[0].gpu_position;
    float4 P1 = geom_in[1].gpu_position;
    float4 P2 = geom_in[2].gpu_position;
    float4 P3 = geom_in[3].gpu_position;

    float2 sp0 = to_screen_space(P0);
    float2 sp1 = to_screen_space(P1);
    float2 sp2 = to_screen_space(P2);
    float2 sp3 = to_screen_space(P3);

    float2 area = gpencil_stroke_data.viewport * 4.0f;
    if (sp1.x < -area.x || sp1.x > area.x) {
      return;
    }
    if (sp1.y < -area.y || sp1.y > area.y) {
      return;
    }
    if (sp2.x < -area.x || sp2.x > area.x) {
      return;
    }
    if (sp2.y < -area.y || sp2.y > area.y) {
      return;
    }

    float2 v0 = normalize(sp1 - sp0);
    float2 v1 = normalize(sp2 - sp1);
    float2 v2 = normalize(sp3 - sp2);

    float2 n0 = float2(-v0.y, v0.x);
    float2 n1 = float2(-v1.y, v1.x);
    float2 n2 = float2(-v2.y, v2.x);

    float2 miter_a = normalize(n0 + n1);
    float2 miter_b = normalize(n1 + n2);

    float an1 = dot(miter_a, n1);
    float bn1 = dot(miter_b, n2);
    if (an1 == 0.0f) {
      an1 = 1.0f;
    }
    if (bn1 == 0.0f) {
      bn1 = 1.0f;
    }

    float length_a = geom_in[1].final_thickness / an1;
    float length_b = geom_in[2].final_thickness / bn1;
    if (length_a <= 0.0f) {
      length_a = 0.01f;
    }
    if (length_b <= 0.0f) {
      length_b = 0.01f;
    }

    GeomOut geom_out;

    if (dot(v0, v1) < -MiterLimit) {
      miter_a = n1;
      length_a = geom_in[1].final_thickness;

      if (dot(v0, n1) > 0.0f) {
        geom_out.tex_coord = float2(0.0f, 0.0f);
        geom_out.final_color = geom_in[1].final_color;
        geom_out.gpu_position = float4((sp1 + geom_in[1].final_thickness * n0) /
                                           gpencil_stroke_data.viewport,
                                       get_Z_depth(P1),
                                       1.0f);
        strip_emit_vertex(selected_vert, 0, out_vertex_id, out_primitive_id, geom_out);

        geom_out.tex_coord = float2(0.0f, 0.0f);
        geom_out.final_color = geom_in[1].final_color;
        geom_out.gpu_position = float4((sp1 + geom_in[1].final_thickness * n1) /
                                           gpencil_stroke_data.viewport,
                                       get_Z_depth(P1),
                                       1.0f);
        strip_emit_vertex(selected_vert, 1, out_vertex_id, out_primitive_id, geom_out);

        geom_out.tex_coord = float2(0.0f, 0.5f);
        geom_out.final_color = geom_in[1].final_color;
        geom_out.gpu_position = float4(sp1 / gpencil_stroke_data.viewport, get_Z_depth(P1), 1.0f);
        strip_emit_vertex(selected_vert, 2, out_vertex_id, out_primitive_id, geom_out);
      }
      else {
        geom_out.tex_coord = float2(0.0f, 1.0f);
        geom_out.final_color = geom_in[1].final_color;
        geom_out.gpu_position = float4((sp1 - geom_in[1].final_thickness * n1) /
                                           gpencil_stroke_data.viewport,
                                       get_Z_depth(P1),
                                       1.0f);
        strip_emit_vertex(selected_vert, 0, out_vertex_id, out_primitive_id, geom_out);

        geom_out.tex_coord = float2(0.0f, 1.0f);
        geom_out.final_color = geom_in[1].final_color;
        geom_out.gpu_position = float4((sp1 - geom_in[1].final_thickness * n0) /
                                           gpencil_stroke_data.viewport,
                                       get_Z_depth(P1),
                                       1.0f);
        strip_emit_vertex(selected_vert, 1, out_vertex_id, out_primitive_id, geom_out);

        geom_out.tex_coord = float2(0.0f, 0.5f);
        geom_out.final_color = geom_in[1].final_color;
        geom_out.gpu_position = float4(sp1 / gpencil_stroke_data.viewport, get_Z_depth(P1), 1.0f);
        strip_emit_vertex(selected_vert, 2, out_vertex_id, out_primitive_id, geom_out);
      }

      geom_out.gpu_position = float4(NAN_FLT);
      strip_emit_vertex(selected_vert, 3, out_vertex_id, out_primitive_id, geom_out);
    }

    if (dot(v1, v2) < -MiterLimit) {
      miter_b = n1;
      length_b = geom_in[2].final_thickness;
    }

    float extend = gpencil_stroke_data.fill_stroke ? 2.0f : 1.0f;
    if ((gpencil_stroke_data.caps_start != GPENCIL_FLATCAP) && is_equal(P0, P2)) {
      geom_out.tex_coord = float2(1.0f, 0.5f);
      geom_out.final_color = float4(geom_in[1].final_color.rgb, geom_in[1].final_color.a * -1.0f);
      float2 svn1 = normalize(sp1 - sp2) * length_a * 4.0f * extend;
      geom_out.gpu_position = float4(
          (sp1 + svn1) / gpencil_stroke_data.viewport, get_Z_depth(P1), 1.0f);
      strip_emit_vertex(selected_vert, 4, out_vertex_id, out_primitive_id, geom_out);

      geom_out.tex_coord = float2(0.0f, 0.0f);
      geom_out.final_color = float4(geom_in[1].final_color.rgb, geom_in[1].final_color.a * -1.0f);
      geom_out.gpu_position = float4((sp1 - (length_a * 2.0f) * miter_a) /
                                         gpencil_stroke_data.viewport,
                                     get_Z_depth(P1),
                                     1.0f);
      strip_emit_vertex(selected_vert, 5, out_vertex_id, out_primitive_id, geom_out);

      geom_out.tex_coord = float2(0.0f, 1.0f);
      geom_out.final_color = float4(geom_in[1].final_color.rgb, geom_in[1].final_color.a * -1.0f);
      geom_out.gpu_position = float4((sp1 + (length_a * 2.0f) * miter_a) /
                                         gpencil_stroke_data.viewport,
                                     get_Z_depth(P1),
                                     1.0f);
      strip_emit_vertex(selected_vert, 6, out_vertex_id, out_primitive_id, geom_out);
    }

    geom_out.tex_coord = float2(0.0f, 0.0f);
    geom_out.final_color = geom_in[1].final_color;
    geom_out.gpu_position = float4(
        (sp1 + length_a * miter_a) / gpencil_stroke_data.viewport, get_Z_depth(P1), 1.0f);
    strip_emit_vertex(selected_vert, 7, out_vertex_id, out_primitive_id, geom_out);

    geom_out.tex_coord = float2(0.0f, 1.0f);
    geom_out.final_color = geom_in[1].final_color;
    geom_out.gpu_position = float4(
        (sp1 - length_a * miter_a) / gpencil_stroke_data.viewport, get_Z_depth(P1), 1.0f);
    strip_emit_vertex(selected_vert, 8, out_vertex_id, out_primitive_id, geom_out);

    geom_out.tex_coord = float2(0.0f, 0.0f);
    geom_out.final_color = geom_in[2].final_color;
    geom_out.gpu_position = float4(
        (sp2 + length_b * miter_b) / gpencil_stroke_data.viewport, get_Z_depth(P2), 1.0f);
    strip_emit_vertex(selected_vert, 9, out_vertex_id, out_primitive_id, geom_out);

    geom_out.tex_coord = float2(0.0f, 1.0f);
    geom_out.final_color = geom_in[2].final_color;
    geom_out.gpu_position = float4(
        (sp2 - length_b * miter_b) / gpencil_stroke_data.viewport, get_Z_depth(P2), 1.0f);
    strip_emit_vertex(selected_vert, 10, out_vertex_id, out_primitive_id, geom_out);

    if ((gpencil_stroke_data.caps_end != GPENCIL_FLATCAP) && is_equal(P1, P3)) {
      geom_out.tex_coord = float2(0.0f, 1.0f);
      geom_out.final_color = float4(geom_in[2].final_color.rgb, geom_in[2].final_color.a * -1.0f);
      geom_out.gpu_position = float4((sp2 + (length_b * 2.0f) * miter_b) /
                                         gpencil_stroke_data.viewport,
                                     get_Z_depth(P2),
                                     1.0f);
      strip_emit_vertex(selected_vert, 11, out_vertex_id, out_primitive_id, geom_out);

      geom_out.tex_coord = float2(0.0f, 0.0f);
      geom_out.final_color = float4(geom_in[2].final_color.rgb, geom_in[2].final_color.a * -1.0f);
      geom_out.gpu_position = float4((sp2 - (length_b * 2.0f) * miter_b) /
                                         gpencil_stroke_data.viewport,
                                     get_Z_depth(P2),
                                     1.0f);
      strip_emit_vertex(selected_vert, 12, out_vertex_id, out_primitive_id, geom_out);

      geom_out.tex_coord = float2(1.0f, 0.5f);
      geom_out.final_color = float4(geom_in[2].final_color.rgb, geom_in[2].final_color.a * -1.0f);
      float2 svn2 = normalize(sp2 - sp1) * length_b * 4.0f * extend;
      geom_out.gpu_position = float4(
          (sp2 + svn2) / gpencil_stroke_data.viewport, get_Z_depth(P2), 1.0f);
      strip_emit_vertex(selected_vert, 13, out_vertex_id, out_primitive_id, geom_out);
    }
  }
};

struct VertInterp {
  [[smooth]] float4 mColor;
  [[smooth]] float2 mTexCoord;
};

[[vertex]] void vert_main([[resource_table]] const Resources &srt,
                          [[vertex_id]] const int vert_id,
                          [[position]] float4 &out_pos,
                          [[out]] VertInterp &v_out)
{

  constexpr uint input_primitive_vertex_count =
      1u;

  constexpr uint output_primitive_vertex_count = 3u;
  constexpr uint output_primitive_count = 12u;
  constexpr uint output_invocation_count = 1u;
  constexpr uint output_vertex_count_per_invocation = output_primitive_count *
                                                      output_primitive_vertex_count;
  constexpr uint output_vertex_count_per_input_primitive = output_vertex_count_per_invocation *
                                                           output_invocation_count;

  uint in_primitive_id = uint(vert_id) / output_vertex_count_per_input_primitive;
  uint in_primitive_first_vertex = in_primitive_id * input_primitive_vertex_count;

  uint out_vertex_id = uint(vert_id) % output_primitive_vertex_count;
  uint out_primitive_id = (uint(vert_id) / output_primitive_vertex_count) % output_primitive_count;

  GreasePencilStrokeData vert_in[4];
  vert_in[0] = srt.input_assembly(in_primitive_first_vertex + 0u);
  vert_in[1] = srt.input_assembly(in_primitive_first_vertex + 1u);
  vert_in[2] = srt.input_assembly(in_primitive_first_vertex + 2u);
  vert_in[3] = srt.input_assembly(in_primitive_first_vertex + 3u);

  VertOut vert_out[4];
  vert_out[0] = srt.vertex_main(vert_in[0]);
  vert_out[1] = srt.vertex_main(vert_in[1]);
  vert_out[2] = srt.vertex_main(vert_in[2]);
  vert_out[3] = srt.vertex_main(vert_in[3]);

  GeomOut out_vert;

  out_vert.gpu_position = float4(NAN_FLT);
  srt.geometry_main(out_vert, vert_out, out_vertex_id, out_primitive_id);

  out_pos = out_vert.gpu_position;
  v_out.mTexCoord = out_vert.tex_coord;
  v_out.mColor = out_vert.final_color;
}

struct FragOut {
  [[frag_color(0)]] float4 color;
};

[[fragment]] void frag_main([[in]] const VertInterp &v_out, [[out]] FragOut &frag_out)
{
  constexpr float2 center = float2(0.0f, 0.5f);
  float4 tColor = v_out.mColor;

  if (tColor.a < 0.0f) {
    tColor.a = tColor.a * -1.0f;
    float dist = length(v_out.mTexCoord - center);
    if (dist > 0.25f) {
      gpu_discard_fragment();
    }
  }

  frag_out.color = tColor;
}

}

PipelineGraphic gpu_shader_annotation(builtin::annotation::vert_main,
                                      builtin::annotation::frag_main);
"###;

pub const INCLUDES: &[&str] = &[
    "GPU_shader_shared.hh",
];
pub const NAMESPACES: &[&str] = &[
    "builtin",
    "annotation",
];
pub const STRUCTS: &[&str] = &[
    "FragOut",
    "GeomOut",
    "Resources",
    "VertInterp",
    "VertOut",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "frag_color",
    "fragment",
    "frequency",
    "in",
    "out",
    "position",
    "push_constant",
    "read)",
    "resource_table",
    "smooth",
    "storage",
    "uniform",
    "vertex",
    "vertex_id",
];
pub const STAGES: &[&str] = &[
    "fragment",
    "vertex",
];
pub const BINDINGS: &[&str] = &[
    "[[push_constant]] float4x4 ModelViewProjectionMatrix;",
    "[[push_constant]] float4x4 ProjectionMatrix;",
    "[[smooth]] float4 mColor;",
    "[[smooth]] float2 mTexCoord;",
];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[
    "#define GPENCIL_FLATCAP 1",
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
    FunctionDesc { name: "get_Z_depth", return_type: "float", params: "float4 point", attributes: "" },
    FunctionDesc { name: "is_equal", return_type: "bool", params: "float4 p1, float4 p2", attributes: "" },
    FunctionDesc { name: "to_screen_space", return_type: "float2", params: "float4 vert", attributes: "" },
    FunctionDesc { name: "input_assembly", return_type: "GreasePencilStrokeData", params: "uint in_vertex_id", attributes: "" },
    FunctionDesc { name: "vertex_main", return_type: "VertOut", params: "GreasePencilStrokeData vert_in", attributes: "" },
    FunctionDesc { name: "strip_emit_vertex", return_type: "void", params: "GeomOut &selected_vert, const uint strip_index, uint out_vertex_id, uint out_primitive_id, GeomOut geom_out", attributes: "" },
    FunctionDesc { name: "geometry_main", return_type: "void", params: "GeomOut &selected_vert, VertOut geom_in[4], uint out_vertex_id, uint out_primitive_id", attributes: "" },
    FunctionDesc { name: "vert_main", return_type: "void", params: "[[resource_table]] const Resources &srt, [[vertex_id]] const int vert_id, [[position]] float4 &out_pos, [[out]] VertInterp &v_out", attributes: "" },
    FunctionDesc { name: "frag_main", return_type: "void", params: "[[in]] const VertInterp &v_out, [[out]] FragOut &frag_out", attributes: "" },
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

pub fn get_z_depth(point: Vec4) -> f32 {
    if point[3] == 0.0 { 0.0 } else { point[2] / point[3] }
}
pub fn is_equal4(p1: Vec4, p2: Vec4) -> bool {
    let limit = 0.0001;
    (p1[0]-p2[0]).abs() < limit && (p1[1]-p2[1]).abs() < limit && (p1[2]-p2[2]).abs() < limit
}
pub fn annotation_thickness_scale(thickness: f32, zoom: f32) -> f32 {
    thickness * zoom.max(0.0)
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
