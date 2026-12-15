//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/draw_debug_draw.bsl.hh`.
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
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_debug_draw.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 250;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "draw_debug_draw";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "library module: no entry point, included by other shaders";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "draw_debug_shared.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[
    "DebugDraw",
];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "drw_debug_start_draw",
    "drw_debug_line",
    "drw_debug_quad",
    "drw_debug_point",
    "drw_debug_sphere",
    "drw_debug_matrix",
    "drw_debug_matrix_as_bbox",
];
/// Preprocessor and constant definitions as `(name, value-expression)` pairs.
pub const DEFINITIONS: &[(&str, &str)] = &[
    ("v_needed", "2"),
    ("v_needed", "8"),
    ("v_needed", "12 * 2"),
    ("circle_resolution", "16"),
    ("v_needed", "circle_resolution * 2 * 3"),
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
    Binding { kind: BindingKind::Storage, slot: "DRW_DEBUG_DRAW_SLOT", access: "read_write", member: "drw_debug_lines_buf" },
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

#include "draw_debug_shared.hh"

struct DebugDraw {
  [[storage(DRW_DEBUG_DRAW_SLOT, read_write)]] DRWDebugVertPair (&drw_debug_lines_buf)[];
};

bool drw_debug_draw_enable = true;
static constexpr float4 drw_debug_default_color = float4(1.0f, 0.0f, 0.0f, 1.0f);
static constexpr uint drw_debug_default_lifetime = 1u;
static constexpr uint drw_debug_persistent_lifetime = (~0u);

uint drw_debug_start_draw(uint v_needed)
{
  [[resource_table]] DebugDraw &srt = resource_table_get(DebugDraw);
  
  uint vertid = atomicAdd(srt.drw_debug_lines_buf[0].pos1_x, v_needed);
  return vertid;
}

void drw_debug_line(uint &vertid, float3 v1, float3 v2, uint v_color, uint lifetime)
{
  [[resource_table]] DebugDraw &srt = resource_table_get(DebugDraw);
  uint out_line_id = vertid / 2u;
  srt.drw_debug_lines_buf[out_line_id + drw_debug_draw_offset] = debug_line_make(
      floatBitsToUint(v1.x),
      floatBitsToUint(v1.y),
      floatBitsToUint(v1.z),
      floatBitsToUint(v2.x),
      floatBitsToUint(v2.y),
      floatBitsToUint(v2.z),
      v_color,
      lifetime);
  vertid += 2;
}

void drw_debug_line(float3 v1, float3 v2, float4 v_color, uint lifetime)
{
  if (!drw_debug_draw_enable) {
    return;
  }
  const uint v_needed = 2;
  uint vertid = drw_debug_start_draw(v_needed);
  if (vertid + v_needed < DRW_DEBUG_DRAW_VERT_MAX) {
    drw_debug_line(vertid, v1, v2, debug_color_pack(v_color), lifetime);
  }
}
void drw_debug_line(float3 v1, float3 v2, float4 v_color)
{
  drw_debug_line(v1, v2, v_color, drw_debug_default_lifetime);
}
void drw_debug_line(float3 v1, float3 v2)
{
  drw_debug_line(v1, v2, drw_debug_default_color);
}

void drw_debug_quad(float3 v1, float3 v2, float3 v3, float3 v4, float4 v_color, uint lifetime)
{
  if (!drw_debug_draw_enable) {
    return;
  }
  const uint v_needed = 8;
  uint vertid = drw_debug_start_draw(v_needed);
  if (vertid + v_needed < DRW_DEBUG_DRAW_VERT_MAX) {
    uint pcolor = debug_color_pack(v_color);
    drw_debug_line(vertid, v1, v2, pcolor, lifetime);
    drw_debug_line(vertid, v2, v3, pcolor, lifetime);
    drw_debug_line(vertid, v3, v4, pcolor, lifetime);
    drw_debug_line(vertid, v4, v1, pcolor, lifetime);
  }
}
void drw_debug_quad(float3 v1, float3 v2, float3 v3, float3 v4, float4 v_color)
{
  drw_debug_quad(v1, v2, v3, v4, v_color, drw_debug_default_lifetime);
}
void drw_debug_quad(float3 v1, float3 v2, float3 v3, float3 v4)
{
  drw_debug_quad(v1, v2, v3, v4, drw_debug_default_color);
}

void drw_debug_point(float3 p, float radius, float4 v_color, uint lifetime)
{
  if (!drw_debug_draw_enable) {
    return;
  }
  float3 c = float3(radius, -radius, 0);
  float3 v1 = p + c.xzz;
  float3 v2 = p + c.zxz;
  float3 v3 = p + c.yzz;
  float3 v4 = p + c.zyz;
  float3 v5 = p + c.zzx;
  float3 v6 = p + c.zzy;

  const uint v_needed = 12 * 2;
  uint vertid = drw_debug_start_draw(v_needed);
  if (vertid + v_needed < DRW_DEBUG_DRAW_VERT_MAX) {
    uint pcolor = debug_color_pack(v_color);
    drw_debug_line(vertid, v1, v2, pcolor, lifetime);
    drw_debug_line(vertid, v2, v3, pcolor, lifetime);
    drw_debug_line(vertid, v3, v4, pcolor, lifetime);
    drw_debug_line(vertid, v4, v1, pcolor, lifetime);
    drw_debug_line(vertid, v1, v5, pcolor, lifetime);
    drw_debug_line(vertid, v2, v5, pcolor, lifetime);
    drw_debug_line(vertid, v3, v5, pcolor, lifetime);
    drw_debug_line(vertid, v4, v5, pcolor, lifetime);
    drw_debug_line(vertid, v1, v6, pcolor, lifetime);
    drw_debug_line(vertid, v2, v6, pcolor, lifetime);
    drw_debug_line(vertid, v3, v6, pcolor, lifetime);
    drw_debug_line(vertid, v4, v6, pcolor, lifetime);
  }
}
void drw_debug_point(float3 p, float radius, float4 v_color)
{
  drw_debug_point(p, radius, v_color, drw_debug_default_lifetime);
}
void drw_debug_point(float3 p, float radius)
{
  drw_debug_point(p, radius, drw_debug_default_color);
}
void drw_debug_point(float3 p)
{
  drw_debug_point(p, 0.01f);
}

void drw_debug_sphere(float3 p, float radius, float4 v_color, uint lifetime)
{
  if (!drw_debug_draw_enable) {
    return;
  }
  const int circle_resolution = 16;
  const uint v_needed = circle_resolution * 2 * 3;
  uint vertid = drw_debug_start_draw(v_needed);
  if (vertid + v_needed < DRW_DEBUG_DRAW_VERT_MAX) {
    uint pcolor = debug_color_pack(v_color);
    for (int axis = 0; axis < 3; axis++) {
      for (int edge = 0; edge < circle_resolution; edge++) {
        float angle1 = (2.0f * 3.141592f) * float(edge + 0) / float(circle_resolution);
        float3 p1 = float3(cos(angle1), sin(angle1), 0.0f) * radius;
        p1 = float3(p1[(0 + axis) % 3], p1[(1 + axis) % 3], p1[(2 + axis) % 3]);

        float angle2 = (2.0f * 3.141592f) * float(edge + 1) / float(circle_resolution);
        float3 p2 = float3(cos(angle2), sin(angle2), 0.0f) * radius;
        p2 = float3(p2[(0 + axis) % 3], p2[(1 + axis) % 3], p2[(2 + axis) % 3]);

        drw_debug_line(vertid, p + p1, p + p2, pcolor, lifetime);
      }
    }
  }
}
void drw_debug_sphere(float3 p, float radius, float4 v_color)
{
  drw_debug_sphere(p, radius, v_color, drw_debug_default_lifetime);
}
void drw_debug_sphere(float3 p, float radius)
{
  drw_debug_sphere(p, radius, drw_debug_default_color);
}

void drw_debug_matrix(float4x4 mat, uint lifetime)
{
  float4 p[4] = {float4(0, 0, 0, 1), float4(1, 0, 0, 1), float4(0, 1, 0, 1), float4(0, 0, 1, 1)};
  for (int i = 0; i < 4; i++) {
    p[i] = mat * p[i];
    p[i].xyz /= p[i].w;
  }
  drw_debug_line(p[0].xyz, p[0].xyz, float4(1, 0, 0, 1), lifetime);
  drw_debug_line(p[0].xyz, p[1].xyz, float4(0, 1, 0, 1), lifetime);
  drw_debug_line(p[0].xyz, p[2].xyz, float4(0, 0, 1, 1), lifetime);
}
void drw_debug_matrix(float4x4 mat)
{
  drw_debug_matrix(mat, drw_debug_default_lifetime);
}

void drw_debug_matrix_as_bbox(float4x4 mat, float4 v_color, uint lifetime)
{
  float4 p[8] = {float4(-1, -1, -1, 1),
                 float4(1, -1, -1, 1),
                 float4(1, 1, -1, 1),
                 float4(-1, 1, -1, 1),
                 float4(-1, -1, 1, 1),
                 float4(1, -1, 1, 1),
                 float4(1, 1, 1, 1),
                 float4(-1, 1, 1, 1)};
  for (int i = 0; i < 8; i++) {
    p[i] = mat * p[i];
    p[i].xyz /= p[i].w;
  }
  drw_debug_quad(p[0].xyz, p[1].xyz, p[2].xyz, p[3].xyz, v_color, lifetime);
  drw_debug_line(p[0].xyz, p[4].xyz, v_color, lifetime);
  drw_debug_line(p[1].xyz, p[5].xyz, v_color, lifetime);
  drw_debug_line(p[2].xyz, p[6].xyz, v_color, lifetime);
  drw_debug_line(p[3].xyz, p[7].xyz, v_color, lifetime);
  drw_debug_quad(p[4].xyz, p[5].xyz, p[6].xyz, p[7].xyz, v_color, lifetime);
}
void drw_debug_matrix_as_bbox(float4x4 mat, float4 v_color)
{
  drw_debug_matrix_as_bbox(mat, v_color, drw_debug_default_lifetime);
}
void drw_debug_matrix_as_bbox(float4x4 mat)
{
  drw_debug_matrix_as_bbox(mat, drw_debug_default_color);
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
