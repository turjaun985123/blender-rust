//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/draw_mesh_to_corner.bsl.hh`.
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
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_mesh_to_corner.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 106;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "draw_mesh_to_corner";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "compute entry `gather_main` (local_size DRW_MESH_TO_CORNER_GROUP_SIZE); compute entry `scatter_faces_main` (local_size DRW_MESH_TO_CORNER_GROUP_SIZE)";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "draw_defines.hh",
    "draw_attribute_shader_shared.hh",
    "gpu_shader_compat.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "gather_main",
    "scatter_faces_main",
    "gather_4",
    "gather_8",
    "gather_12",
    "gather_16",
    "scatter_faces_4",
    "scatter_faces_8",
    "scatter_faces_12",
    "scatter_faces_16",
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
    Binding { kind: BindingKind::Storage, slot: "0", access: "read", member: "src" },
    Binding { kind: BindingKind::Storage, slot: "1", access: "read", member: "indices" },
    Binding { kind: BindingKind::Storage, slot: "2", access: "write", member: "dst" },
    Binding { kind: BindingKind::PushConstant, slot: "", access: "", member: "start" },
    Binding { kind: BindingKind::PushConstant, slot: "", access: "", member: "count" },
    Binding { kind: BindingKind::Storage, slot: "0", access: "read", member: "src" },
    Binding { kind: BindingKind::Storage, slot: "1", access: "read", member: "face_offsets" },
    Binding { kind: BindingKind::Storage, slot: "2", access: "write", member: "dst" },
    Binding { kind: BindingKind::PushConstant, slot: "", access: "", member: "start" },
    Binding { kind: BindingKind::PushConstant, slot: "", access: "", member: "count" },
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
    EntryPoint { stage: Stage::Compute, name: "gather_main", local_size: "DRW_MESH_TO_CORNER_GROUP_SIZE" },
    EntryPoint { stage: Stage::Compute, name: "scatter_faces_main", local_size: "DRW_MESH_TO_CORNER_GROUP_SIZE" },
];

/// The shader source, comments removed, ready for a backend compiler.
pub const SHADER_SOURCE: &str = r##"
#pragma once

#include "draw_defines.hh"

#include "draw_attribute_shader_shared.hh"
#include "gpu_shader_compat.hh"

namespace draw::mesh {

template<typename T> struct GatherResources {
  [[storage(0, read)]] const T (&src)[];
  
  [[storage(1, read)]] const int (&indices)[];
  [[storage(2, write)]] T (&dst)[];

  [[push_constant]] const int start;
  [[push_constant]] const int count;
};

template struct GatherResources<StoredUint>;
template struct GatherResources<StoredUint2>;
template struct GatherResources<StoredUint3>;
template struct GatherResources<StoredUint4>;

template<typename T>
[[compute, local_size(DRW_MESH_TO_CORNER_GROUP_SIZE)]]
void gather_main([[resource_table]] GatherResources<T> &srt,
                 [[global_invocation_id]] const uint3 global_id)
{
  if (global_id.x >= uint(srt.count)) {
    return;
  }
  const uint i = uint(srt.start) + global_id.x;
  srt.dst[i] = srt.src[srt.indices[i]];
}

template void gather_main<StoredUint>(GatherResources<StoredUint> &, const uint3);
template void gather_main<StoredUint2>(GatherResources<StoredUint2> &, const uint3);
template void gather_main<StoredUint3>(GatherResources<StoredUint3> &, const uint3);
template void gather_main<StoredUint4>(GatherResources<StoredUint4> &, const uint3);

template<typename T> struct ScatterFacesResources {
  [[storage(0, read)]] const T (&src)[];
  
  [[storage(1, read)]] const uint (&face_offsets)[];
  [[storage(2, write)]] T (&dst)[];

  [[push_constant]] const int start;
  [[push_constant]] const int count;
};

template struct ScatterFacesResources<StoredUint>;
template struct ScatterFacesResources<StoredUint2>;
template struct ScatterFacesResources<StoredUint3>;
template struct ScatterFacesResources<StoredUint4>;

template<typename T>
[[compute, local_size(DRW_MESH_TO_CORNER_GROUP_SIZE)]]
void scatter_faces_main([[resource_table]] ScatterFacesResources<T> &srt,
                        [[global_invocation_id]] const uint3 global_id)
{
  if (global_id.x >= uint(srt.count)) {
    return;
  }
  const uint face = uint(srt.start) + global_id.x;
  const T value = srt.src[face];
  for (uint corner = srt.face_offsets[face]; corner < srt.face_offsets[face + 1]; corner++) {
    srt.dst[corner] = value;
  }
}

template void scatter_faces_main<StoredUint>(ScatterFacesResources<StoredUint> &, const uint3);
template void scatter_faces_main<StoredUint2>(ScatterFacesResources<StoredUint2> &, const uint3);
template void scatter_faces_main<StoredUint3>(ScatterFacesResources<StoredUint3> &, const uint3);
template void scatter_faces_main<StoredUint4>(ScatterFacesResources<StoredUint4> &, const uint3);

PipelineCompute gather_4(gather_main<StoredUint>);
PipelineCompute gather_8(gather_main<StoredUint2>);
PipelineCompute gather_12(gather_main<StoredUint3>);
PipelineCompute gather_16(gather_main<StoredUint4>);
PipelineCompute scatter_faces_4(scatter_faces_main<StoredUint>);
PipelineCompute scatter_faces_8(scatter_faces_main<StoredUint2>);
PipelineCompute scatter_faces_12(scatter_faces_main<StoredUint3>);
PipelineCompute scatter_faces_16(scatter_faces_main<StoredUint4>);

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
