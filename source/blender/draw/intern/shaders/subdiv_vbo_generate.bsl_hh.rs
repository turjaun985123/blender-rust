//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/subdiv_vbo_generate.bsl.hh`.
//!
//! The shader program itself is carried verbatim (comments removed) in
//! [`SHADER_SOURCE`], exactly as a host program would embed it for the GPU
//! backend compiler. Around it this module records, as typed host-side data,
//! everything the surrounding engine needs to wire the shader up: its include
//! dependencies, declared types and functions, resource bindings with their
//! slot expressions and access modes, preprocessor/constant definitions and
//! its entry points per stage. No GPU call is made here; a backend consumes
//! [`descriptor`] plus [`SHADER_SOURCE`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/subdiv_vbo_generate.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 507;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "subdiv_vbo_generate";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "compute entry `normals_accumulate_main` (local_size SUBDIV_GROUP_SIZE); compute entry `edge_fac_main` (local_size SUBDIV_GROUP_SIZE); compute entry `edituv_stretch_area_main` (local_size SUBDIV_GROUP_SIZE); compute entry `edituv_stretch_angle_main` (local_size SUBDIV_GROUP_SIZE); compute entry `loop_normals_main` (local_size SUBDIV_GROUP_SIZE); compute entry `paint_overlay_flag_main` (local_size SUBDIV_GROUP_SIZE); compute entry `sculpt_data_main` (local_size SUBDIV_GROUP_SIZE)";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "draw_attribute_shader_shared.hh",
    "draw_subdiv_shader_shared.hh",
    "gpu_shader_math_constants.bsl.hh",
    "subdiv_common.bsl.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[
    "NormalAccumulate",
    "EdgeFac",
    "EditUVStretchArea",
    "EditUVStretchAngle",
    "LoopNormalsResource",
    "PaintResource",
    "SculptResources",
];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "add_newell_cross_v3_v3v3",
    "angle_normalized_v3v3",
    "find_prev_and_next_vertex_on_face",
    "normals_accumulate_main",
    "loop_edge_factor_get",
    "compute_line_factor",
    "edge_fac_main",
    "edituv_stretch_area_main",
    "edituv_stretch_angle_main",
    "write_output",
    "loop_normals_main",
    "is_face_selected",
    "is_face_hidden",
    "get_loop_flag",
    "paint_overlay_flag_main",
    "sculpt_data_main",
    "edge_fac",
    "edituv_stretch_angle",
    "edituv_stretch_area",
    "normals_accumulate",
    "loop_normals",
    "paint_overlay_flag",
    "sculpt_data",
];
/// Preprocessor and constant definitions as `(name, value-expression)` pairs.
pub const DEFINITIONS: &[(&str, &str)] = &[
    ("start_corner_index_other", "uint(quad_other * 4)"),
    ("face_normal_other", "normalize(cross(v1 - v0, v2 - v0))"),
    ("quad_index", "srt.get_global_invocation_index(global_id, num_work_groups)"),
    ("start_loop_index", "quad_index * 4"),
    ("coarse_quad_index", "poly_ofs.coarse_face_index_from_subdiv_quad_index(\n      quad_index, uint(srt.shader_data.coarse_face_count))"),
    ("dst_index", "start_loop_index + i"),
    ("src_index", "lnors.vert_loop_map[dst_index]"),
];
/// Enumerator names declared by the shader, if any.
pub const ENUMERATORS: &[&str] = &[];

/// How a shader resource is bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingKind {
    Uniform,
    Storage,
    Sampler,
    PushConstant,
    CompilationConstant,
    SpecializationConstant,
}

/// One resource binding declared in the shader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
    pub kind: BindingKind,
    /// Slot expression as written in the source (a number or a named slot).
    pub slot: &'static str,
    /// Access qualifier (`read`, `write`, `read_write`) or empty.
    pub access: &'static str,
    /// Declared member name the binding applies to, if identifiable.
    pub member: &'static str,
}

