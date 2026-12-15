//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/subdiv_attrib_interp.bsl.hh`.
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
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/subdiv_attrib_interp.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 299;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "subdiv_attrib_interp";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "compute entry `attribute_interp` (local_size SUBDIV_GROUP_SIZE)";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "subdiv_common.bsl.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[
    "ComponentType",
    "AttribInterp",
];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "get_vertex_count",
    "get_polygon_corner_index",
    "get_loop_start",
    "write",
    "attribute_interp",
    "custom_data_interp_4d_u16",
    "custom_data_interp_1d_i32",
    "custom_data_interp_2d_i32",
    "custom_data_interp_3d_i32",
    "custom_data_interp_4d_i32",
    "custom_data_interp_1d_f32",
    "custom_data_interp_2d_f32",
    "custom_data_interp_3d_f32",
    "custom_data_interp_4d_f32",
    "custom_data_interp_4d_i16_normalize",
    "custom_data_interp_4d_i10_normalize",
];
/// Preprocessor and constant definitions as `(name, value-expression)` pairs.
pub const DEFINITIONS: &[(&str, &str)] = &[
    ("base_index", "index * 2"),
    ("data_xy", "res.src_data[base_index + 0]"),
    ("data_zw", "res.src_data[base_index + 1]"),
    ("base_index", "index * Dim"),
    ("base_index", "dst_offset + index"),
    ("base_index", "dst_offset + index * 2"),
    ("quad_index", "srt.get_global_invocation_index(global_id, num_work_groups)"),
    ("start_loop_index", "quad_index * 4"),
    ("coarse_face", "poly_ofs.coarse_face_index_from_subdiv_quad_index(\n      quad_index, uint(srt.shader_data.coarse_face_count))"),
    ("loop_start", "res.get_loop_start(srt, coarse_face)"),
    ("number_of_vertices", "res.get_vertex_count(coarse_face)"),
];
/// Enumerator names declared by the shader, if any.
pub const ENUMERATORS: &[&str] = &[
    "I10",
    "U16",
    "I16",
    "I32",
    "F32",
];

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
    Binding { kind: BindingKind::Storage, slot: "CUSTOM_DATA_FACE_PTEX_OFFSET_BUF_SLOT", access: "read", member: "face_ptex_offset" },
    Binding { kind: BindingKind::Storage, slot: "CUSTOM_DATA_PATCH_COORDS_BUF_SLOT", access: "read", member: "patch_coords" },
    Binding { kind: BindingKind::Storage, slot: "CUSTOM_DATA_EXTRA_COARSE_FACE_DATA_BUF_SLOT", access: "read", member: "extra_coarse_face_data" },
    Binding { kind: BindingKind::Storage, slot: "CUSTOM_DATA_SOURCE_DATA_BUF_SLOT", access: "read", member: "src_data" },
    Binding { kind: BindingKind::Storage, slot: "CUSTOM_DATA_DESTINATION_DATA_BUF_SLOT", access: "write", member: "dst_data" },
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
    EntryPoint { stage: Stage::Compute, name: "attribute_interp", local_size: "SUBDIV_GROUP_SIZE" },
];

/// The shader source, comments removed, ready for a backend compiler.
pub const SHADER_SOURCE: &str = r##"
#pragma once

#include "subdiv_common.bsl.hh"

namespace subdiv {

enum ComponentType : int {
  I10,
  U16,
  I16,
  I32,
  F32,
};

struct AttribInterp {
  [[storage(CUSTOM_DATA_FACE_PTEX_OFFSET_BUF_SLOT, read)]] uint (&face_ptex_offset)[];
  [[storage(CUSTOM_DATA_PATCH_COORDS_BUF_SLOT, read)]] BlenderPatchCoord (&patch_coords)[];
  [[storage(CUSTOM_DATA_EXTRA_COARSE_FACE_DATA_BUF_SLOT, read)]] uint (&extra_coarse_face_data)[];

  [[storage(CUSTOM_DATA_SOURCE_DATA_BUF_SLOT, read)]] uint (&src_data)[];
  [[storage(CUSTOM_DATA_DESTINATION_DATA_BUF_SLOT, write)]] uint (&dst_data)[];

