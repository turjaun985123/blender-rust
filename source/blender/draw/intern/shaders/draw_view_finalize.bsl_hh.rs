//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/draw_view_finalize.bsl.hh`.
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
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_view_finalize.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 161;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "draw_view_finalize";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "compute entry `view_finalize_main` (local_size DRW_VIEW_MAX)";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "draw_defines.hh",
    "draw_shader_shared.hh",
    "draw_view.bsl.hh",
    "gpu_shader_math_matrix_transform.bsl.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[
    "ViewFinalize",
];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "projmat_dimensions",
    "frustum_boundbox_calc",
    "planes_from_projmat",
    "frustum_culling_planes_calc",
    "frustum_culling_sphere_calc",
    "view_finalize_main",
    "view_finalize",
];
/// Preprocessor and constant definitions as `(name, value-expression)` pairs.
pub const DEFINITIONS: &[(&str, &str)] = &[
    ("is_persp", "winmat[3][3] == 0.0f"),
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
    Binding { kind: BindingKind::Storage, slot: "0", access: "read_write", member: "view_culling_buf" },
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
    EntryPoint { stage: Stage::Compute, name: "view_finalize_main", local_size: "DRW_VIEW_MAX" },
];

/// The shader source, comments removed, ready for a backend compiler.
pub const SHADER_SOURCE: &str = r##"
#pragma once

#include "draw_defines.hh"
#include "draw_shader_shared.hh"
#include "draw_view.bsl.hh"
#include "gpu_shader_math_matrix_transform.bsl.hh"

namespace draw {

void projmat_dimensions(float4x4 winmat,
                        float &r_left,
                        float &r_right,
                        float &r_bottom,
                        float &r_top,
                        float &r_near,
                        float &r_far)
{
  const bool is_persp = winmat[3][3] == 0.0f;
  if (is_persp) {
    float near = winmat[3][2] / (winmat[2][2] - 1.0f);
    r_left = near * ((winmat[2][0] - 1.0f) / winmat[0][0]);
    r_right = near * ((winmat[2][0] + 1.0f) / winmat[0][0]);
    r_bottom = near * ((winmat[2][1] - 1.0f) / winmat[1][1]);
    r_top = near * ((winmat[2][1] + 1.0f) / winmat[1][1]);
    r_near = near;
    r_far = winmat[3][2] / (winmat[2][2] + 1.0f);
  }
  else {
    r_left = (-winmat[3][0] - 1.0f) / winmat[0][0];
    r_right = (-winmat[3][0] + 1.0f) / winmat[0][0];
    r_bottom = (-winmat[3][1] - 1.0f) / winmat[1][1];
    r_top = (-winmat[3][1] + 1.0f) / winmat[1][1];
    r_near = (winmat[3][2] + 1.0f) / winmat[2][2];
    r_far = (winmat[3][2] - 1.0f) / winmat[2][2];
  }
}

void frustum_boundbox_calc(float4x4 winmat, float4x4 viewinv, FrustumCorners &frustum)
{
  float left = 0.0f, right = 0.0f, bottom = 0.0f, top = 0.0f, near = 0.0f, far = 0.0f;
  bool is_persp = winmat[3][3] == 0.0f;

  projmat_dimensions(winmat, left, right, bottom, top, near, far);

  frustum.corners[0][2] = frustum.corners[3][2] = frustum.corners[7][2] = frustum.corners[4][2] =
      -near;
  frustum.corners[0][0] = frustum.corners[3][0] = left;
  frustum.corners[4][0] = frustum.corners[7][0] = right;
  frustum.corners[0][1] = frustum.corners[4][1] = bottom;
  frustum.corners[7][1] = frustum.corners[3][1] = top;

  
  if (is_persp) {
    float sca_far = far / near;
    left *= sca_far;
    right *= sca_far;
    bottom *= sca_far;
    top *= sca_far;
  }

  frustum.corners[1][2] = frustum.corners[2][2] = frustum.corners[6][2] = frustum.corners[5][2] =
      -far;
  frustum.corners[1][0] = frustum.corners[2][0] = left;
  frustum.corners[6][0] = frustum.corners[5][0] = right;
  frustum.corners[1][1] = frustum.corners[5][1] = bottom;
  frustum.corners[2][1] = frustum.corners[6][1] = top;

  
  for (int i = 0; i < 8; i++) [[unroll]] {
    frustum.corners[i].xyz = transform_point(viewinv, frustum.corners[i].xyz);
  }
}

void planes_from_projmat(float4x4 mat, FrustumPlanes &frustum_planes)
{
  
  mat = transpose(mat);
  frustum_planes.planes[0] = mat[3] + mat[0];
  frustum_planes.planes[1] = mat[3] - mat[0];
  frustum_planes.planes[2] = mat[3] + mat[1];
  frustum_planes.planes[3] = mat[3] - mat[1];
  frustum_planes.planes[4] = mat[3] + mat[2];
  frustum_planes.planes[5] = mat[3] - mat[2];
}

void frustum_culling_planes_calc(float4x4 winmat, float4x4 viewmat, FrustumPlanes &frustum_planes)
{
  float4x4 persmat = winmat * viewmat;
  planes_from_projmat(persmat, frustum_planes);

  
  for (int p = 0; p < 6; p++) {
    frustum_planes.planes[p] /= length(frustum_planes.planes[p].xyz);
  }
}

float4 frustum_culling_sphere_calc(FrustumCorners frustum_corners)
{
  
  

  float4 bsphere;
  bsphere.xyz = (frustum_corners.corners[0].xyz + frustum_corners.corners[6].xyz) * 0.5f;
  bsphere.w = 0.0f;
  for (int i = 0; i < 8; i++) {
    bsphere.w = max(bsphere.w, distance(bsphere.xyz, frustum_corners.corners[i].xyz));
  }
  return bsphere;
}

struct ViewFinalize {
  [[storage(0, read_write)]] ViewCullingData (&view_culling_buf)[DRW_VIEW_MAX];
};

[[compute, local_size(DRW_VIEW_MAX)]] void view_finalize_main(
    [[resource_table]] ViewFinalize &srt,
    [[resource_table]] View &views,
    [[local_invocation_id]] const uint3 local_id)
{
  
  uint view_id = local_id.x;

  ViewMatrices view = views.get(view_id);

  
  if (all(equal(view.forward(), float3(0.0f)))) {
    
    srt.view_culling_buf[view_id].bound_sphere = float4(-1.0f);
    return;
  }

  
  FrustumCorners frustum_corners = srt.view_culling_buf[view_id].frustum_corners;
  frustum_boundbox_calc(view.winmat, view.viewinv, frustum_corners);
  srt.view_culling_buf[view_id].frustum_corners = frustum_corners;

  
  FrustumPlanes frustum_planes = srt.view_culling_buf[view_id].frustum_planes;
  frustum_culling_planes_calc(view.winmat, view.viewmat, frustum_planes);

  srt.view_culling_buf[view_id].frustum_planes = frustum_planes;
  srt.view_culling_buf[view_id].bound_sphere = frustum_culling_sphere_calc(frustum_corners);
}

PipelineCompute view_finalize(view_finalize_main);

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