/// Every resource binding declared in the shader, in source order.
pub const BINDINGS: &[Binding] = &[
    Binding { kind: BindingKind::Storage, slot: "NORMALS_ACCUMULATE_POS_BUF_SLOT", access: "read", member: "positions" },
    Binding { kind: BindingKind::Storage, slot: "NORMALS_ACCUMULATE_FACE_ADJACENCY_OFFSETS_BUF_SLOT", access: "read", member: "face_adjacency_offsets" },
    Binding { kind: BindingKind::Storage, slot: "NORMALS_ACCUMULATE_FACE_ADJACENCY_LISTS_BUF_SLOT", access: "read", member: "face_adjacency_lists" },
    Binding { kind: BindingKind::Storage, slot: "NORMALS_ACCUMULATE_VERTEX_LOOP_MAP_BUF_SLOT", access: "read", member: "vert_loop_map" },
    Binding { kind: BindingKind::PushConstant, slot: "", access: "", member: "vert_normals" },
    Binding { kind: BindingKind::Storage, slot: "NORMALS_ACCUMULATE_NORMALS_BUF_SLOT", access: "write", member: "vert_normals" },
    Binding { kind: BindingKind::Storage, slot: "EDGE_FAC_POS_BUF_SLOT", access: "read", member: "positions" },
    Binding { kind: BindingKind::Storage, slot: "EDGE_FAC_EDGE_DRAW_FLAG_BUF_SLOT", access: "read", member: "input_edge_draw_flag" },
    Binding { kind: BindingKind::Storage, slot: "EDGE_FAC_POLY_OTHER_MAP_BUF_SLOT", access: "read", member: "input_poly_other_map" },
    Binding { kind: BindingKind::Storage, slot: "EDGE_FAC_EDGE_FAC_BUF_SLOT", access: "write", member: "output_edge_fac" },
    Binding { kind: BindingKind::Storage, slot: "STRETCH_AREA_COARSE_STRETCH_AREA_BUF_SLOT", access: "read", member: "coarse_stretch_area" },
    Binding { kind: BindingKind::Storage, slot: "STRETCH_AREA_SUBDIV_STRETCH_AREA_BUF_SLOT", access: "write", member: "subdiv_stretch_area" },
    Binding { kind: BindingKind::Storage, slot: "STRETCH_ANGLE_POS_BUF_SLOT", access: "read", member: "positions" },
    Binding { kind: BindingKind::Storage, slot: "STRETCH_ANGLE_UVS_BUF_SLOT", access: "read", member: "uvs" },
    Binding { kind: BindingKind::Storage, slot: "STRETCH_ANGLE_UV_STRETCHES_BUF_SLOT", access: "write", member: "uv_stretches" },
    Binding { kind: BindingKind::Storage, slot: "LOOP_NORMALS_POS_SLOT", access: "read", member: "positions" },
    Binding { kind: BindingKind::Storage, slot: "LOOP_NORMALS_EXTRA_COARSE_FACE_DATA_BUF_SLOT", access: "read", member: "extra_coarse_face_data" },
    Binding { kind: BindingKind::Storage, slot: "LOOP_NORMALS_VERT_NORMALS_BUF_SLOT", access: "read", member: "vert_normals" },
    Binding { kind: BindingKind::Storage, slot: "LOOP_NORMALS_VERTEX_LOOP_MAP_BUF_SLOT", access: "read", member: "vert_loop_map" },
    Binding { kind: BindingKind::PushConstant, slot: "", access: "", member: "output_lnor" },
    Binding { kind: BindingKind::PushConstant, slot: "", access: "", member: "output_lnor" },
    Binding { kind: BindingKind::Storage, slot: "LOOP_NORMALS_OUTPUT_LNOR_BUF_SLOT", access: "write", member: "output_lnor" },
    Binding { kind: BindingKind::Storage, slot: "PAINT_OVERLAY_EXTRA_COARSE_FACE_DATA_BUF_SLOT", access: "read", member: "extra_coarse_face_data" },
    Binding { kind: BindingKind::Storage, slot: "PAINT_OVERLAY_EXTRA_INPUT_VERT_ORIG_INDEX_SLOT", access: "read", member: "input_vert_origindex" },
    Binding { kind: BindingKind::Storage, slot: "PAINT_OVERLAY_OUTPUT_FLAG_SLOT", access: "write", member: "flags" },
    Binding { kind: BindingKind::Storage, slot: "SCULPT_DATA_SCULPT_FACE_SET_COLOR_BUF_SLOT", access: "read", member: "face_set_color" },
    Binding { kind: BindingKind::Storage, slot: "SCULPT_DATA_SCULPT_MASK_BUF_SLOT", access: "read", member: "mask" },
    Binding { kind: BindingKind::Storage, slot: "SCULPT_DATA_SCULPT_DATA_BUF_SLOT", access: "write", member: "data_buf" },
];

