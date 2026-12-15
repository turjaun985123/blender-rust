//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/subdiv_ibo_generate.bsl.hh`.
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
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/subdiv_ibo_generate.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 172;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "subdiv_ibo_generate";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "compute entry `lines_main` (local_size SUBDIV_GROUP_SIZE); compute entry `lines_loose_main` (local_size SUBDIV_GROUP_SIZE); compute entry `tris_main` (local_size SUBDIV_GROUP_SIZE)";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "subdiv_common.bsl.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[
    "LinesResources",
    "LinesLooseResources",
    "TriangleConstants",
    "TriangleResources",
];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "is_face_hidden",
    "lines_main",
    "lines_loose_main",
    "tris_main",
    "lines",
    "lines_loose",
    "tris_single_material",
    "tris_multiple_materials",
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
    Binding { kind: BindingKind::Storage, slot: "LINES_INPUT_EDGE_DRAW_FLAG_BUF_SLOT", access: "read", member: "input_edge_draw_flag" },
    Binding { kind: BindingKind::Storage, slot: "LINES_EXTRA_COARSE_FACE_DATA_BUF_SLOT", access: "read", member: "extra_coarse_face_data" },
    Binding { kind: BindingKind::Storage, slot: "LINES_OUTPUT_LINES_BUF_SLOT", access: "write", member: "output_lines" },
    Binding { kind: BindingKind::Storage, slot: "LINES_LINES_LOOSE_FLAGS", access: "read", member: "lines_loose_flags" },
    Binding { kind: BindingKind::Storage, slot: "LINES_OUTPUT_LINES_BUF_SLOT", access: "write", member: "output_lines" },
    Binding { kind: BindingKind::CompilationConstant, slot: "", access: "", member: "is_multi_material" },
    Binding { kind: BindingKind::Storage, slot: "TRIS_EXTRA_COARSE_FACE_DATA_BUF_SLOT", access: "read", member: "extra_coarse_face_data" },
    Binding { kind: BindingKind::Storage, slot: "TRIS_OUTPUT_TRIS_BUF_SLOT", access: "write", member: "output_tris" },
    Binding { kind: BindingKind::Storage, slot: "TRIS_FACE_MAT_OFFSET", access: "read", member: "face_mat_offset" },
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
    EntryPoint { stage: Stage::Compute, name: "lines_main", local_size: "SUBDIV_GROUP_SIZE" },
    EntryPoint { stage: Stage::Compute, name: "lines_loose_main", local_size: "SUBDIV_GROUP_SIZE" },
    EntryPoint { stage: Stage::Compute, name: "tris_main", local_size: "SUBDIV_GROUP_SIZE" },
];

/// The shader source, comments removed, ready for a backend compiler.
pub const SHADER_SOURCE: &str = r##"
#pragma once

#include "subdiv_common.bsl.hh"

namespace subdiv {

struct LinesResources {
  [[resource_table]] const SubdivResources srt;

  [[storage(LINES_INPUT_EDGE_DRAW_FLAG_BUF_SLOT, read)]] int (&input_edge_draw_flag)[];
  [[storage(LINES_EXTRA_COARSE_FACE_DATA_BUF_SLOT, read)]] uint (&extra_coarse_face_data)[];
  [[storage(LINES_OUTPUT_LINES_BUF_SLOT, write)]] uint (&output_lines)[];

