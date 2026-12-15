//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_node_socket.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_node_socket.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 271;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU rasterization/execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_math_constants.bsl.hh"
#include "gpu_shader_math_matrix_construct.bsl.hh"

namespace builtin::socket {

static constexpr int MAX_SOCKET_PARAMETERS = 4;
static constexpr int MAX_SOCKET_INSTANCE = 32;

struct Parameters {
  [[push_constant]] float4 parameters[MAX_SOCKET_PARAMETERS];
};

struct ParametersInstancing {
  [[push_constant]] float4 parameters[MAX_SOCKET_PARAMETERS * MAX_SOCKET_INSTANCE];
};

struct Resources {
  [[compilation_constant]] bool use_instancing;

  [[push_constant]] float4x4 ModelViewProjectionMatrix;
};

struct VertOut {
  [[flat]] float4 final_color;
  [[flat]] float4 final_outline_color;
  [[flat]] float final_dot_radius;
  [[flat]] float final_outline_thickness;
  [[flat]] float aa_size;
  [[flat]] float2 extrusion;
  [[flat]] int final_shape;
  [[smooth]] float2 uv;
};

struct FragOut {
  [[frag_color(0)]] float4 color;
};

[[vertex]] void main_vert(
    [[resource_table]] const Resources &srt,
    [[resource_table]] [[condition(!use_instancing)]] const Parameters &params,
    [[resource_table]] [[condition(use_instancing)]] const ParametersInstancing &params_inst,
    [[vertex_id]] const int vert_id,
    [[instance_index]] const int inst_id,
    [[position]] float4 &out_pos,
    [[out]] VertOut &v_out)
{
  float4 rect, color_inner, color_outline;
  float outline_thickness, outline_offset, shape, aspect;

  if (srt.use_instancing) [[static_branch]] {

    int offset = inst_id * MAX_SOCKET_PARAMETERS;
    rect = params_inst.parameters[offset + 0];
    color_inner = params_inst.parameters[offset + 1];
    color_outline = params_inst.parameters[offset + 2];
    outline_thickness = params_inst.parameters[offset + 3].x;
    outline_offset = params_inst.parameters[offset + 3].y;
    shape = params_inst.parameters[offset + 3].z;
    aspect = params_inst.parameters[offset + 3].w;
  }
  else {

    rect = params.parameters[0];
    color_inner = params.parameters[1];
    color_outline = params.parameters[2];
    outline_thickness = params.parameters[3].x;
    outline_offset = params.parameters[3].y;
    shape = params.parameters[3].z;
    aspect = params.parameters[3].w;
  }

  float2 originalRectSize = rect.yw - rect.xz;
  float offset = 0.125f * min(originalRectSize.x, originalRectSize.y) +
                 outline_offset * outline_thickness;
  float2 ofs = float2(offset, -offset);
  float2 pos;
  switch (vert_id) {
    default:
    case 0: {
      pos = rect.xz + ofs.yy;
      break;
    }
    case 1: {
      pos = rect.xw + ofs.yx;
      break;
    }
    case 2: {
      pos = rect.yz + ofs.xy;
      break;
    }
    case 3: {
      pos = rect.yw + ofs.xx;
      break;
    }
  }

  out_pos = srt.ModelViewProjectionMatrix * float4(pos, 0.0f, 1.0f);

  float2 rectSize = rect.yw - rect.xz + 2.0f * float2(outline_offset, outline_offset);
  float minSize = min(rectSize.x, rectSize.y);

  float2 centeredCoordinates = pos - ((rect.xz + rect.yw) / 2.0f);
  v_out.uv = centeredCoordinates / minSize;

  float ratio = rectSize.x / rectSize.y;
  v_out.extrusion = (ratio > 1.0f) ? float2((ratio - 1.0f) / 2.0f, 0.0f) :
                                     float2(0.0f, ((1.0f / ratio) - 1.0f) / 2.0f);

  v_out.final_shape = int(shape);
  v_out.final_outline_thickness = outline_thickness / minSize;
  v_out.final_dot_radius = outline_thickness / minSize;
  v_out.aa_size = 1.0f * aspect / minSize;

  v_out.final_color = color_inner;
  v_out.final_outline_color = color_outline;
}

enum SocketDisplayShape : int {
  SOCK_DISPLAY_SHAPE_CIRCLE = 0,
  SOCK_DISPLAY_SHAPE_SQUARE = 1,
  SOCK_DISPLAY_SHAPE_DIAMOND = 2,
  SOCK_DISPLAY_SHAPE_CIRCLE_DOT = 3,
  SOCK_DISPLAY_SHAPE_SQUARE_DOT = 4,
  SOCK_DISPLAY_SHAPE_DIAMOND_DOT = 5,
  SOCK_DISPLAY_SHAPE_LINE = 6,
  SOCK_DISPLAY_SHAPE_VOLUME_GRID = 7,
  SOCK_DISPLAY_SHAPE_LIST = 8,
};

float square_sdf(float2 absCo, float2 half_size)
{
  float2 extruded_co = absCo - half_size;
  float2 clamped_extruded_co = float2(max(0.0f, extruded_co.x), max(0.0f, extruded_co.y));

  float exterior_distance_squared = dot(clamped_extruded_co, clamped_extruded_co);

  float interior_distance = min(max(extruded_co.x, extruded_co.y), 0.0f);
  float interior_distance_squared = interior_distance * interior_distance;

  return exterior_distance_squared - interior_distance_squared;
}

float2 rotate_45(float2 co)
{
  return from_rotation(AngleRadian{M_PI * 0.25f}) * co;
}

float2 calculate_thresholds(float aa_size, float threshold)
{

  float inner_threshold = (threshold - 0.5f * aa_size) * abs(threshold - 0.5f * aa_size);
  float outer_threshold = (threshold + 0.5f * aa_size) * abs(threshold + 0.5f * aa_size);
  return float2(inner_threshold, outer_threshold);
}

[[fragment]] void main_frag([[in]] const VertOut &v_out, [[out]] FragOut &frag_out)
{
  float2 absUV = abs(v_out.uv);
  float2 co = max(float2(absUV - v_out.extrusion), float2(0.0f));

  float distance_squared = 0.0f;
  float alpha_threshold = 0.0f;
  float dot_threshold = -1.0f;

  constexpr float circle_radius = 0.5f;
  const float square_radius = 0.5f / sqrt(2.0f / M_PI) * M_SQRT1_2;
  const float diamond_radius = 0.5f / sqrt(2.0f / M_PI) * M_SQRT1_2;
  constexpr float corner_rounding = 0.0f;

  switch (v_out.final_shape) {
    default:
    case SOCK_DISPLAY_SHAPE_CIRCLE: {
      distance_squared = dot(co, co);
      alpha_threshold = circle_radius;
      break;
    }
    case SOCK_DISPLAY_SHAPE_CIRCLE_DOT: {
      distance_squared = dot(co, co);
      alpha_threshold = circle_radius;
      dot_threshold = v_out.final_dot_radius;
      break;
    }
    case SOCK_DISPLAY_SHAPE_SQUARE: {
      distance_squared = square_sdf(co, float2(square_radius - corner_rounding));
      alpha_threshold = corner_rounding;
      break;
    }
    case SOCK_DISPLAY_SHAPE_SQUARE_DOT: {
      distance_squared = square_sdf(co, float2(square_radius - corner_rounding));
      alpha_threshold = corner_rounding;
      dot_threshold = v_out.final_dot_radius;
      break;
    }
    case SOCK_DISPLAY_SHAPE_DIAMOND: {
      distance_squared = square_sdf(abs(rotate_45(co)), float2(diamond_radius - corner_rounding));
      alpha_threshold = corner_rounding;
      break;
    }
    case SOCK_DISPLAY_SHAPE_DIAMOND_DOT: {
      distance_squared = square_sdf(abs(rotate_45(co)), float2(diamond_radius - corner_rounding));
      alpha_threshold = corner_rounding;
      dot_threshold = v_out.final_dot_radius;
      break;
    }
    case SOCK_DISPLAY_SHAPE_LINE: {
      distance_squared = square_sdf(co, float2(square_radius * 0.75f, square_radius * 1.4f));
      alpha_threshold = corner_rounding;
      break;
    }
    case SOCK_DISPLAY_SHAPE_VOLUME_GRID: {
      constexpr float rect_side_length = 0.25f;
      const float2 oversize = float2(0.0f, square_radius * 1.4f) / 2.5f;
      const float2 rect_corner = max(float2(rect_side_length), v_out.extrusion / 2.0f + oversize) +
                                 v_out.final_outline_thickness / 4.0f;
      const float2 mirrored_uv = abs(abs(v_out.uv) - rect_corner);
      distance_squared = square_sdf(mirrored_uv,
                                    rect_corner + v_out.final_outline_thickness / 2.0f);
      alpha_threshold = corner_rounding;
      break;
    }
    case SOCK_DISPLAY_SHAPE_LIST: {
      constexpr float2 rect_side_length = float2(0.5f, 0.25f);
      const float2 oversize = float2(0.0f, square_radius * 1.4f) / 2.5f;
      const float2 rect_corner = max(rect_side_length, v_out.extrusion / 2.0f + oversize) +
                                 v_out.final_outline_thickness / 4.0f;
      const float2 mirrored_uv = float2(
          abs(v_out.uv.x),
          abs(abs(abs(v_out.uv.y) - rect_corner.y / 1.5f) - rect_corner.y / 1.5f));
      distance_squared = square_sdf(
          mirrored_uv, (rect_corner + v_out.final_outline_thickness / 2.0f) / float2(1.0f, 1.5f));
      break;
    }
  }

  float2 alpha_thresholds = calculate_thresholds(v_out.aa_size, alpha_threshold);
  float2 outline_thresholds = calculate_thresholds(
      v_out.aa_size, alpha_threshold - v_out.final_outline_thickness);
  float2 dot_thresholds = calculate_thresholds(v_out.aa_size, dot_threshold);

  float alpha_mask = smoothstep(alpha_thresholds[1], alpha_thresholds[0], distance_squared);
  float dot_mask = smoothstep(dot_thresholds[1], dot_thresholds[0], dot(co, co));
  float outline_mask = smoothstep(outline_thresholds[0], outline_thresholds[1], distance_squared) +
                       dot_mask;

  frag_out.color = mix(v_out.final_color, v_out.final_outline_color, outline_mask);
  frag_out.color.a *= alpha_mask;
}

}