/// Shader stage of an entry point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Vertex,
    Fragment,
    Compute,
}

/// One entry point of the shader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryPoint {
    pub stage: Stage,
    pub name: &'static str,
    /// `local_size` expression for compute entries, empty otherwise.
    pub local_size: &'static str,
}

/// Every entry point declared in the shader (empty for library modules).
pub const ENTRY_POINTS: &[EntryPoint] = &[
    EntryPoint { stage: Stage::Compute, name: "normals_accumulate_main", local_size: "SUBDIV_GROUP_SIZE" },
    EntryPoint { stage: Stage::Compute, name: "edge_fac_main", local_size: "SUBDIV_GROUP_SIZE" },
    EntryPoint { stage: Stage::Compute, name: "edituv_stretch_area_main", local_size: "SUBDIV_GROUP_SIZE" },
    EntryPoint { stage: Stage::Compute, name: "edituv_stretch_angle_main", local_size: "SUBDIV_GROUP_SIZE" },
    EntryPoint { stage: Stage::Compute, name: "loop_normals_main", local_size: "SUBDIV_GROUP_SIZE" },
    EntryPoint { stage: Stage::Compute, name: "paint_overlay_flag_main", local_size: "SUBDIV_GROUP_SIZE" },
    EntryPoint { stage: Stage::Compute, name: "sculpt_data_main", local_size: "SUBDIV_GROUP_SIZE" },
];

/// The shader source, comments removed, ready for a backend compiler.
pub const SHADER_SOURCE: &str = r##"
#pragma once

#include "draw_attribute_shader_shared.hh"
#include "draw_subdiv_shader_shared.hh"
#include "gpu_shader_math_constants.bsl.hh"
#include "subdiv_common.bsl.hh"

namespace subdiv {

void add_newell_cross_v3_v3v3(float3 &n, float3 v_prev, float3 v_curr)
{
  n[0] += (v_prev[1] - v_curr[1]) * (v_prev[2] + v_curr[2]);
  n[1] += (v_prev[2] - v_curr[2]) * (v_prev[0] + v_curr[0]);
  n[2] += (v_prev[0] - v_curr[0]) * (v_prev[1] + v_curr[1]);
}

float angle_normalized_v3v3(float3 v1, float3 v2)
{
  
  bool q = (dot(v1, v2) >= 0.0f);
  float3 v = (q) ? (v1 - v2) : (v1 + v2);
  float a = 2.0f * asin(length(v) / 2.0f);
  return (q) ? a : M_PI - a;
}

struct NormalAccumulate {
  [[storage(NORMALS_ACCUMULATE_POS_BUF_SLOT, read)]] StoredFloat3 (&positions)[];
  [[storage(NORMALS_ACCUMULATE_FACE_ADJACENCY_OFFSETS_BUF_SLOT,
            read)]] uint (&face_adjacency_offsets)[];
  [[storage(NORMALS_ACCUMULATE_FACE_ADJACENCY_LISTS_BUF_SLOT,
            read)]] uint (&face_adjacency_lists)[];
  [[storage(NORMALS_ACCUMULATE_VERTEX_LOOP_MAP_BUF_SLOT, read)]] uint (&vert_loop_map)[];

  [[push_constant]] const bool use_hq;
  [[storage(NORMALS_ACCUMULATE_NORMALS_BUF_SLOT, write)]] uint (&vert_normals)[];

