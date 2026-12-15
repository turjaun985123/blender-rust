//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/subdiv_patch_evaluation.bsl.hh`.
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
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/subdiv_patch_evaluation.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 533;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "subdiv_patch_evaluation";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "compute entry `patch_eval_fvar` (local_size SUBDIV_GROUP_SIZE); compute entry `patch_eval_fdots` (local_size SUBDIV_GROUP_SIZE); compute entry `patch_eval_verts` (local_size SUBDIV_GROUP_SIZE)";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "draw_attribute_shader_shared.hh",
    "gpu_shader_compat.hh",
    "draw_subdiv_shader_shared.hh",
    "osd_patch_defines.glsl",
    "osd_patch_basis.glsl",
    "draw_subdiv_defines.hh",
    "subdiv_common.bsl.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[
    "PatchEvalConsts",
    "PatchEval",
    "FvarEval",
    "FdotsConsts",
    "FdotsEval",
    "VertsEval",
];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "bogus_patch_handle",
    "transformUVToQuadQuadrant",
    "transformUVToTriQuadrant",
    "bogus_patch_coord",
    "read_vec2",
    "read_vec3",
    "read_vec3_extra",
    "GetPatchArray",
    "GetPatchParam",
    "find_patch",
    "GetPatchCoord",
    "evaluate_patches_limits",
    "evaluate_patches_limits_extra",
    "patch_eval_fvar",
    "is_face_selected",
    "is_face_active",
    "is_face_hidden",
    "get_face_flag",
    "patch_eval_fdots",
    "patch_eval_verts",
    "patch_evaluation_fvar",
    "patch_evaluation_fdots",
    "patch_evaluation_fdots_normals",
    "patch_evaluation_verts",
    "patch_evaluation_verts_orcos",
];
/// Preprocessor and constant definitions as `(name, value-expression)` pairs.
pub const DEFINITIONS: &[(&str, &str)] = &[];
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
    Binding { kind: BindingKind::CompilationConstant, slot: "", access: "", member: "do_orcos" },
    Binding { kind: BindingKind::CompilationConstant, slot: "", access: "", member: "use_1st_derivatives" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_SOURCE_VERTEX_BUFFER_BUF_SLOT", access: "read", member: "srcVertexBuffer" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_INPUT_PATCH_HANDLES_BUF_SLOT", access: "read", member: "input_patch_handles" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_QUAD_NODES_BUF_SLOT", access: "read", member: "quad_nodes" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_PATCH_COORDS_BUF_SLOT", access: "read", member: "patch_coords" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_PATCH_ARRAY_BUFFER_BUF_SLOT", access: "read", member: "patchArrayBuffer" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_PATCH_INDEX_BUFFER_BUF_SLOT", access: "read", member: "patchIndexBuffer" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_PATCH_PARAM_BUFFER_BUF_SLOT", access: "read", member: "patchParamBuffer" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_SOURCE_EXTRA_VERTEX_BUFFER_BUF_SLOT", access: "read", member: "srcExtraVertexBuffer" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_OUTPUT_FVAR_BUF_SLOT", access: "write", member: "fvar_buf" },
    Binding { kind: BindingKind::CompilationConstant, slot: "", access: "", member: "do_normals" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_EXTRA_COARSE_FACE_DATA_BUF_SLOT", access: "read", member: "extra_coarse_face_data" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_OUTPUT_FDOTS_VERTEX_BUFFER_BUF_SLOT", access: "write", member: "verts_buf" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_OUTPUT_INDICES_BUF_SLOT", access: "write", member: "indices_buf" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_OUTPUT_NORMALS_BUF_SLOT", access: "write", member: "nors_buf" },
    Binding { kind: BindingKind::PushConstant, slot: "", access: "", member: "use_hq" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_OUTPUT_POS_BUF_SLOT", access: "write", member: "pos_buf" },
    Binding { kind: BindingKind::Storage, slot: "PATCH_EVALUATION_OUTPUT_ORCOS_BUF_SLOT", access: "write", member: "orco_buf" },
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
    EntryPoint { stage: Stage::Compute, name: "patch_eval_fvar", local_size: "SUBDIV_GROUP_SIZE" },
    EntryPoint { stage: Stage::Compute, name: "patch_eval_fdots", local_size: "SUBDIV_GROUP_SIZE" },
    EntryPoint { stage: Stage::Compute, name: "patch_eval_verts", local_size: "SUBDIV_GROUP_SIZE" },
];

/// The shader source, comments removed, ready for a backend compiler.
pub const SHADER_SOURCE: &str = r##"
#pragma once

#include "draw_attribute_shader_shared.hh"
#include "gpu_shader_compat.hh"

#include "draw_subdiv_shader_shared.hh"

#include "osd_patch_defines.glsl" 

#include "osd_patch_basis.glsl"

#include "draw_subdiv_defines.hh"
#include "subdiv_common.bsl.hh"

namespace subdiv {

PatchHandle bogus_patch_handle()
{
  PatchHandle ret;
  ret.array_index = -1;
  ret.vertex_index = -1;
  ret.patch_index = -1;
  return ret;
}

int transformUVToQuadQuadrant(float median, float &u, float &v)
{
  int uHalf = (u >= median) ? 1 : 0;
  if (uHalf != 0) {
    u -= median;
  }
  int vHalf = (v >= median) ? 1 : 0;
  if (vHalf != 0) {
    v -= median;
  }
  return (vHalf << 1) | uHalf;
}

int transformUVToTriQuadrant(float median, float &u, float &v, bool &rotated)
{

  if (!rotated) {
    if (u >= median) {
      u -= median;
      return 1;
    }
    if (v >= median) {
      v -= median;
      return 2;
    }
    if ((u + v) >= median) {
      rotated = true;
      return 3;
    }
    return 0;
  }
  else {
    if (u < median) {
      v -= median;
      return 1;
    }
    if (v < median) {
      u -= median;
      return 2;
    }
    u -= median;
    v -= median;
    if ((u + v) < median) {
      rotated = false;
      return 3;
    }
    return 0;
  }
}

OsdPatchCoord bogus_patch_coord(int face_index, float u, float v)
{
  OsdPatchCoord coord;
  coord.arrayIndex = 0;
  coord.patchIndex = face_index;
  coord.vertIndex = 0;
  coord.s = u;
  coord.t = v;
  return coord;
}

struct PatchEvalConsts {
  [[compilation_constant]] bool do_orcos;
  
  [[compilation_constant]] bool use_1st_derivatives;
};

struct PatchEval {
  [[resource_table]] PatchEvalConsts consts;
  [[resource_table]] SubdivResources srt;

  [[storage(PATCH_EVALUATION_SOURCE_VERTEX_BUFFER_BUF_SLOT,
            read)]] const float (&srcVertexBuffer)[];

  [[storage(PATCH_EVALUATION_INPUT_PATCH_HANDLES_BUF_SLOT,
            read)]] const PatchHandle (&input_patch_handles)[];

  [[storage(PATCH_EVALUATION_QUAD_NODES_BUF_SLOT, read)]] const QuadNode (&quad_nodes)[];

  [[storage(PATCH_EVALUATION_PATCH_COORDS_BUF_SLOT,
            read)]] const BlenderPatchCoord (&patch_coords)[];
  [[storage(PATCH_EVALUATION_PATCH_ARRAY_BUFFER_BUF_SLOT,
            read)]] const OsdPatchArray (&patchArrayBuffer)[];
  [[storage(PATCH_EVALUATION_PATCH_INDEX_BUFFER_BUF_SLOT, read)]] const int (&patchIndexBuffer)[];
  [[storage(PATCH_EVALUATION_PATCH_PARAM_BUFFER_BUF_SLOT,
            read)]] const OsdPatchParam (&patchParamBuffer)[];

  [[storage(PATCH_EVALUATION_SOURCE_EXTRA_VERTEX_BUFFER_BUF_SLOT,
            read)]] [[condition(do_orcos)]] const float (&srcExtraVertexBuffer)[];

  float2 read_vec2(int index) const
  {
    float2 result;
    result.x = srcVertexBuffer[index * 2];
    result.y = srcVertexBuffer[index * 2 + 1];
    return result;
  }

  float3 read_vec3(int index) const
  {
    float3 result;
    result.x = srcVertexBuffer[index * 3];
    result.y = srcVertexBuffer[index * 3 + 1];
    result.z = srcVertexBuffer[index * 3 + 2];
    return result;
  }

  float3 read_vec3_extra(int index) const
  {
    float3 result = float3(0);
    if (consts.do_orcos) [[static_branch]] {
      result.x = srcExtraVertexBuffer[index * 3];
      result.y = srcExtraVertexBuffer[index * 3 + 1];
      result.z = srcExtraVertexBuffer[index * 3 + 2];
    }
    return result;
  }

  OsdPatchArray GetPatchArray(int arrayIndex) const
  {
    return patchArrayBuffer[arrayIndex];
  }

  OsdPatchParam GetPatchParam(int patchIndex) const
  {
    return patchParamBuffer[patchIndex];
  }

  PatchHandle find_patch(int face_index, float u, float v) const
  {
    if (face_index < srt.shader_data.min_patch_face || face_index > srt.shader_data.max_patch_face)
    {
      return bogus_patch_handle();
    }

    QuadNode node = quad_nodes[face_index - srt.shader_data.min_patch_face];

    if (!is_set(node.child[0])) {
      return bogus_patch_handle();
    }

    float median = 0.5f;
    bool tri_rotated = false;

    for (int depth = 0; depth <= srt.shader_data.max_depth; ++depth, median *= 0.5f) {
      int quadrant = srt.shader_data.patches_are_triangular ?
                         transformUVToTriQuadrant(median, u, v, tri_rotated) :
                         transformUVToQuadQuadrant(median, u, v);

      if (is_leaf(node.child[quadrant])) {
        return input_patch_handles[get_index(node.child[quadrant])];
      }

      node = quad_nodes[get_index(node.child[quadrant])];
    }
    return bogus_patch_handle();
  }

  OsdPatchCoord GetPatchCoord(int face_index, float u, float v) const
  {
    PatchHandle patch_handle = find_patch(face_index, u, v);

    if (patch_handle.array_index == -1) {
      return bogus_patch_coord(face_index, u, v);
    }

    OsdPatchCoord coord;
    coord.arrayIndex = patch_handle.array_index;
    coord.patchIndex = patch_handle.patch_index;
    coord.vertIndex = patch_handle.vertex_index;
    coord.s = u;
    coord.t = v;
    return coord;
  }

  

  void evaluate_patches_limits(int patch_index, float u, float v, float2 &dst) const
  {
    OsdPatchCoord coord = GetPatchCoord(patch_index, u, v);
    OsdPatchArray array = GetPatchArray(coord.arrayIndex);
    OsdPatchParam param = GetPatchParam(coord.patchIndex);

    int patchType = OsdPatchParamIsRegular(param) ? array.regDesc : array.desc;

    float wP[20], wDu[20], wDv[20], wDuu[20], wDuv[20], wDvv[20];
    int nPoints = OsdEvaluatePatchBasis(
        patchType, param, coord.s, coord.t, wP, wDu, wDv, wDuu, wDuv, wDvv);

    int indexBase = array.indexBase + array.stride * (coord.patchIndex - array.primitiveIdBase);

    for (int cv = 0; cv < nPoints; ++cv) {
      int index = patchIndexBuffer[indexBase + cv];
      float2 src_fvar = read_vec2(srt.shader_data.src_offset + index);
      dst += src_fvar * wP[cv];
    }
  }

  void evaluate_patches_limits(
      int patch_index, float u, float v, float3 &dst, float3 &du, float3 &dv) const
  {
    OsdPatchCoord coord = GetPatchCoord(patch_index, u, v);
    OsdPatchArray array = GetPatchArray(coord.arrayIndex);
    OsdPatchParam param = GetPatchParam(coord.patchIndex);

    int patchType = OsdPatchParamIsRegular(param) ? array.regDesc : array.desc;

    float wP[20], wDu[20], wDv[20], wDuu[20], wDuv[20], wDvv[20];
    int nPoints = OsdEvaluatePatchBasis(
        patchType, param, coord.s, coord.t, wP, wDu, wDv, wDuu, wDuv, wDvv);

    int indexBase = array.indexBase + array.stride * (coord.patchIndex - array.primitiveIdBase);

    for (int cv = 0; cv < nPoints; ++cv) {
      int index = patchIndexBuffer[indexBase + cv];
      float3 src_vertex = read_vec3(index);

      dst += src_vertex * wP[cv];
      du += src_vertex * wDu[cv];
      dv += src_vertex * wDv[cv];
    }
  }

  
  void evaluate_patches_limits_extra(int patch_index, float u, float v, float3 &dst) const
  {
    if (consts.do_orcos) [[static_branch]] {
      OsdPatchCoord coord = GetPatchCoord(patch_index, u, v);
      OsdPatchArray array = GetPatchArray(coord.arrayIndex);
      OsdPatchParam param = GetPatchParam(coord.patchIndex);

      int patchType = OsdPatchParamIsRegular(param) ? array.regDesc : array.desc;

      float wP[20], wDu[20], wDv[20], wDuu[20], wDuv[20], wDvv[20];
      int nPoints = OsdEvaluatePatchBasis(
          patchType, param, coord.s, coord.t, wP, wDu, wDv, wDuu, wDuv, wDvv);

      int indexBase = array.indexBase + array.stride * (coord.patchIndex - array.primitiveIdBase);

      for (int cv = 0; cv < nPoints; ++cv) {
        int index = patchIndexBuffer[indexBase + cv];
        float3 src_vertex = read_vec3_extra(index);

        dst += src_vertex * wP[cv];
      }
    }
  }
};

struct FvarEval {
  [[storage(PATCH_EVALUATION_OUTPUT_FVAR_BUF_SLOT, write)]] packed_float2 (&fvar_buf)[];
};

[[compute, local_size(SUBDIV_GROUP_SIZE)]]
void patch_eval_fvar([[resource_table]] const SubdivResources &srt,
                     [[resource_table]] const PatchEval &eval,
                     [[resource_table]] FvarEval &res,
                     [[global_invocation_id]] const uint3 global_id,
                     [[num_work_groups]] const uint3 num_work_groups)
{
  
  uint quad_index = srt.get_global_invocation_index(global_id, num_work_groups);
  if (quad_index >= srt.shader_data.total_dispatch_size) {
    return;
  }

  uint start_loop_index = quad_index * 4;

  for (uint loop_index = start_loop_index; loop_index < start_loop_index + 4; loop_index++) {
    float2 fvar = float2(0.0f);

    BlenderPatchCoord patch_co = eval.patch_coords[loop_index];
    float2 uv = decode_uv(patch_co.encoded_uv);

    eval.evaluate_patches_limits(patch_co.patch_index, uv.x, uv.y, fvar);
    res.fvar_buf[srt.shader_data.dst_offset + loop_index] = fvar;
  }
}

struct FdotsConsts {
  [[compilation_constant]] bool do_normals;
};

struct FdotsEval {
  [[resource_table]] FdotsConsts consts;
  [[resource_table]] SubdivResources srt;

  [[storage(PATCH_EVALUATION_EXTRA_COARSE_FACE_DATA_BUF_SLOT,
            read)]] const uint (&extra_coarse_face_data)[];

  [[storage(PATCH_EVALUATION_OUTPUT_FDOTS_VERTEX_BUFFER_BUF_SLOT,
            write)]] StoredFloat3 (&verts_buf)[];
  [[storage(PATCH_EVALUATION_OUTPUT_INDICES_BUF_SLOT, write)]] uint (&indices_buf)[];

  [[storage(PATCH_EVALUATION_OUTPUT_NORMALS_BUF_SLOT,
            write)]] [[condition(do_normals)]] uint (&nors_buf)[];

  [[push_constant]] [[condition(do_normals)]] const bool use_hq;

  bool is_face_selected(uint coarse_quad_index)
  {
    return (extra_coarse_face_data[coarse_quad_index] & srt.shader_data.coarse_face_select_mask) !=
           0;
  }

  bool is_face_active(uint coarse_quad_index)
  {
    return (extra_coarse_face_data[coarse_quad_index] & srt.shader_data.coarse_face_active_mask) !=
           0;
  }

  bool is_face_hidden(uint coarse_quad_index)
  {
    return (extra_coarse_face_data[coarse_quad_index] & srt.shader_data.coarse_face_hidden_mask) !=
           0;
  }

  float get_face_flag(uint coarse_quad_index)
  {
    if (is_face_active(coarse_quad_index)) {
      return -1.0f;
    }

    if (is_face_selected(coarse_quad_index)) {
      return 1.0f;
    }

    return 0.0f;
  }
};

[[compute, local_size(SUBDIV_GROUP_SIZE)]]
void patch_eval_fdots([[resource_table]] const SubdivResources &srt,
                      [[resource_table]] const PatchEval &eval,
                      [[resource_table]] FdotsEval &res,
                      [[global_invocation_id]] const uint3 global_id,
                      [[num_work_groups]] const uint3 num_work_groups)
{
  
  uint coarse_quad_index = srt.get_global_invocation_index(global_id, num_work_groups);
  if (coarse_quad_index >= srt.shader_data.total_dispatch_size) {
    return;
  }

  BlenderPatchCoord patch_co = eval.patch_coords[coarse_quad_index];
  float2 uv = decode_uv(patch_co.encoded_uv);

  float3 pos = float3(0.0f);
  float3 du = float3(0.0f);
  float3 dv = float3(0.0f);
  eval.evaluate_patches_limits(patch_co.patch_index, uv.x, uv.y, pos, du, dv);
  float3 nor = normalize(cross(du, dv));

  StoredFloat3 vert;
  vert.x = pos.x;
  vert.y = pos.y;
  vert.z = pos.z;

  res.verts_buf[coarse_quad_index] = vert;
  if (res.consts.do_normals) [[static_branch]] {
    float4 data = float4(nor, res.get_face_flag(coarse_quad_index));
    if (res.use_hq) {
      res.nors_buf[coarse_quad_index * 2 + 0] = packSnorm2x16(data.xy);
      res.nors_buf[coarse_quad_index * 2 + 1] = packSnorm2x16(data.zw);
    }
    else {
      res.nors_buf[coarse_quad_index] = packSnorm3x10_1x2(data);
    }
  }

  if (srt.shader_data.use_hide && res.is_face_hidden(coarse_quad_index)) {
    res.indices_buf[coarse_quad_index] = 0xffffffff;
  }
  else {
    res.indices_buf[coarse_quad_index] = coarse_quad_index;
  }
}

struct VertsEval {
  [[resource_table]] PatchEvalConsts constants;

  [[storage(PATCH_EVALUATION_OUTPUT_POS_BUF_SLOT, write)]] Position (&pos_buf)[];
  [[storage(PATCH_EVALUATION_OUTPUT_ORCOS_BUF_SLOT,
            write)]] [[condition(do_orcos)]] float4 (&orco_buf)[];
};

[[compute, local_size(SUBDIV_GROUP_SIZE)]]
void patch_eval_verts([[resource_table]] const SubdivResources &srt,
                      [[resource_table]] const PatchEval &eval,
                      [[resource_table]] VertsEval &res,
                      [[global_invocation_id]] const uint3 global_id,
                      [[num_work_groups]] const uint3 num_work_groups)
{
  
  uint quad_index = srt.get_global_invocation_index(global_id, num_work_groups);
  if (quad_index >= srt.shader_data.total_dispatch_size) {
    return;
  }

  uint start_loop_index = quad_index * 4;

  for (uint loop_index = start_loop_index; loop_index < start_loop_index + 4; loop_index++) {
    float3 pos = float3(0.0f);
    float3 du = float3(0.0f);
    float3 dv = float3(0.0f);

    BlenderPatchCoord patch_co = eval.patch_coords[loop_index];
    float2 uv = decode_uv(patch_co.encoded_uv);

    eval.evaluate_patches_limits(patch_co.patch_index, uv.x, uv.y, pos, du, dv);

    Position position;
    position.x = pos.x;
    position.y = pos.y;
    position.z = pos.z;
    res.pos_buf[loop_index] = position;

    if (eval.consts.do_orcos) [[static_branch]] {
      pos = float3(0.0f);
      eval.evaluate_patches_limits_extra(patch_co.patch_index, uv.x, uv.y, pos);

      
      float4 orco_data = float4(pos, 0.0f);
      res.orco_buf[loop_index] = orco_data;
    }
  }
}

PipelineCompute patch_evaluation_fvar(patch_eval_fvar,
                                      PatchEvalConsts{
                                          .do_orcos = false,
                                          .use_1st_derivatives = true,
                                      });
PipelineCompute patch_evaluation_fdots(patch_eval_fdots,
                                       PatchEvalConsts{
                                           .do_orcos = false,
                                           .use_1st_derivatives = true,
                                       },
                                       FdotsConsts{
                                           .do_normals = false,
                                       });
PipelineCompute patch_evaluation_fdots_normals(patch_eval_fdots,
                                               PatchEvalConsts{
                                                   .do_orcos = false,
                                                   .use_1st_derivatives = true,
                                               },
                                               FdotsConsts{
                                                   .do_normals = true,
                                               });
PipelineCompute patch_evaluation_verts(patch_eval_verts,
                                       PatchEvalConsts{
                                           .do_orcos = false,
                                           .use_1st_derivatives = true,
                                       });
PipelineCompute patch_evaluation_verts_orcos(patch_eval_verts,
                                             PatchEvalConsts{
                                                 .do_orcos = true,
                                                 .use_1st_derivatives = true,
                                             });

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