PipelineGraphic gpu_shader_2D_node_socket(builtin::socket::main_vert,
                                          builtin::socket::main_frag,
                                          builtin::socket::Resources{.use_instancing = false});
PipelineGraphic gpu_shader_2D_node_socket_inst(builtin::socket::main_vert,
                                               builtin::socket::main_frag,
                                               builtin::socket::Resources{.use_instancing = true});
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_math_constants.bsl.hh",
    "gpu_shader_math_matrix_construct.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[
    "builtin",
];
pub const STRUCTS: &[&str] = &[
    "FragOut",
    "Parameters",
    "ParametersInstancing",
    "Resources",
    "VertOut",
];
pub const ENUMS: &[&str] = &[
    "SocketDisplayShape",
];
pub const ATTRIBUTES: &[&str] = &[
    "compilation_constant",
    "flat",
    "fragment",
    "in",
    "instance_index",
    "out",
    "position",
    "push_constant",
    "resource_table",
    "smooth",
    "static_branch",
    "vertex",
    "vertex_id",
];
pub const STAGES: &[&str] = &[
    "fragment",
    "vertex",
];
pub const BINDINGS: &[&str] = &[
    "[[compilation_constant]] bool use_instancing;",
    "[[flat]] float aa_size;",
    "[[flat]] float final_dot_radius;",
    "[[flat]] float final_outline_thickness;",
    "[[flat]] float2 extrusion;",
    "[[flat]] float4 final_color;",
    "[[flat]] float4 final_outline_color;",
    "[[flat]] int final_shape;",
    "[[push_constant]] float4 parameters[MAX_SOCKET_PARAMETERS * MAX_SOCKET_INSTANCE];",
    "[[push_constant]] float4 parameters[MAX_SOCKET_PARAMETERS];",
    "[[push_constant]] float4x4 ModelViewProjectionMatrix;",
    "[[smooth]] float2 uv;",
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
    FunctionDesc { name: "square_sdf", return_type: "float", params: "float2 absCo, float2 half_size", attributes: "" },
    FunctionDesc { name: "rotate_45", return_type: "float2", params: "float2 co", attributes: "" },
    FunctionDesc { name: "calculate_thresholds", return_type: "float2", params: "float aa_size, float threshold", attributes: "" },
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