  void find_prev_and_next_vertex_on_face(
      uint face_index, uint vertex_index, uint &curr, uint &next, uint &prev)
  {
    uint start_loop_index = face_index * 4;

    for (uint i = 0; i < 4; i++) {
      uint subdiv_vert_index = vert_loop_map[start_loop_index + i];

      if (subdiv_vert_index == vertex_index) {
        curr = i;
        next = (i + 1) % 4;
        prev = (i + 4 - 1) % 4;
        break;
      }
    }
  }
};

[[compute, local_size(SUBDIV_GROUP_SIZE)]]
void normals_accumulate_main([[resource_table]] const SubdivResources &srt,
                             [[resource_table]] NormalAccumulate &accum,
                             [[global_invocation_id]] const uint3 global_id,
                             [[num_work_groups]] const uint3 num_work_groups)
{
  uint vertex_index = srt.get_global_invocation_index(global_id, num_work_groups);
  if (vertex_index >= srt.shader_data.total_dispatch_size) {
    return;
  }

  uint first_adjacent_face_offset = accum.face_adjacency_offsets[vertex_index];
  uint number_of_adjacent_faces = accum.face_adjacency_offsets[vertex_index + 1] -
                                  first_adjacent_face_offset;

  float3 accumulated_normal = float3(0.0f);

  
  for (uint i = 0; i < number_of_adjacent_faces; i++) {
    uint adjacent_face = accum.face_adjacency_lists[first_adjacent_face_offset + i];
    uint start_loop_index = adjacent_face * 4;

    
    float3 verts[4];
    for (uint j = 0; j < 4; j++) [[unroll]] {
      StoredFloat3 data = accum.positions[start_loop_index + j];
      verts[j] = load_data(data);
    }

    float3 face_normal = float3(0.0f);
    add_newell_cross_v3_v3v3(face_normal, verts[0], verts[1]);
    add_newell_cross_v3_v3v3(face_normal, verts[1], verts[2]);
    add_newell_cross_v3_v3v3(face_normal, verts[2], verts[3]);
    add_newell_cross_v3_v3v3(face_normal, verts[3], verts[0]);

    
    uint curr_vert = 0;
    uint next_vert = 0;
    uint prev_vert = 0;
    accum.find_prev_and_next_vertex_on_face(
        adjacent_face, vertex_index, curr_vert, next_vert, prev_vert);

    float3 curr_co = verts[curr_vert];
    float3 prev_co = verts[next_vert];
    float3 next_co = verts[prev_vert];

    float3 edvec_prev = normalize(prev_co - curr_co);
    float3 edvec_next = normalize(curr_co - next_co);

    float fac = acos(-dot(edvec_prev, edvec_next));

    accumulated_normal += face_normal * fac;
  }

  accumulated_normal = normalize(accumulated_normal);
  if (accum.use_hq) {
    accum.vert_normals[vertex_index * 2 + 0] = packSnorm2x16(accumulated_normal.xy);
    accum.vert_normals[vertex_index * 2 + 1] = packSnorm2x16(accumulated_normal.zz);
  }
  else {
    accum.vert_normals[vertex_index] = packSnorm3x10_1x2(accumulated_normal.xyzz);
  }
}

float loop_edge_factor_get(float3 fa_no, float3 fb_no)
{
  float cosine = dot(fa_no, fb_no);
  
  float fac = (200 * (cosine - 1.0f)) + 1.0f;
  
  return clamp(fac, 0.0f, 1.0f) * (254.0f / 255.0f);
}

struct EdgeFac {
  [[storage(EDGE_FAC_POS_BUF_SLOT, read)]] StoredFloat3 (&positions)[];
  [[storage(EDGE_FAC_EDGE_DRAW_FLAG_BUF_SLOT, read)]] uint (&input_edge_draw_flag)[];
  [[storage(EDGE_FAC_POLY_OTHER_MAP_BUF_SLOT, read)]] int (&input_poly_other_map)[];
  [[storage(EDGE_FAC_EDGE_FAC_BUF_SLOT, write)]] float (&output_edge_fac)[];