  bool is_face_hidden(uint coarse_quad_index)
  {
    return (extra_coarse_face_data[coarse_quad_index] & srt.shader_data.coarse_face_hidden_mask) !=
           0;
  }
};

[[compute, local_size(SUBDIV_GROUP_SIZE)]]
void lines_main([[resource_table]] const SubdivResources &srt,
                [[resource_table]] const PolygonOffsetBase &poly_ofs,
                [[resource_table]] LinesResources &res,
                [[global_invocation_id]] const uint3 global_id,
                [[num_work_groups]] const uint3 num_work_groups)
{
  uint index = srt.get_global_invocation_index(global_id, num_work_groups);
  if (index >= srt.shader_data.total_dispatch_size) {
    return;
  }

  uint quad_index = index;
  
  uint start_loop_index = index * 4;
  
  uint start_line_index = index * 8;

  uint coarse_quad_index = poly_ofs.coarse_face_index_from_subdiv_quad_index(
      quad_index, uint(srt.shader_data.coarse_face_count));

  for (uint i = 0; i < 4; i++) {
    uint line_offset = start_line_index + i * 2u;
    uint vertex_index = start_loop_index + i;

    if ((srt.shader_data.use_hide && res.is_face_hidden(coarse_quad_index)) ||
        (res.input_edge_draw_flag[vertex_index] == 0))
    {
      res.output_lines[line_offset + 0] = 0xffffffff;
      res.output_lines[line_offset + 1] = 0xffffffff;
    }
    else {
      
      uint next_vertex_index = start_loop_index + (i + 1) % 4;

      res.output_lines[line_offset + 0] = vertex_index;
      res.output_lines[line_offset + 1] = next_vertex_index;
    }
  }
}

struct LinesLooseResources {
  [[storage(LINES_LINES_LOOSE_FLAGS, read)]] uint (&lines_loose_flags)[];
  [[storage(LINES_OUTPUT_LINES_BUF_SLOT, write)]] uint (&output_lines)[];
};

[[compute, local_size(SUBDIV_GROUP_SIZE)]]
void lines_loose_main([[resource_table]] const SubdivResources &srt,
                      [[resource_table]] LinesLooseResources &res,
                      [[global_invocation_id]] const uint3 global_id,
                      [[num_work_groups]] const uint3 num_work_groups)
{
  uint index = srt.get_global_invocation_index(global_id, num_work_groups);
  if (index >= srt.shader_data.total_dispatch_size) {
    return;
  }

  
  uint line_offset = srt.shader_data.edge_loose_offset + index * 2;
  uint loop_index = srt.shader_data.num_subdiv_loops + index * 2;

  if (res.lines_loose_flags[index] != 0) {
    
    res.output_lines[line_offset] = 0xffffffff;
    res.output_lines[line_offset + 1] = 0xffffffff;
  }
  else {
    res.output_lines[line_offset] = loop_index;
    res.output_lines[line_offset + 1] = loop_index + 1;
  }
}

struct TriangleConstants {
  [[compilation_constant]] const bool is_multi_material;
};

struct TriangleResources {
  [[resource_table]] TriangleConstants constants;
  [[resource_table]] const SubdivResources srt;

  [[storage(TRIS_EXTRA_COARSE_FACE_DATA_BUF_SLOT, read)]] uint (&extra_coarse_face_data)[];
  [[storage(TRIS_OUTPUT_TRIS_BUF_SLOT, write)]] uint (&output_tris)[];

  [[storage(TRIS_FACE_MAT_OFFSET, read), condition(is_multi_material)]] uint (&face_mat_offset)[];

  bool is_face_hidden(uint coarse_quad_index) const
  {
    return (extra_coarse_face_data[coarse_quad_index] & srt.shader_data.coarse_face_hidden_mask) !=
           0;
  }
};

[[compute, local_size(SUBDIV_GROUP_SIZE)]]
void tris_main([[resource_table]] const SubdivResources &srt,
               [[resource_table]] const PolygonOffsetBase &poly_ofs,
               [[resource_table]] TriangleResources &res,
               [[resource_table]] TriangleConstants &constants,
               [[global_invocation_id]] const uint3 global_id,
               [[num_work_groups]] const uint3 num_work_groups)
{
  uint quad_index = srt.get_global_invocation_index(global_id, num_work_groups);
  if (quad_index >= srt.shader_data.total_dispatch_size) {
    return;
  }

  uint loop_index = quad_index * 4;
  uint coarse_quad_index = poly_ofs.coarse_face_index_from_subdiv_quad_index(
      quad_index, uint(srt.shader_data.coarse_face_count));

  uint triangle_loop_index = quad_index * 6;

  if (constants.is_multi_material) [[static_branch]] {
    triangle_loop_index = (quad_index + res.face_mat_offset[coarse_quad_index]) * 6;
  }

  if (srt.shader_data.use_hide && res.is_face_hidden(coarse_quad_index)) {
    
    res.output_tris[triangle_loop_index + 0] = 0xFFFFFFFFu;
    res.output_tris[triangle_loop_index + 1] = 0xFFFFFFFFu;
    res.output_tris[triangle_loop_index + 2] = 0xFFFFFFFFu;
    res.output_tris[triangle_loop_index + 3] = 0xFFFFFFFFu;
    res.output_tris[triangle_loop_index + 4] = 0xFFFFFFFFu;
    res.output_tris[triangle_loop_index + 5] = 0xFFFFFFFFu;
  }
  else {
    res.output_tris[triangle_loop_index + 0] = loop_index + 0;
    res.output_tris[triangle_loop_index + 1] = loop_index + 1;
    res.output_tris[triangle_loop_index + 2] = loop_index + 2;
    res.output_tris[triangle_loop_index + 3] = loop_index + 0;
    res.output_tris[triangle_loop_index + 4] = loop_index + 2;
    res.output_tris[triangle_loop_index + 5] = loop_index + 3;
  }
}

PipelineCompute lines(lines_main);
PipelineCompute lines_loose(lines_loose_main);
PipelineCompute tris_single_material(tris_main, TriangleConstants{.is_multi_material = false});
PipelineCompute tris_multiple_materials(tris_main, TriangleConstants{.is_multi_material = true});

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
