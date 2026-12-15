//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/draw_gsplat.bsl.hh`.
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
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_gsplat.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 296;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "draw_gsplat";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "compute entry `compute_entry` (local_size DRW_GSPLAT_GROUP_SIZE)";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "draw_gsplat_lib.bsl.hh",
    "draw_model.bsl.hh",
    "draw_shader_shared.hh",
    "draw_view.bsl.hh",
    "gpu_shader_math_matrix_transform.bsl.hh",
    "gpu_shader_math_spherical_harmonics.bsl.hh",
    "gpu_shader_math_vector_reduce.bsl.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[
    "Pipeline",
    "Resources",
    "SplatData",
];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "scene_linear_from_bt709",
    "unpack_sh",
    "is_inside_viewport",
    "get",
    "culled",
    "is_culled",
    "pack",
    "eval_splat",
    "eval_radiance",
    "compute_ellipses",
    "compute_radiance",
    "compute_ellipses_radiance",
];
/// Preprocessor and constant definitions as `(name, value-expression)` pairs.
pub const DEFINITIONS: &[(&str, &str)] = &[
    ("radiance_base_range", "srt.infos.radiance_base_range"),
    ("radiance_sh_range", "srt.infos.radiance_sh_range"),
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
    Binding { kind: BindingKind::CompilationConstant, slot: "", access: "", member: "do_ellipses" },
    Binding { kind: BindingKind::CompilationConstant, slot: "", access: "", member: "shape_data" },
    Binding { kind: BindingKind::Uniform, slot: "DRW_OBJ_DATA_INFO_UBO_SLOT", access: "", member: "shape_data" },
    Binding { kind: BindingKind::Storage, slot: "0", access: "read", member: "shape_data" },
    Binding { kind: BindingKind::Storage, slot: "1", access: "read", member: "radiance_data" },
    Binding { kind: BindingKind::Storage, slot: "2", access: "write", member: "ellipses_comp" },
    Binding { kind: BindingKind::Storage, slot: "3", access: "write", member: "radiance_comp" },
    Binding { kind: BindingKind::PushConstant, slot: "", access: "", member: "viewport_size" },
    Binding { kind: BindingKind::PushConstant, slot: "", access: "", member: "resource_id" },
    Binding { kind: BindingKind::PushConstant, slot: "", access: "", member: "invocs_start" },
    Binding { kind: BindingKind::PushConstant, slot: "", access: "", member: "invocs_count" },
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
    EntryPoint { stage: Stage::Compute, name: "compute_entry", local_size: "DRW_GSPLAT_GROUP_SIZE" },
];

/// The shader source, comments removed, ready for a backend compiler.
pub const SHADER_SOURCE: &str = r##"
#pragma once

#include "draw_gsplat_lib.bsl.hh"
#include "draw_model.bsl.hh"
#include "draw_shader_shared.hh"
#include "draw_view.bsl.hh"

#include "gpu_shader_math_matrix_transform.bsl.hh"
#include "gpu_shader_math_spherical_harmonics.bsl.hh"
#include "gpu_shader_math_vector_reduce.bsl.hh"

namespace draw::gsplat {

namespace detail {

float3 scene_linear_from_bt709(float3 rgb_color)
{
  float3 c1 = rgb_color * (1.0f / 12.92f);
  float3 c2 = pow((rgb_color + 0.055f) * (1.0f / 1.055f), float3(2.4f));
  return mix(c1, c2, step(float3(0.04045f), rgb_color));
}

float3 unpack_sh(uint3 data, ScalingRange range)
{
  return range.scale_from_unit(float3(data) / float3(255.0f));
}

bool is_inside_viewport(AxisTuple axes, float3 hP, float2 viewport_size)
{
  float2 corner = 2.0f * max(abs(axes.axis_0), abs(axes.axis_1)) * 2.0f / viewport_size;
  float2 bbox_bl = hP.xy + corner;
  float2 bbox_ur = hP.xy - corner;

  constexpr float ndc_bounds = 1.0f;
  bool clip_bl = any(equal(max(bbox_bl, float2(-ndc_bounds)), float2(-ndc_bounds)));
  bool clip_ur = any(equal(min(bbox_ur, float2(ndc_bounds)), float2(ndc_bounds)));

  return !(clip_bl || clip_ur);
}

}

struct Pipeline {
  [[compilation_constant]] bool do_ellipses;
  [[compilation_constant]] bool do_radiance;
};

struct Resources {
  [[uniform(DRW_OBJ_DATA_INFO_UBO_SLOT)]] const GSplatInfos &infos;