  float compute_line_factor(uint corner_index, float3 face_normal)
  {
    if (input_edge_draw_flag[corner_index] == 0) {
      return 1.0f;
    }

    int quad_other = input_poly_other_map[corner_index];
    if (quad_other == -1) {
      
      return 0.0f;
    }

    const uint start_corner_index_other = uint(quad_other * 4);
    const StoredFloat3 f0 = positions[start_corner_index_other + 0];
    const StoredFloat3 f1 = positions[start_corner_index_other + 1];
    const StoredFloat3 f2 = positions[start_corner_index_other + 2];
    const float3 v0 = load_data(f0);
    const float3 v1 = load_data(f1);
    const float3 v2 = load_data(f2);
    const float3 face_normal_other = normalize(cross(v1 - v0, v2 - v0));

    return loop_edge_factor_get(face_normal, face_normal_other);
  }
};

[[compute, local_size(SUBDIV_GROUP_SIZE)]]
void edge_fac_main([[resource_table]] const SubdivResources &srt,
                   [[resource_table]] EdgeFac &edges,
                   [[global_invocation_id]] const uint3 global_id,
                   [[num_work_groups]] const uint3 num_work_groups)
{
  
  const uint quad_index = srt.get_global_invocation_index(global_id, num_work_groups);
  if (quad_index >= srt.shader_data.total_dispatch_size) {
    return;
  }

  
  const uint start_loop_index = quad_index * 4;

  
  StoredFloat3 f0 = edges.positions[start_loop_index + 0];
  StoredFloat3 f1 = edges.positions[start_loop_index + 1];
  StoredFloat3 f2 = edges.positions[start_loop_index + 2];
  float3 v0 = load_data(f0);
  float3 v1 = load_data(f1);
  float3 v2 = load_data(f2);
  float3 face_normal = normalize(cross(v1 - v0, v2 - v0));

  for (uint i = 0; i < 4; i++) {
    edges.output_edge_fac[start_loop_index + i] = edges.compute_line_factor(start_loop_index + i,
                                                                            face_normal);
  }
}

struct EditUVStretchArea {
  [[storage(STRETCH_AREA_COARSE_STRETCH_AREA_BUF_SLOT, read)]] float (&coarse_stretch_area)[];
  [[storage(STRETCH_AREA_SUBDIV_STRETCH_AREA_BUF_SLOT, write)]] float (&subdiv_stretch_area)[];
};

[[compute, local_size(SUBDIV_GROUP_SIZE)]]
void edituv_stretch_area_main([[resource_table]] const SubdivResources &srt,
                              [[resource_table]] const PolygonOffsetBase &poly_ofs,
                              [[resource_table]] EditUVStretchArea &edit,
                              [[global_invocation_id]] const uint3 global_id,
                              [[num_work_groups]] const uint3 num_work_groups)
{
  
  const uint quad_index = srt.get_global_invocation_index(global_id, num_work_groups);
  if (quad_index >= srt.shader_data.total_dispatch_size) {
    return;
  }

  
  uint start_loop_index = quad_index * 4;

  uint coarse_quad_index = poly_ofs.coarse_face_index_from_subdiv_quad_index(
      quad_index, uint(srt.shader_data.coarse_face_count));

  for (uint i = 0; i < 4; i++) [[unroll]] {
    edit.subdiv_stretch_area[start_loop_index + i] = edit.coarse_stretch_area[coarse_quad_index];
  }
}

struct EditUVStretchAngle {
  [[storage(STRETCH_ANGLE_POS_BUF_SLOT, read)]] StoredFloat3 (&positions)[];
  [[storage(STRETCH_ANGLE_UVS_BUF_SLOT, read)]] packed_float2 (&uvs)[];
  [[storage(STRETCH_ANGLE_UV_STRETCHES_BUF_SLOT, write)]] UVStretchAngle (&uv_stretches)[];
};

[[compute, local_size(SUBDIV_GROUP_SIZE)]]
void edituv_stretch_angle_main([[resource_table]] const SubdivResources &srt,
                               [[resource_table]] EditUVStretchAngle &edit,
                               [[global_invocation_id]] const uint3 global_id,
                               [[num_work_groups]] const uint3 num_work_groups)
{
  
  const uint quad_index = srt.get_global_invocation_index(global_id, num_work_groups);
  if (quad_index >= srt.shader_data.total_dispatch_size) {
    return;
  }

  uint start_loop_index = quad_index * 4;

  for (uint i = 0; i < 4; i++) {
    uint cur_loop_index = start_loop_index + i;
    uint next_loop_index = start_loop_index + (i + 1) % 4;
    uint prev_loop_index = start_loop_index + (i + 3) % 4;

    
    float2 cur_uv = edit.uvs[uint(srt.shader_data.src_offset) + cur_loop_index];
    float2 next_uv = edit.uvs[uint(srt.shader_data.src_offset) + next_loop_index];
    float2 prev_uv = edit.uvs[uint(srt.shader_data.src_offset) + prev_loop_index];

    float2 norm_uv_edge0 = normalize(prev_uv - cur_uv);
    float2 norm_uv_edge1 = normalize(cur_uv - next_uv);

    
    StoredFloat3 curr_data = edit.positions[cur_loop_index];
    StoredFloat3 next_data = edit.positions[next_loop_index];
    StoredFloat3 prev_data = edit.positions[prev_loop_index];
    float3 curr_pos = load_data(curr_data);
    float3 next_pos = load_data(next_data);
    float3 prev_pos = load_data(prev_data);

    float3 norm_pos_edge0 = normalize(prev_pos - curr_pos);
    float3 norm_pos_edge1 = normalize(curr_pos - next_pos);

    
    UVStretchAngle stretch;
    stretch.uv_angle0 = atan(norm_uv_edge0.y, norm_uv_edge0.x) * M_1_PI;
    stretch.uv_angle1 = atan(norm_uv_edge1.y, norm_uv_edge1.x) * M_1_PI;
    stretch.angle = angle_normalized_v3v3(norm_pos_edge0, norm_pos_edge1) * M_1_PI;

    edit.uv_stretches[cur_loop_index] = stretch;
  }
}

struct LoopNormalsResource {
  [[storage(LOOP_NORMALS_POS_SLOT, read)]] StoredFloat3 (&positions)[];
  [[storage(LOOP_NORMALS_EXTRA_COARSE_FACE_DATA_BUF_SLOT, read)]] uint (&extra_coarse_face_data)[];
  [[storage(LOOP_NORMALS_VERT_NORMALS_BUF_SLOT, read)]] uint (&vert_normals)[];
  [[storage(LOOP_NORMALS_VERTEX_LOOP_MAP_BUF_SLOT, read)]] uint (&vert_loop_map)[];
  