  uint get_vertex_count(uint coarse_face) const
  {
    uint number_of_patches = face_ptex_offset[coarse_face + 1] - face_ptex_offset[coarse_face];
    if (number_of_patches == 1) {
      
      return 4;
    }
    
    return number_of_patches;
  }

  uint get_polygon_corner_index(uint coarse_face, uint patch_index) const
  {
    uint patch_offset = face_ptex_offset[coarse_face];
    return patch_index - patch_offset;
  }

  uint get_loop_start([[resource_table]] const SubdivResources &srt, uint coarse_face) const
  {
    return extra_coarse_face_data[coarse_face] & srt.shader_data.coarse_face_loopstart_mask;
  }
};

template<typename T, int Dim, enum ComponentType Comp> T read(const AttribInterp &res, uint index)
{
  T value;
  if constexpr (Comp == I10) {
    const uint data = res.src_data[index];
    value = unpackSnorm3x10_1x2(data);
#ifdef GLSL_CPP_STUBS
    
    static_assert(Dim == 4);
#endif
  }
  else if constexpr (Comp == U16) {
    const uint base_index = index * 2;
    const uint data_xy = res.src_data[base_index + 0];
    const uint data_zw = res.src_data[base_index + 1];
    value = T(unpackUnorm2x16(data_xy), unpackUnorm2x16(data_zw));
#ifdef GLSL_CPP_STUBS
    
    static_assert(Dim == 4);
#endif
  }
  else if constexpr (Comp == I16) {
    const uint base_index = index * 2;
    const uint data_xy = res.src_data[base_index + 0];
    const uint data_zw = res.src_data[base_index + 1];
    value = T(unpackSnorm2x16(data_xy), unpackSnorm2x16(data_zw));
#ifdef GLSL_CPP_STUBS
    
    static_assert(Dim == 4);
#endif
  }
  else if constexpr (Comp == I32) {
    const uint base_index = index * Dim;
    if constexpr (Dim == 1) {
      value = float(int(res.src_data[base_index]));
    }
    else {
      for (int i = 0; i < Dim; i++) [[unroll]] {
        value[i] = float(int(res.src_data[base_index + i]));
      }
    }
  }
  else if constexpr (Comp == F32) {
    const uint base_index = index * Dim;
    if constexpr (Dim == 1) {
      value = uintBitsToFloat(res.src_data[base_index]);
    }
    else {
      for (int i = 0; i < Dim; i++) [[unroll]] {
        value[i] = uintBitsToFloat(res.src_data[base_index + uint(i)]);
      }
    }
  }
  return value;
}

template float4 read<float4, 4, U16>(const AttribInterp &, uint);
template float read<float, 1, I32>(const AttribInterp &, uint);
template float2 read<float2, 2, I32>(const AttribInterp &, uint);
template float3 read<float3, 3, I32>(const AttribInterp &, uint);
template float4 read<float4, 4, I32>(const AttribInterp &, uint);
template float read<float, 1, F32>(const AttribInterp &, uint);
template float2 read<float2, 2, F32>(const AttribInterp &, uint);
template float3 read<float3, 3, F32>(const AttribInterp &, uint);
template float4 read<float4, 4, F32>(const AttribInterp &, uint);
template float4 read<float4, 4, I10>(const AttribInterp &, uint);
template float4 read<float4, 4, I16>(const AttribInterp &, uint);

template<typename T, int Dim, enum ComponentType Comp>
void write(AttribInterp &res, uint dst_offset, uint index, const T value)
{
  if constexpr (Comp == I10) {
    const uint base_index = dst_offset + index;
    res.dst_data[base_index] = packSnorm3x10_1x2(value);
#ifdef GLSL_CPP_STUBS
    
    static_assert(Dim == 4);
#endif
  }
  else if constexpr (Comp == U16) {
    const uint base_index = dst_offset + index * 2;
    res.dst_data[base_index + 0] = packUnorm2x16(value.xy);
    res.dst_data[base_index + 1] = packUnorm2x16(value.zw);
#ifdef GLSL_CPP_STUBS
    
    static_assert(Dim == 4);
#endif
  }
  else if constexpr (Comp == I16) {
    const uint base_index = dst_offset + index * 2;
    res.dst_data[base_index + 0] = packSnorm2x16(value.xy);
    res.dst_data[base_index + 1] = packSnorm2x16(value.zw);
#ifdef GLSL_CPP_STUBS
    
    static_assert(Dim == 4);
#endif
  }
  else if constexpr (Comp == I32) {
    uint base_index = dst_offset + index * Dim;
    if constexpr (Dim == 1) {
      res.dst_data[base_index] = uint(int(round(value)));
    }
    else {
      for (int i = 0; i < Dim; i++) {
        res.dst_data[base_index + i] = uint(int(round(value[i])));
      }
    }
  }
  else if constexpr (Comp == F32) {
    uint base_index = dst_offset + index * Dim;
    if constexpr (Dim == 1) {
      res.dst_data[base_index] = floatBitsToUint(value);
    }
    else {
      for (uint i = 0; i < Dim; i++) {
        res.dst_data[base_index + i] = floatBitsToUint(value[i]);
      }
    }
  }
}

template void write<float4, 4, U16>(AttribInterp &, uint, uint, float4);
template void write<float, 1, I32>(AttribInterp &, uint, uint, float);
template void write<float2, 2, I32>(AttribInterp &, uint, uint, float2);
template void write<float3, 3, I32>(AttribInterp &, uint, uint, float3);
template void write<float4, 4, I32>(AttribInterp &, uint, uint, float4);
template void write<float, 1, F32>(AttribInterp &, uint, uint, float);
template void write<float2, 2, F32>(AttribInterp &, uint, uint, float2);
template void write<float3, 3, F32>(AttribInterp &, uint, uint, float3);
template void write<float4, 4, F32>(AttribInterp &, uint, uint, float4);
template void write<float4, 4, I10>(AttribInterp &, uint, uint, float4);
template void write<float4, 4, I16>(AttribInterp &, uint, uint, float4);

template<typename T, int Dim, enum ComponentType Comp, bool Normalize>
[[compute, local_size(SUBDIV_GROUP_SIZE)]] void attribute_interp(
    [[resource_table]] const SubdivResources &srt,
    [[resource_table]] const PolygonOffsetBase &poly_ofs,
    [[resource_table]] AttribInterp &res,
    [[global_invocation_id]] const uint3 global_id,
    [[num_work_groups]] const uint3 num_work_groups)
{
  
  const uint quad_index = srt.get_global_invocation_index(global_id, num_work_groups);
  if (quad_index >= srt.shader_data.total_dispatch_size) {
    return;
  }

  const uint start_loop_index = quad_index * 4;

  
  const uint coarse_face = poly_ofs.coarse_face_index_from_subdiv_quad_index(
      quad_index, uint(srt.shader_data.coarse_face_count));
  const uint loop_start = res.get_loop_start(srt, coarse_face);

  
  T v0 = T(0.0f), v1 = T(0.0f), v2 = T(0.0f), v3 = T(0.0f);

  const uint number_of_vertices = res.get_vertex_count(coarse_face);
  if (number_of_vertices == 4) {
    
    v0 = read<T, Dim, Comp>(res, loop_start + 0);
    v1 = read<T, Dim, Comp>(res, loop_start + 1);
    v2 = read<T, Dim, Comp>(res, loop_start + 2);
    v3 = read<T, Dim, Comp>(res, loop_start + 3);
  }
  else {
    
    uint loop_end = loop_start + number_of_vertices;
    T center_value = T(0);

    float weight = 1.0f / float(number_of_vertices);

    for (uint l = loop_start; l < loop_end; l++) {
      center_value += read<T, Dim, Comp>(res, l) * weight;
    }

    
    uint patch_index = uint(res.patch_coords[start_loop_index].patch_index);
    uint current_coarse_corner = res.get_polygon_corner_index(coarse_face, patch_index);
    uint next_coarse_corner = (current_coarse_corner + 1) % number_of_vertices;
    uint prev_coarse_corner = (current_coarse_corner + number_of_vertices - 1) %
                              number_of_vertices;

    v0 = read<T, Dim, Comp>(res, loop_start + current_coarse_corner);
    v1 = read<T, Dim, Comp>(res, loop_start + next_coarse_corner);
    v3 = read<T, Dim, Comp>(res, loop_start + prev_coarse_corner);
    
    v1 = (v0 + v1) * 0.5f;
    v3 = (v0 + v3) * 0.5f;
    
    v2 = center_value;
  }

  
  for (uint loop_index = start_loop_index; loop_index < start_loop_index + 4; loop_index++) {
    BlenderPatchCoord co = res.patch_coords[loop_index];
    float2 uv = decode_uv(co.encoded_uv);
    
    T e = mix(v0, v1, uv.x);
    T f = mix(v3, v2, uv.x);
    T result = mix(e, f, uv.y);

    if constexpr (Normalize) {
      result.xyz = normalize(result.xyz);
    }

    write<T, Dim, Comp>(res, srt.shader_data.dst_offset, loop_index, result);
  }
}

template void attribute_interp<float4, 4, U16, false>(const SubdivResources &, const PolygonOffsetBase &, AttribInterp &, const uint3, const uint3);
template void attribute_interp<float,  1, I32, false>(const SubdivResources &, const PolygonOffsetBase &, AttribInterp &, const uint3, const uint3);
template void attribute_interp<float2, 2, I32, false>(const SubdivResources &, const PolygonOffsetBase &, AttribInterp &, const uint3, const uint3);
template void attribute_interp<float3, 3, I32, false>(const SubdivResources &, const PolygonOffsetBase &, AttribInterp &, const uint3, const uint3);
template void attribute_interp<float4, 4, I32, false>(const SubdivResources &, const PolygonOffsetBase &, AttribInterp &, const uint3, const uint3);
template void attribute_interp<float,  1, F32, false>(const SubdivResources &, const PolygonOffsetBase &, AttribInterp &, const uint3, const uint3);
template void attribute_interp<float2, 2, F32, false>(const SubdivResources &, const PolygonOffsetBase &, AttribInterp &, const uint3, const uint3);
template void attribute_interp<float3, 3, F32, false>(const SubdivResources &, const PolygonOffsetBase &, AttribInterp &, const uint3, const uint3);
template void attribute_interp<float4, 4, F32, false>(const SubdivResources &, const PolygonOffsetBase &, AttribInterp &, const uint3, const uint3);
template void attribute_interp<float4, 4, I16, true>(const SubdivResources &, const PolygonOffsetBase &, AttribInterp &, const uint3, const uint3);
template void attribute_interp<float4, 4, I10, true>(const SubdivResources &, const PolygonOffsetBase &, AttribInterp &, const uint3, const uint3);

PipelineCompute custom_data_interp_4d_u16(attribute_interp<float4, 4, U16, false>);
PipelineCompute custom_data_interp_1d_i32(attribute_interp<float, 1, I32, false>);
PipelineCompute custom_data_interp_2d_i32(attribute_interp<float2, 2, I32, false>);
PipelineCompute custom_data_interp_3d_i32(attribute_interp<float3, 3, I32, false>);
PipelineCompute custom_data_interp_4d_i32(attribute_interp<float4, 4, I32, false>);
PipelineCompute custom_data_interp_1d_f32(attribute_interp<float, 1, F32, false>);
PipelineCompute custom_data_interp_2d_f32(attribute_interp<float2, 2, F32, false>);
PipelineCompute custom_data_interp_3d_f32(attribute_interp<float3, 3, F32, false>);
PipelineCompute custom_data_interp_4d_f32(attribute_interp<float4, 4, F32, false>);
PipelineCompute custom_data_interp_4d_i16_normalize(attribute_interp<float4, 4, I16, true>);
PipelineCompute custom_data_interp_4d_i10_normalize(attribute_interp<float4, 4, I10, true>);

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