  [[storage(0, read)]] const uint4 (&shape_data)[];
  [[storage(1, read)]] const uint4 (&radiance_data)[];
  [[storage(2, write)]] uint2 (&ellipses_comp)[];
  [[storage(3, write)]] uint2 (&radiance_comp)[];

  [[push_constant]] const float2 viewport_size;
  [[push_constant]] const int resource_id;
  
  
  [[push_constant]] int invocs_start;
  [[push_constant]] int invocs_count;

  Gaussian get(uint gs_id) const
  {
    const uint4 data = shape_data[gs_id];
    return Gaussian::unpack(gs_id, data, infos.splat_mean_range, infos.splat_scale_range);
  }
};

struct SplatData {
  AxisTuple axes;
  float3 N;
  float opacity;

  static SplatData culled()
  {
    return {.opacity = 0.0f};
  }

  bool is_culled() const
  {
    return opacity == 0.0f;
  }

  uint2 pack() const
  {
    return uint2(axes.pack(), packSnorm2x16(octahedral_uv_from_direction(N)));
  }
};

SplatData eval_splat(Gaussian gs,
                     ObjectMatrices obj,
                     ViewMatrices view,
                     [[resource_table]] const Resources &srt)
{
  
  float3 wP = obj.point_object_to_world(gs.mean);
  float3 hP = view.point_world_to_ndc(wP);
  if (view.is_perspective() && hP.z < 0.0f) {
    return SplatData::culled();
  }

  
  if (gs.opacity < (1.0f / 255.0f)) {
    return SplatData::culled();
  }

  
  if (any(equal(gs.scale, float3(0.0f))) || any(isnan(gs.scale))) {
    return SplatData::culled();
  }

  
  float3 covmat_2d_v = project_gaussian(obj, view, gs);
  AxisTuple axes = covmat_to_axes(covmat_2d_v);

  
  if (!detail::is_inside_viewport(axes, hP, srt.viewport_size)) {
    return SplatData::culled();
  }

  
  float3 lN = get_planar_normal(gs.rotation, gs.scale);
  float3 wN = obj.normal_object_to_world(lN);
  float3 wV = view.world_incident_vector(wP);
  if (dot(wN, wV) < 0.0f) {
    wN = -wN;
  }

  return SplatData{.axes = axes, .N = wN, .opacity = gs.opacity};
}

template<uint Degrees>
float3 eval_radiance(Gaussian gs,
                     ObjectMatrices obj,
                     ViewMatrices view,
                     [[resource_table]] const Resources &srt)
{
  
  float3 wP = obj.point_object_to_world(gs.mean);
  float3 wV = view.world_incident_vector(wP);
  float3 lV = -normalize(transform_direction(obj.model_inverse, wV));

  
  const ScalingRange radiance_base_range = srt.infos.radiance_base_range;
  const ScalingRange radiance_sh_range = srt.infos.radiance_sh_range;
  const uint4 sh0 = srt.radiance_data[3 * gs.id];
  const uint4 sh1 = srt.radiance_data[3 * gs.id + 1];
  const uint4 sh2 = srt.radiance_data[3 * gs.id + 2];

  float3 radiance = float3(0.0f);
  if (Degrees > 0) {
    spherical_harmonics::BandL0<float3> L0 = {
        .M0 = detail::unpack_sh(detail::slice_tuple_xyzn(sh0.x), radiance_base_range)};
    radiance += L0.evaluate(lV);
  }
  if (Degrees > 1) {
    spherical_harmonics::BandL1<float3> L1 = {
        .Mn1 = detail::unpack_sh(detail::slice_tuple_xnyz(sh0.x, sh0.y), radiance_sh_range),
        .M0 = detail::unpack_sh(detail::slice_tuple_xynz(sh0.y, sh0.z), radiance_sh_range),
        .Mp1 = detail::unpack_sh(detail::slice_tuple_nxyz(sh0.z), radiance_sh_range)};
    radiance += L1.evaluate(lV);
  }
  if (Degrees > 2) {
    spherical_harmonics::BandL2<float3> L2 = {
        .Mn2 = detail::unpack_sh(detail::slice_tuple_xyzn(sh0.w), radiance_sh_range),
        .Mn1 = detail::unpack_sh(detail::slice_tuple_xnyz(sh0.w, sh1.x), radiance_sh_range),
        .M0 = detail::unpack_sh(detail::slice_tuple_xynz(sh1.x, sh1.y), radiance_sh_range),
        .Mp1 = detail::unpack_sh(detail::slice_tuple_nxyz(sh1.y), radiance_sh_range),
        .Mp2 = detail::unpack_sh(detail::slice_tuple_xyzn(sh1.z), radiance_sh_range)};
    radiance += L2.evaluate(lV);
  }
  if (Degrees > 3) {
    spherical_harmonics::BandL3<float3> L3 = {
        .Mn3 = detail::unpack_sh(detail::slice_tuple_xnyz(sh1.z, sh1.w), radiance_sh_range),
        .Mn2 = detail::unpack_sh(detail::slice_tuple_xynz(sh1.w, sh2.x), radiance_sh_range),
        .Mn1 = detail::unpack_sh(detail::slice_tuple_nxyz(sh2.x), radiance_sh_range),
        .M0 = detail::unpack_sh(detail::slice_tuple_xyzn(sh2.y), radiance_sh_range),
        .Mp1 = detail::unpack_sh(detail::slice_tuple_xnyz(sh2.y, sh2.z), radiance_sh_range),
        .Mp2 = detail::unpack_sh(detail::slice_tuple_xynz(sh2.z, sh2.w), radiance_sh_range),
        .Mp3 = detail::unpack_sh(detail::slice_tuple_nxyz(sh2.w), radiance_sh_range)};
    radiance += L3.evaluate(lV);
  }

  
  float3 resolved_radiance = detail::scene_linear_from_bt709(radiance + 0.5f);
  return max(resolved_radiance, 0.0f);
}
template float3 eval_radiance<1>(Gaussian,
                                 ObjectMatrices,
                                 ViewMatrices,
                                 [[resource_table]] const Resources &);
template float3 eval_radiance<4>(Gaussian,
                                 ObjectMatrices,
                                 ViewMatrices,
                                 [[resource_table]] const Resources &);

[[compute]] [[local_size(DRW_GSPLAT_GROUP_SIZE)]] void compute_entry(
    [[resource_table]] Resources &srt,
    [[resource_table]] const Pipeline &pipeline,
    [[resource_table]] const draw::View &views,
    [[resource_table]] const draw::Model &models,
    [[global_invocation_id]] const uint3 global_id)
{
  int gs_index = int(global_id.x) + srt.invocs_start;
  if (gs_index >= srt.invocs_count) {
    return;
  }

  
  const ObjectMatrices obj = models.get(srt.resource_id);
  const ViewMatrices view = views.get(0);
  const Gaussian gs = srt.get(gs_index);

  
  SplatData splat = SplatData::culled();
  if (pipeline.do_ellipses) [[static_branch]] {
    splat = eval_splat(gs, obj, view, srt);
    srt.ellipses_comp[gs_index] = splat.is_culled() ? uint2(0) : splat.pack();
  }

  
  if (pipeline.do_radiance) [[static_branch]] {
    float4 radiance = float4(0.0f, 0.0f, 0.0f, 1.0f);

    
    if (pipeline.do_ellipses) [[static_branch]] {
      if (!splat.is_culled()) {
        radiance.rgb = eval_radiance<4>(gs, obj, view, srt);
      }
    }
    else {
      radiance.rgb = eval_radiance<4>(gs, obj, view, srt);
    }

    
    srt.radiance_comp[gs_index] = uint2(packHalf2x16(radiance.xy), packHalf2x16(radiance.zw));
  }
}

PipelineCompute compute_ellipses(compute_entry, Pipeline{.do_ellipses = true, .do_radiance = false});
PipelineCompute compute_radiance(compute_entry, Pipeline{.do_ellipses = false, .do_radiance = true});
PipelineCompute compute_ellipses_radiance(compute_entry, Pipeline{.do_ellipses = true, .do_radiance = true});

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