  [[push_constant]] const bool use_hq;
  
  [[push_constant]] const bool use_vert_normals;
  [[storage(LOOP_NORMALS_OUTPUT_LNOR_BUF_SLOT, write)]] uint (&output_lnor)[];

  void write_output(uint index, float3 nor)
  {
    if (use_hq) {
      output_lnor[index * 2 + 0] = packSnorm2x16(nor.xy);
      output_lnor[index * 2 + 1] = packSnorm2x16(nor.zz); 
    }
    else {
      output_lnor[index] = packSnorm3x10_1x2(nor.xyzz); 
    }
  }
};

[[compute, local_size(SUBDIV_GROUP_SIZE)]]
void loop_normals_main([[resource_table]] const SubdivResources &srt,
                       [[resource_table]] const PolygonOffsetBase &poly_ofs,
                       [[resource_table]] LoopNormalsResource &lnors,
                       [[global_invocation_id]] const uint3 global_id,
                       [[num_work_groups]] const uint3 num_work_groups)
{
  
  const uint quad_index = srt.get_global_invocation_index(global_id, num_work_groups);
  if (quad_index >= srt.shader_data.total_dispatch_size) {
    return;
  }

  
  const uint start_loop_index = quad_index * 4;

  const uint coarse_quad_index = poly_ofs.coarse_face_index_from_subdiv_quad_index(
      quad_index, uint(srt.shader_data.coarse_face_count));

  if (lnors.use_vert_normals || (lnors.extra_coarse_face_data[coarse_quad_index] &
                                 srt.shader_data.coarse_face_smooth_mask) != 0)
  {
    
    for (uint i = 0; i < 4u; i++) [[unroll]] {
      const uint dst_index = start_loop_index + i;
      const uint src_index = lnors.vert_loop_map[dst_index];
      if (lnors.use_hq) {
        lnors.output_lnor[dst_index * 2 + 0] = lnors.vert_normals[src_index * 2 + 0];
        lnors.output_lnor[dst_index * 2 + 1] = lnors.vert_normals[src_index * 2 + 1];
      }
      else {
        lnors.output_lnor[dst_index] = lnors.vert_normals[src_index];
      }
    }
  }
  else {
    StoredFloat3 f0 = lnors.positions[start_loop_index + 0];
    StoredFloat3 f1 = lnors.positions[start_loop_index + 1];
    StoredFloat3 f2 = lnors.positions[start_loop_index + 2];
    StoredFloat3 f3 = lnors.positions[start_loop_index + 3];
    float3 v0 = load_data(f0);
    float3 v1 = load_data(f1);
    float3 v2 = load_data(f2);
    float3 v3 = load_data(f3);

    float3 face_normal = float3(0.0f);
    add_newell_cross_v3_v3v3(face_normal, v0, v1);
    add_newell_cross_v3_v3v3(face_normal, v1, v2);
    add_newell_cross_v3_v3v3(face_normal, v2, v3);
    add_newell_cross_v3_v3v3(face_normal, v3, v0);

    float3 normal = normalize(face_normal);

    for (uint i = 0; i < 4; i++) [[unroll]] {
      lnors.write_output(start_loop_index + i, normal);
    }
  }
}

struct PaintResource {
  [[resource_table]] const SubdivResources &srt;

