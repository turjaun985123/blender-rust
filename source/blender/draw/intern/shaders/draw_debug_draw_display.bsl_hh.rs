//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/draw_debug_draw_display.bsl.hh`.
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
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_debug_draw_display.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 106;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "draw_debug_draw_display";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "vertex entry `vert_main`; fragment entry `frag_main`";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "draw_debug_shared.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[
    "VertOut",
    "DebugDrawDisplay",
    "FragOut",
];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "pack_line_data",
    "vert_main",
    "frag_main",
    "draw_display",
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
    Binding { kind: BindingKind::Storage, slot: "DRW_DEBUG_DRAW_SLOT", access: "read", member: "in_debug_lines_buf" },
    Binding { kind: BindingKind::Storage, slot: "DRW_DEBUG_DRAW_FEEDBACK_SLOT", access: "read_write", member: "out_debug_lines_buf" },
    Binding { kind: BindingKind::PushConstant, slot: "", access: "", member: "persmat" },
    Binding { kind: BindingKind::PushConstant, slot: "", access: "", member: "size_viewport" },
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
    EntryPoint { stage: Stage::Vertex, name: "vert_main", local_size: "" },
    EntryPoint { stage: Stage::Fragment, name: "frag_main", local_size: "" },
];

/// The shader source, comments removed, ready for a backend compiler.
pub const SHADER_SOURCE: &str = r##"
#pragma once

#include "draw_debug_shared.hh"

float4 pack_line_data(float2 frag_co, float2 edge_start, float2 edge_pos)
{
  float2 edge = edge_start - edge_pos;
  float len = length(edge);
  if (len > 0.0f) {
    edge /= len;

    
    float2 perp = float2(-edge.y, edge.x);
    if (perp.y < 0.0f) {
      perp = -perp;
    }

    
    float sin_theta = perp.x;
    float dist = dot(perp, frag_co - edge_start);

    
    return float4(sin_theta * 0.5f + 0.5f, dist * 0.4f + 0.5f, 0.0f, 1.0f);
  }
  
  return float4(0.0f, 0.5f, 0.0f, 1.0f);
}

namespace draw::debug {

struct VertOut {
  [[no_perspective]] float2 edge_pos;
  [[flat]] float2 edge_start;
  [[flat]] float4 final_color;
};

struct DebugDrawDisplay {
  [[storage(DRW_DEBUG_DRAW_SLOT, read)]] DRWDebugVertPair (&in_debug_lines_buf)[];
  [[storage(DRW_DEBUG_DRAW_FEEDBACK_SLOT, read_write)]] DRWDebugVertPair (&out_debug_lines_buf)[];

  [[push_constant]] const float4x4 persmat;
  [[push_constant]] const float2 size_viewport;
};

[[vertex]]
void vert_main([[resource_table]] DebugDrawDisplay &srt,
               [[out]] VertOut &v_out,
               [[position]] float4 &out_pos,
               [[vertex_id]] const int vert_id)
{
  int line_id = (vert_id / 2);
  bool is_provoking_vertex = (vert_id & 1) == 0;
  
  DRWDebugVertPair vert = srt.in_debug_lines_buf[line_id + drw_debug_draw_offset];

  float3 pos = uintBitsToFloat((is_provoking_vertex) ?
                                   uint3(vert.pos1_x, vert.pos1_y, vert.pos1_z) :
                                   uint3(vert.pos2_x, vert.pos2_y, vert.pos2_z));
  float4 col = float4((uint4(vert.vert_color) >> uint4(0, 8, 16, 24)) & 0xFFu) / 255.0f;

  
  if (is_provoking_vertex && vert.lifetime > 1) {
    
    uint vertid = atomicAdd(srt.out_debug_lines_buf[0].pos1_x, 2u);
    if (vertid < DRW_DEBUG_DRAW_VERT_MAX) {
      uint out_line_id = vertid / 2u;
      vert.lifetime -= 1;
      srt.out_debug_lines_buf[out_line_id + drw_debug_draw_offset] = vert;
    }
  }

  v_out.final_color = col;
  out_pos = srt.persmat * float4(pos, 1.0f);

  v_out.edge_start = v_out.edge_pos = (0.5f * (out_pos.xy / out_pos.w) + 0.5f) * srt.size_viewport;
}

struct FragOut {
  [[frag_color(0)]] float4 color;
  [[frag_color(1)]] float4 line_data;
};

[[fragment]]
void frag_main([[in]] const VertOut &v_out,
               [[out]] FragOut &frag_out,
               [[frag_coord]] const float4 frag_co)
{
  frag_out.color = v_out.final_color;
  frag_out.line_data = pack_line_data(frag_co.xy, v_out.edge_start, v_out.edge_pos);
}

PipelineGraphic draw_display(vert_main, frag_main);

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
