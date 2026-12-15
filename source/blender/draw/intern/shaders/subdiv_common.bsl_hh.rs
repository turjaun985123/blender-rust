//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/subdiv_common.bsl.hh`.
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
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/subdiv_common.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 79;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "subdiv_common";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "library module: no entry point, included by other shaders";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "draw_subdiv_shader_shared.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[
    "SubdivResources",
    "PolygonOffsetBase",
];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "decode_uv",
    "is_set",
    "is_leaf",
    "get_index",
    "get_global_invocation_index",
    "coarse_face_index_from_subdiv_quad_index",
];
/// Preprocessor and constant definitions as `(name, value-expression)` pairs.
pub const DEFINITIONS: &[(&str, &str)] = &[
    ("ORIGINDEX_NONE", "-1"),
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
    Binding { kind: BindingKind::Uniform, slot: "SHADER_DATA_BUF_SLOT", access: "", member: "shader_data" },
    Binding { kind: BindingKind::Storage, slot: "SUBDIV_FACE_OFFSET_BUF_SLOT", access: "read", member: "subdiv_face_offset" },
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
pub const ENTRY_POINTS: &[EntryPoint] = &[];

/// The shader source, comments removed, ready for a backend compiler.
pub const SHADER_SOURCE: &str = r##"
#pragma once

#include "draw_subdiv_shader_shared.hh"

float2 decode_uv(uint encoded_uv)
{
  float u = float((encoded_uv >> 16) & 0xFFFFu) / 65535.0f;
  float v = float(encoded_uv & 0xFFFFu) / 65535.0f;
  return float2(u, v);
}

bool is_set(uint i)
{
  
  return (i & 0x1u) != 0;
}

bool is_leaf(uint i)
{
  
  return (i & 0x2u) != 0;
}

uint get_index(uint i)
{
  
  return (i >> 2) & 0x3FFFFFFFu;
}

#define ORIGINDEX_NONE -1

struct SubdivResources {
  [[uniform(SHADER_DATA_BUF_SLOT)]] const DRWSubdivUboStorage shader_data;

  uint get_global_invocation_index(const uint3 global_id, const uint3 num_work_groups) const
  {
    uint invocations_per_row = SUBDIV_GROUP_SIZE * num_work_groups.x;
    return global_id.x + global_id.y * invocations_per_row;
  }
};

struct PolygonOffsetBase {
  [[storage(SUBDIV_FACE_OFFSET_BUF_SLOT, read)]] uint (&subdiv_face_offset)[];

  
  uint coarse_face_index_from_subdiv_quad_index(uint subdiv_quad_index,
                                                uint coarse_face_count) const
  {
    uint first = 0;
    uint last = coarse_face_count;

    while (first != last) {
      uint middle = (first + last) / 2;

      if (subdiv_face_offset[middle] < subdiv_quad_index) {
        first = middle + 1;
      }
      else {
        last = middle;
      }
    }

    if (first < coarse_face_count && subdiv_face_offset[first] == subdiv_quad_index) {
      return first;
    }

    return first - 1;
  }
};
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