  [[storage(PAINT_OVERLAY_EXTRA_COARSE_FACE_DATA_BUF_SLOT,
            read)]] uint (&extra_coarse_face_data)[];
  [[storage(PAINT_OVERLAY_EXTRA_INPUT_VERT_ORIG_INDEX_SLOT, read)]] int (&input_vert_origindex)[];
  [[storage(PAINT_OVERLAY_OUTPUT_FLAG_SLOT, write)]] int (&flags)[];

  bool is_face_selected(uint coarse_quad_index)
  {
    return (extra_coarse_face_data[coarse_quad_index] & srt.shader_data.coarse_face_select_mask) !=
           0u;
  }

  bool is_face_hidden(uint coarse_quad_index)
  {
    return (extra_coarse_face_data[coarse_quad_index] & srt.shader_data.coarse_face_hidden_mask) !=
           0u;
  }

  
  int get_loop_flag(uint coarse_quad_index, int vert_origindex)
  {
    if (is_face_hidden(coarse_quad_index) ||
        (srt.shader_data.is_edit_mode && vert_origindex == -1))
    {
      return -1;
    }
    if (is_face_selected(coarse_quad_index)) {
      return 1;
    }
    return 0;
  }
};

[[compute, local_size(SUBDIV_GROUP_SIZE)]]
void paint_overlay_flag_main([[resource_table]] const SubdivResources &srt,
                             [[resource_table]] const PolygonOffsetBase &poly_ofs,
                             [[resource_table]] PaintResource &paint,
                             [[global_invocation_id]] const uint3 global_id,
                             [[num_work_groups]] const uint3 num_work_groups)
{
  
  const uint quad_index = srt.get_global_invocation_index(global_id, num_work_groups);
  if (quad_index >= srt.shader_data.total_dispatch_size) {
    return;
  }

  
  const uint start_loop_index = quad_index * 4;

  const uint coarse_quad_index = poly_ofs.coarse_face_index_from_subdiv_quad_index(
      quad_index, uint(srt.shader_data.coarse_face_count));
  for (uint i = 0; i < 4; i++) [[unroll]] {
    int origindex = paint.input_vert_origindex[start_loop_index + i];
    int flag = paint.get_loop_flag(coarse_quad_index, origindex);

    paint.flags[start_loop_index + i] = flag;
  }
}

struct SculptResources {
  [[storage(SCULPT_DATA_SCULPT_FACE_SET_COLOR_BUF_SLOT, read)]] uint (&face_set_color)[];
  [[storage(SCULPT_DATA_SCULPT_MASK_BUF_SLOT, read)]] float (&mask)[];
  [[storage(SCULPT_DATA_SCULPT_DATA_BUF_SLOT, write)]] SculptData (&data_buf)[];
};

[[compute, local_size(SUBDIV_GROUP_SIZE)]]
void sculpt_data_main([[resource_table]] const SubdivResources &srt,
                      [[resource_table]] SculptResources &sculpt,
                      [[global_invocation_id]] const uint3 global_id,
                      [[num_work_groups]] const uint3 num_work_groups)
{
  
  const uint quad_index = srt.get_global_invocation_index(global_id, num_work_groups);
  if (quad_index >= srt.shader_data.total_dispatch_size) {
    return;
  }

  const uint start_loop_index = quad_index * 4;

  for (uint loop_index = start_loop_index; loop_index < start_loop_index + 4; loop_index++) {
    SculptData data = {
        .face_set_color = sculpt.face_set_color[loop_index],
        .mask = 0.0f,
    };

    if (srt.shader_data.has_sculpt_mask) {
      data.mask = sculpt.mask[loop_index];
    }

    sculpt.data_buf[loop_index] = data;
  }
}

PipelineCompute edge_fac(edge_fac_main);
PipelineCompute edituv_stretch_angle(edituv_stretch_angle_main);
PipelineCompute edituv_stretch_area(edituv_stretch_area_main);
PipelineCompute normals_accumulate(normals_accumulate_main);
PipelineCompute loop_normals(loop_normals_main);
PipelineCompute paint_overlay_flag(paint_overlay_flag_main);
PipelineCompute sculpt_data(sculpt_data_main);

}
##";

