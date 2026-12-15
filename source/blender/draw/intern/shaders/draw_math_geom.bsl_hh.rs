//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/draw_math_geom.bsl.hh`.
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
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_math_geom.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 194;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "draw_math_geom";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "library module: no entry point, included by other shaders";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "gpu_shader_math_vector.bsl.hh",
    "gpu_shader_math_vector_reduce.bsl.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "plane_from_quad",
    "plane_from_tri",
    "point_plane_projection_dist",
    "point_line_projection_dist",
    "line_plane_intersect_dist",
    "line_plane_intersect",
    "line_aligned_plane_intersect_dist",
    "line_aligned_plane_intersect",
    "line_unit_sphere_intersect_dist",
    "line_unit_box_intersect_dist",
    "line_unit_box_intersect_dist_safe",
    "line_unit_square_intersect_dist",
    "line_unit_square_intersect_dist_safe",
    "line_aabb_clipping_dist",
    "make_orthonormal_basis",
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
pub const BINDINGS: &[Binding] = &[];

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

#include "gpu_shader_math_vector.bsl.hh"
#include "gpu_shader_math_vector_reduce.bsl.hh"

float4 plane_from_quad(float3 v0, float3 v1, float3 v2, float3 v3)
{
  float3 nor = normalize(cross(v2 - v1, v0 - v1) + cross(v0 - v3, v2 - v3));
  return float4(nor, -dot(nor, v2));
}

float4 plane_from_tri(float3 v0, float3 v1, float3 v2)
{
  float3 nor = normalize(cross(v2 - v1, v0 - v1));
  return float4(nor, -dot(nor, v2));
}

float point_plane_projection_dist(float3 line_origin, float3 plane_origin, float3 plane_normal)
{
  return dot(plane_normal, plane_origin - line_origin);
}

float point_line_projection_dist(float2 point, float2 line_origin, float2 line_normal)
{
  return dot(line_normal, line_origin - point);
}

float line_plane_intersect_dist(float3 line_origin,
                                float3 line_direction,
                                float3 plane_origin,
                                float3 plane_normal)
{
  return dot(plane_normal, plane_origin - line_origin) / dot(plane_normal, line_direction);
}

float line_plane_intersect_dist(float3 line_origin, float3 line_direction, float4 plane)
{
  float3 plane_co = plane.xyz * (-plane.w / length_squared(plane.xyz));
  float3 h = line_origin - plane_co;
  return -dot(plane.xyz, h) / dot(plane.xyz, line_direction);
}

float3 line_plane_intersect(float3 line_origin,
                            float3 line_direction,
                            float3 plane_origin,
                            float3 plane_normal)
{
  float dist = line_plane_intersect_dist(line_origin, line_direction, plane_origin, plane_normal);
  return line_origin + line_direction * dist;
}

float3 line_plane_intersect(float3 line_origin, float3 line_direction, float4 plane)
{
  float dist = line_plane_intersect_dist(line_origin, line_direction, plane);
  return line_origin + line_direction * dist;
}

float line_aligned_plane_intersect_dist(float3 line_origin,
                                        float3 line_direction,
                                        float3 plane_origin)
{
  
  float3 L = plane_origin - line_origin;
  float disk_dist = length(L);
  float3 plane_normal = -normalize(L);
  return -disk_dist / dot(plane_normal, line_direction);
}

float3 line_aligned_plane_intersect(float3 line_origin, float3 line_direction, float3 plane_origin)
{
  float dist = line_aligned_plane_intersect_dist(line_origin, line_direction, plane_origin);
  if (dist < 0) {
    
    dist = 1e16f;
  }
  return line_origin + line_direction * dist;
}

float line_unit_sphere_intersect_dist(float3 line_origin, float3 line_direction)
{
  float a = dot(line_direction, line_direction);
  float b = dot(line_direction, line_origin);
  float c = dot(line_origin, line_origin) - 1;

  float dist = 1e15f;
  float determinant = b * b - a * c;
  if (determinant >= 0) {
    dist = (sqrt(determinant) - b) / a;
  }

  return dist;
}

float line_unit_box_intersect_dist(float3 line_origin, float3 line_direction)
{
  
  float3 first_plane = (float3(1.0f) - line_origin) / line_direction;
  float3 second_plane = (float3(-1.0f) - line_origin) / line_direction;
  float3 farthest_plane = max(first_plane, second_plane);
  return reduce_min(farthest_plane);
}

float line_unit_box_intersect_dist_safe(float3 line_origin, float3 line_direction)
{
  float3 safe_line_direction = max(float3(1e-8f), abs(line_direction)) *
                               select(float3(1.0f),
                                      -float3(1.0f),
                                      lessThan(line_direction, float3(0.0f)));
  return line_unit_box_intersect_dist(line_origin, safe_line_direction);
}

float line_unit_square_intersect_dist(float2 line_origin, float2 line_direction)
{
  float2 first_plane = (float2(1.0f) - line_origin) / line_direction;
  float2 second_plane = (float2(-1.0f) - line_origin) / line_direction;
  float2 farthest_plane = max(first_plane, second_plane);
  return reduce_min(farthest_plane);
}

float line_unit_square_intersect_dist_safe(float2 line_origin, float2 line_direction)
{
  float2 safe_line_direction = max(float2(1e-8f), abs(line_direction)) *
                               select(float2(1.0f),
                                      -float2(1.0f),
                                      lessThan(line_direction, float2(0.0f)));
  return line_unit_square_intersect_dist(line_origin, safe_line_direction);
}

float line_aabb_clipping_dist(float3 line_origin,
                              float3 line_direction,
                              float3 aabb_min,
                              float3 aabb_max)
{
  float3 safe_dir = select(
      line_direction, float3(1e-5f), lessThan(abs(line_direction), float3(1e-5f)));
  float3 dir_inv = 1.0f / safe_dir;

  float3 first_plane = (aabb_min - line_origin) * dir_inv;
  float3 second_plane = (aabb_max - line_origin) * dir_inv;
  float3 nearest_plane = min(first_plane, second_plane);
  return reduce_max(nearest_plane);
}

void make_orthonormal_basis(float3 N, float3 &T, float3 &B)
{
  float3 up_vector = abs(N.z) < 0.99999f ? float3(0.0f, 0.0f, 1.0f) : float3(1.0f, 0.0f, 0.0f);
  T = normalize(cross(up_vector, N));
  B = cross(N, T);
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
