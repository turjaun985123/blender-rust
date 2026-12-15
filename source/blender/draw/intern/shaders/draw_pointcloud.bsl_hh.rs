//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/draw_pointcloud.bsl.hh`.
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
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_pointcloud.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 159;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "draw_pointcloud";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "library module: no entry point, included by other shaders";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "draw_defines.hh",
    "draw_model.bsl.hh",
    "gpu_shader_math_constants.bsl.hh",
    "gpu_shader_math_matrix_conversion.bsl.hh",
    "gpu_shader_math_matrix_transform.bsl.hh",
    "gpu_shader_utildefines.bsl.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[
    "Point",
    "ShapePoint",
    "PointCloud",
];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "object_to_world",
    "facing_matrix",
    "shape_point_get",
    "point_id_get",
    "point_get",
    "get_customdata_float",
    "get_customdata_vec2",
    "get_customdata_vec3",
    "get_customdata_vec4",
    "get_barycentric",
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
    Binding { kind: BindingKind::Sampler, slot: "0", access: "", member: "ptcloud_pos_rad_tx" },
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

#include "draw_defines.hh"
#include "draw_model.bsl.hh"
#include "gpu_shader_math_constants.bsl.hh"
#include "gpu_shader_math_matrix_conversion.bsl.hh"
#include "gpu_shader_math_matrix_transform.bsl.hh"
#include "gpu_shader_utildefines.bsl.hh"

namespace draw::pointcloud {

struct Point {
  float3 P;
  float radius;
  
  int point_id;
  
  float3 shape_pos;
};

Point object_to_world(Point pt, float4x4 object_to_world)
{
  pt.P = transform_point(object_to_world, pt.P);
  pt.radius *= length(to_scale(object_to_world)) * M_SQRT1_3;
  return pt;
}

struct ShapePoint {
  
  float3 P;
  
  float3 N;
};

float3x3 facing_matrix(const float3 V, const float3 up_axis, bool flip)
{
  float3x3 facing_mat;
  facing_mat[2] = V;
  if (flip) {
    facing_mat[2] = -facing_mat[2];
  }
  facing_mat[1] = normalize(cross(up_axis, facing_mat[2]));
  facing_mat[0] = cross(facing_mat[1], facing_mat[2]);
  return facing_mat;
}

ShapePoint shape_point_get(const Point pt,
                           const float3 V,
                           const float3 up_axis,
                           const eObjectInfoFlag ob_flag,
                           bool flip = false)
{
  ShapePoint shape;
  shape.N = facing_matrix(V, up_axis, flip) * pt.shape_pos;
  if (flag_test(ob_flag, OBJECT_NEGATIVE_SCALE)) {
    shape.N = -shape.N;
  }
  shape.P = pt.P + shape.N * pt.radius;
  return shape;
}

}

namespace draw {

struct PointCloud {
  [[resource_table]] draw::Infos infos;

  [[sampler(0), frequency(BATCH)]] samplerBuffer ptcloud_pos_rad_tx;

  static int point_id_get(uint vert_id)
  {
    
    return int(vert_id / uint(DRW_POINTCLOUD_STRIP_TILE_SIZE));
  }

  
  pointcloud::Point point_get(uint vert_id) const
  {
    pointcloud::Point pt;
    pt.point_id = point_id_get(vert_id);

    float4 pos_rad = texelFetch(ptcloud_pos_rad_tx, pt.point_id);
    pt.P = pos_rad.xyz;
    pt.radius = pos_rad.w;
    pt.shape_pos = float3(NAN_FLT);
    switch (vert_id % DRW_POINTCLOUD_STRIP_TILE_SIZE) {
      case 0:
        pt.shape_pos = float3(-1.0f, 0.0f, 0.0f);
        break;
      case 1:
        pt.shape_pos = float3(0.0f, -1.0f, 0.0f);
        break;
      case 2:
        pt.shape_pos = float3(0.0f, 0.0f, 1.0f);
        break;
      case 3:
        pt.shape_pos = float3(1.0f, 0.0f, 0.0f);
        break;
      case 4:
        pt.shape_pos = float3(0.0f, 0.0f, 1.0f);
        break;
      case 5:
        pt.shape_pos = float3(0.0f, 1.0f, 0.0f);
        break;
      case 6:
        pt.shape_pos = float3(-1.0f, 0.0f, 0.0f);
        break;
      default:
        break;
    }
    return pt;
  }
};

}

namespace draw::pointcloud {

float get_customdata_float(const int point_id, const samplerBuffer cd_buf)
{
  return texelFetch(cd_buf, point_id).r;
}

float2 get_customdata_vec2(const int point_id, const samplerBuffer cd_buf)
{
  return texelFetch(cd_buf, point_id).rg;
}

float3 get_customdata_vec3(const int point_id, const samplerBuffer cd_buf)
{
  return texelFetch(cd_buf, point_id).rgb;
}

float4 get_customdata_vec4(const int point_id, const samplerBuffer cd_buf)
{
  return texelFetch(cd_buf, point_id).rgba;
}

float2 get_barycentric()
{
  
  return float2(0.0f);
}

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