/// Host-side descriptor bundling the module's wiring metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShaderDescriptor {
    pub name: &'static str,
    pub stages: &'static str,
    pub includes: &'static [&'static str],
    pub bindings: &'static [Binding],
    pub entry_points: &'static [EntryPoint],
    pub source: &'static str,
}

/// Descriptor for this shader module.
pub fn descriptor() -> ShaderDescriptor {
    ShaderDescriptor {
        name: MODULE_NAME,
        stages: STAGES,
        includes: INCLUDES,
        bindings: BINDINGS,
        entry_points: ENTRY_POINTS,
        source: SHADER_SOURCE,
    }
}

/// Bindings of one kind, in declaration order.
pub fn bindings_of_kind(kind: BindingKind) -> Vec<&'static Binding> {
    BINDINGS.iter().filter(|b| b.kind == kind).collect()
}

/// Entry point with the given name, if this module declares it.
pub fn entry_point(name: &str) -> Option<&'static EntryPoint> {
    ENTRY_POINTS.iter().find(|e| e.name == name)
}

/// Value expression of a definition by name, if present.
pub fn definition(name: &str) -> Option<&'static str> {
    DEFINITIONS.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

/// Number of work-groups needed to cover `items` with groups of `group_size`.
/// Returns 0 for an empty range; a zero group size is treated as 1 so the
/// caller never divides by zero on a malformed dispatch.
pub fn work_groups(items: u32, group_size: u32) -> u32 {
    let group = group_size.max(1);
    items.div_ceil(group)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_and_descriptor_agree() {
        let d = descriptor();
        assert_eq!(d.name, MODULE_NAME);
        assert!(!d.source.is_empty());
        assert_eq!(d.bindings.len(), BINDINGS.len());
        assert_eq!(d.entry_points.len(), ENTRY_POINTS.len());
    }

    #[test]
    fn declared_names_appear_in_source() {
        for name in STRUCTS {
            assert!(SHADER_SOURCE.contains(name), "type {name} missing");
        }
        for entry in ENTRY_POINTS {
            assert!(SHADER_SOURCE.contains(entry.name));
            assert_eq!(entry_point(entry.name), Some(entry));
        }
    }

    #[test]
    fn binding_kinds_partition_all_bindings() {
        let total: usize = [
            BindingKind::Uniform,
            BindingKind::Storage,
            BindingKind::Sampler,
            BindingKind::PushConstant,
            BindingKind::CompilationConstant,
            BindingKind::SpecializationConstant,
        ]
        .iter()
        .map(|k| bindings_of_kind(*k).len())
        .sum();
        assert_eq!(total, BINDINGS.len());
    }

    #[test]
    fn work_group_math() {
        assert_eq!(work_groups(0, 64), 0);
        assert_eq!(work_groups(64, 64), 1);
        assert_eq!(work_groups(65, 64), 2);
        assert_eq!(work_groups(10, 0), 10);
    }
}
