//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/draw_gsplat_lib.bsl.hh`.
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
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_gsplat_lib.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 581;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "draw_gsplat_lib";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "library module: no entry point, included by other shaders";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "draw_defines.hh",
    "draw_shader_shared.hh",
    "gpu_shader_compat.hh",
    "gpu_shader_math_base.bsl.hh",
    "gpu_shader_math_constants.bsl.hh",
    "gpu_shader_math_matrix_construct.bsl.hh",
    "gpu_shader_math_matrix_transform.bsl.hh",
    "gpu_shader_math_octahedral.bsl.hh",
    "gpu_shader_math_quaternion.bsl.hh",
    "gpu_shader_math_vector.bsl.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[
    "AxisTuple",
    "Gaussian",
    "SplatShape",
    "PointShape",
    "ShapeResource",
];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "unpack_quaternion_3_to_4",
    "unpack_gaussian_mean",
    "unpack_gaussian_rotation",
    "unpack_gaussian_scale",
    "unpack_gaussian_opacity",
    "slice_tuple_xyzn",
    "slice_tuple_nxyz",
    "slice_tuple_xnyz",
    "slice_tuple_xynz",
    "get_shape_id",
    "get_shape_winding_ccw",
    "get_shape_offset",
    "from",
    "pack",
    "unpack",
    "get_rot_scale_mat",
    "get_covmat",
    "project_gaussian",
    "covmat_to_axes",
    "get_planar_normal",
    "culled",
    "is_culled",
    "get_gaussian",
    "get_splat_implementation",
    "get_radiance",
    "get_opacity",
    "get_point",
    "get_splat",
    "evaluate_gaussian",
];
/// Preprocessor and constant definitions as `(name, value-expression)` pairs.
pub const DEFINITIONS: &[(&str, &str)] = &[
    ("winding_order_mult", "get_shape_winding_ccw(vert_id) ? -1.0f : 1.0f"),
    ("tan_fov_x", "1.0f / view.winmat[0][0]"),
    ("tan_fov_y", "1.0f / view.winmat[1][1]"),
    ("lim_x", "1.3f * tan_fov_x"),
    ("lim_y", "1.3f * tan_fov_y"),
    ("focal_x", "view.winmat[0][0]"),
    ("focal_y", "view.winmat[1][1]"),
    ("model_to_view", "view.viewmat * object.model"),
    ("lambda_1", "mid + radius"),
    ("lambda_2", "max(mid - radius, 1e-8f)"),
    ("axis_0", "min(sqrt(2.0f * lambda_1), 1.0f) * diag"),
    ("axis_1", "min(sqrt(2.0f * lambda_2), 1.0f) * float2(diag.y, -diag.x)"),
    ("prepass_data", "texelFetch(ellipses_comp_tx, int(shape.id)).xy"),
    ("shape_data", "texelFetch(shape_data_tx, int(shape.id))"),
    ("shape_data", "texelFetch(shape_data_tx, int(gs_id))"),
    ("shape_data", "texelFetch(shape_data_tx, int(vert_id))"),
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
    Binding { kind: BindingKind::Uniform, slot: "DRW_OBJ_DATA_INFO_UBO_SLOT", access: "", member: "infos" },
    Binding { kind: BindingKind::Sampler, slot: "DRW_GSPLAT_SHAPE_DATA_TEX_SLOT", access: "", member: "shape_data_tx" },
    Binding { kind: BindingKind::Sampler, slot: "DRW_GSPLAT_ELLIPSE_COMP_TEX_SLOT", access: "", member: "ellipses_comp_tx" },
    Binding { kind: BindingKind::Sampler, slot: "DRW_GSPLAT_RADIANCE_COMP_TEX_SLOT", access: "", member: "radiance_comp_tx" },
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
#include "draw_shader_shared.hh"

#include "gpu_shader_compat.hh"
#include "gpu_shader_math_base.bsl.hh"
#include "gpu_shader_math_constants.bsl.hh"
#include "gpu_shader_math_matrix_construct.bsl.hh"
#include "gpu_shader_math_matrix_transform.bsl.hh"
#include "gpu_shader_math_octahedral.bsl.hh"
#include "gpu_shader_math_quaternion.bsl.hh"
#include "gpu_shader_math_vector.bsl.hh"

namespace draw::gsplat {

namespace detail {

template<typename T> void swap(T &a, T &b)
{
  T c = a;
  a = b;
  b = c;
}
template void swap<float>(float &, float &);
template void swap<float2>(float2 &, float2 &);

float4 unpack_quaternion_3_to_4(float3 v)
{
  float d = dot(v, v);
  float t = inversesqrt(d + 1.0e-8f);
  float a = M_PI_2 * t * d;
  float s = sin(a);
  float c = cos(a);
  float k = s * t;
  return float4(k * v, c);
}

float3 unpack_gaussian_mean(uint4 pack, ScalingRange data_range)
{
  uint3 pu;
  pu.x =  pack.x & 0x3FFFFFu;
  pu.y =  ((pack.x >> 22) & 0x0003FFu) |
          ((pack.y & 0x000FFFu) << 10);
  pu.z =  ((pack.y >> 12) & 0x0FFFFFu) |
          ((pack.z & 0x000003u) << 20);
  float3 p = float3(pu) / float((1 << 22) - 1u);
  return data_range.scale_from_unit(p);
}

Quaternion unpack_gaussian_rotation(uint4 pack)
{
  uint3 ru;
  ru.x =  (pack.z >> 2) & 0x0001FFu;
  ru.y =  (pack.z >> 11u) & 0x0001FFu;
  ru.z =  (pack.z >> 20u) & 0x0001FFu;
  float3 r = float3(ru) / 511.0f;
  return Quaternion::from_float4(unpack_quaternion_3_to_4(r * 2.0f - 1.0f));
}

float3 unpack_gaussian_scale(uint4 pack, ScalingRange data_range)
{
  uint3 su;
  su.x =  ((pack.z >> 29) & 0x000007u) |
          ((pack.w & 0x00003Fu) << 3);
  su.y =  (pack.w >> 6) & 0x0001FFu;
  su.z =  (pack.w >> 15) & 0x0001FFu;
  if (all(equal(su, uint3(0u)))) {
    
    return float3(0.0f);
  }
  float3 s = (float3(su) - 1.0f) / 510.0f;
  return exp(data_range.scale_from_unit(s));
}

float unpack_gaussian_opacity(uint4 pack)
{
  uint au = (pack.w >> 24) & 0x0000FFu;
  float a = float(au) / 255.0f;
  return a;
}

uint3 slice_tuple_xyzn(uint t)
{
  return uint3(t, t >> 8, t >> 16) & 0xFFu;
}
uint3 slice_tuple_nxyz(uint t)
{
  return uint3(t >> 8, t >> 16, t >> 24) & 0xFFu;
}
uint3 slice_tuple_xnyz(uint t1, uint t2)
{
  return uint3(t1 >> 24, t2, t2 >> 8) & 0xFFu;
}
uint3 slice_tuple_xynz(uint t1, uint t2)
{
  return uint3(t1 >> 16, t1 >> 24, t2) & 0xFFu;
}

uint get_shape_id(uint vert_id)
{
  return int(vert_id / uint(DRW_GSPLAT_STRIP_TILE_SIZE));
}

bool get_shape_winding_ccw(uint vert_id)
{
  return bool((vert_id / DRW_GSPLAT_STRIP_TILE_SIZE) % 2u);
}

float2 get_shape_offset(uint vert_id)
{
  
  const float winding_order_mult = get_shape_winding_ccw(vert_id) ? -1.0f : 1.0f;
  
  constexpr float shape_offset_v = 2.25f;
  switch (vert_id % DRW_GSPLAT_STRIP_TILE_SIZE) {
    case 0:
      return float2(-shape_offset_v, -shape_offset_v);
    case 1:
      return float2(shape_offset_v, -shape_offset_v) * winding_order_mult;
    case 2:
      return float2(-shape_offset_v, shape_offset_v) * winding_order_mult;
    case 3:
      return float2(shape_offset_v, shape_offset_v);
    default:
      return float2(NAN_FLT);
  };
}

}

struct AxisTuple {
  float2 axis_0;
  float2 axis_1;

  static AxisTuple from(float2 axis_0, float2 axis_1)
  {
    
    axis_0 = (axis_0.y < 0) ? -axis_0 : axis_0;
    axis_1 = (axis_1.y < 0) ? -axis_1 : axis_1;
    if (axis_0.x < 0.0f) {
      detail::swap(axis_0, axis_1);
    }
    return AxisTuple{.axis_0 = axis_0, .axis_1 = axis_1};
  }

  uint pack() const
  {

    float axis_0_len;
    float2 axis_0_dir = normalize_and_get_length(axis_0, axis_0_len);
    float axis_1_len = length(axis_1);
    if (axis_0_len == 0.0f && axis_1_len == 0.0f) {
      return 0u;
    }

    axis_0_len = clamp(axis_0_len, 0.0f, 1.0f);
    axis_1_len = clamp(axis_1_len, 0.0f, 1.0f);

    
    uint data =  uint(clamp(axis_0_dir.x, 0.0f, 1.0f) * 1023.0f) |
                 (uint(clamp(axis_0_len, 0.0f, 1.0f) * 2047.0f) << 10u) |
                 (uint(clamp(axis_1_len, 0.0f, 1.0f) * 2047.0f) << 21u);
    return data;
  }

  static AxisTuple unpack(uint data)
  {
    
    float axis_0_dir =  float(data & 0x3FFu) / 1023.0f;
    float axis_0_len =  float((data >> 10u) & 0x7FFu) / 2047.0f;
    float axis_1_len =  float((data >> 21u) & 0x7FFu) / 2047.0f;

    const float2 axis = normalize(float2(axis_0_dir, cos_from_sin(axis_0_dir)));

    AxisTuple tuple;
    tuple.axis_0 = axis * axis_0_len;
    tuple.axis_1 = float2(-axis.y, axis.x) * axis_1_len;
    return tuple;
  }
};

float3x3 get_rot_scale_mat(Quaternion rotation, float3 scale)
{
  float3x3 R = quaternion_to_float3x3(rotation);
  float3x3 S = from_scale(scale);
  return R * S;
}

float3x3 get_covmat(Quaternion rotation, float3 scale)
{
  float3x3 M = get_rot_scale_mat(rotation, scale);
  return M * transpose(M);
}

struct Gaussian {
  
  uint id;
  
  float3 mean;
  float3 scale;
  Quaternion rotation;
  
  float opacity;

  
  static Gaussian unpack(uint gs_id, uint4 data, ScalingRange mean_range, ScalingRange scale_range)
  {
    Gaussian gs;
    gs.id = gs_id;
    gs.mean = detail::unpack_gaussian_mean(data, mean_range);
    gs.rotation = detail::unpack_gaussian_rotation(data);
    gs.scale = detail::unpack_gaussian_scale(data, scale_range);
    gs.opacity = detail::unpack_gaussian_opacity(data);
    return gs;
  }
};

float3 project_gaussian(ObjectMatrices object, ViewMatrices view, Gaussian gs)
{
  
  const float tan_fov_x = 1.0f / view.winmat[0][0];
  const float tan_fov_y = 1.0f / view.winmat[1][1];
  const float lim_x = 1.3f * tan_fov_x;
  const float lim_y = 1.3f * tan_fov_y;
  const float focal_x = view.winmat[0][0];
  const float focal_y = view.winmat[1][1];
  const float4x4 model_to_view = view.viewmat * object.model;

  
  float3 vP = transform_point(model_to_view, gs.mean);
  vP.x = clamp(vP.x / vP.z, -lim_x, lim_x) * vP.z;
  vP.y = clamp(vP.y / vP.z, -lim_y, lim_y) * vP.z;

  
  float3x3 J;
  if (view.is_perspective()) {
    J = float3x3(float3(focal_x / vP.z, 0.0f, -(focal_x * vP.x) / (vP.z * vP.z)),
                 float3(0.0f, focal_y / vP.z, -(focal_y * vP.y) / (vP.z * vP.z)),
                 float3(0.0f));
  }
  else {
    
    J = float3x3(float3(focal_x, 0.0f, 0.0f), float3(0.0f, focal_y, 0.0f), float3(0.0f));
  }

  
  float3x3 covmat_3d = get_covmat(gs.rotation, gs.scale);
  float3x3 V = float3x3(float3(covmat_3d[0][0], covmat_3d[0][1], covmat_3d[0][2]),
                        float3(covmat_3d[0][1], covmat_3d[1][1], covmat_3d[1][2]),
                        float3(covmat_3d[0][2], covmat_3d[1][2], covmat_3d[2][2]));
  float3x3 W = to_float3x3(model_to_view); 
  float3x3 T = transpose(W) * J;
  float3x3 covmat_2d = transpose(T) * V * T;

  
  float3 covmat_2d_v = float3(covmat_2d[0][0], covmat_2d[0][1], covmat_2d[1][1]);
  return covmat_2d_v;
}

AxisTuple covmat_to_axes(float3 covmat_2d_v)
{
  const float mid = 0.5f * (covmat_2d_v.x + covmat_2d_v.z);
  const float radius = length(float2((covmat_2d_v.x - covmat_2d_v.z) * 0.5f, covmat_2d_v.y));

  const float lambda_1 = mid + radius;
  const float lambda_2 = max(mid - radius, 1e-8f);

  const float2 diag = normalize(float2(covmat_2d_v.y, lambda_1 - covmat_2d_v.x));
  const float2 axis_0 = min(sqrt(2.0f * lambda_1), 1.0f) * diag;
  const float2 axis_1 = min(sqrt(2.0f * lambda_2), 1.0f) * float2(diag.y, -diag.x);
  return AxisTuple::from(axis_0, axis_1);
}

float3 get_planar_normal(Quaternion rotation, float3 scale)
{
#if 0
  
  float3x3 R = quaternion_to_float3x3(rotation);
  if ((scale.x <= scale.y) && (scale.x <= scale.z)) {
    return R * float3(1.0f, 0.0f, 0.0f);
  }
  if ((scale.y < scale.x) && (scale.y <= scale.z)) {
    return R * float3(0.0f, 1.0f, 0.0f);
  }
  return R * float3(0.0f, 0.0f, 1.0f);
#else
  const float norm = 1.0f / (rotation.x * rotation.x + rotation.y * rotation.y +
                             rotation.z * rotation.z + rotation.w * rotation.w);

  const float a = rotation.w;
  const float b = rotation.x;
  const float c = rotation.y;
  const float d = rotation.z;

  if ((scale.x <= scale.y) && (scale.x <= scale.z)) {
    return float3(a * a + b * b - c * c - d * d, 2.0f * (a * d + b * c), 2.0f * (b * d - a * c)) *
           norm;
  }
  if ((scale.y < scale.x) && (scale.y <= scale.z)) {
    return float3(2.0f * (b * c - a * d), a * a - b * b + c * c - d * d, 2.0f * (a * b + c * d)) *
           norm;
  }
  return float3(2.0f * (a * c + b * d), 2.0f * (c * d - a * b), a * a - b * b - c * c + d * d) *
         norm;
#endif
}

struct SplatShape {
  
  uint id;
  
  float3 mean;
  
  float2 shape_offset;
  
  float3 wN;
  float3 wP;
  float4 hP;

  static SplatShape culled()
  {
    return SplatShape{.id = ~0u};
  }

  bool is_culled() const
  {
    return id == (~0u);
  }
};

struct PointShape {
  
  uint id;
  
  float3 mean;
  
  float3 wP;
  float4 hP;

  static PointShape culled()
  {
    return PointShape{.id = ~0u};
  }
};

struct ShapeResource {
  [[uniform(DRW_OBJ_DATA_INFO_UBO_SLOT)]] const GSplatInfos &infos;

  [[sampler(DRW_GSPLAT_SHAPE_DATA_TEX_SLOT)]] const usamplerBuffer shape_data_tx;
  [[sampler(DRW_GSPLAT_ELLIPSE_COMP_TEX_SLOT)]] const usamplerBuffer ellipses_comp_tx;
  [[sampler(DRW_GSPLAT_RADIANCE_COMP_TEX_SLOT)]] const samplerBuffer radiance_comp_tx;

 private:
  Gaussian get_gaussian(uint gs_id) const
  {
    const uint4 data = texelFetch(shape_data_tx, int(gs_id));
    return Gaussian::unpack(gs_id, data, infos.splat_mean_range, infos.splat_scale_range);
  }

  SplatShape get_splat_implementation(uint vert_id, ObjectMatrices object, ViewMatrices view) const
  {
    float2 shape_offset = detail::get_shape_offset(vert_id);
    if (any(isnan(shape_offset))) {
      return SplatShape::culled();
    }

    SplatShape shape = {.id = detail::get_shape_id(vert_id), .shape_offset = shape_offset};
    AxisTuple axes;

    
    if constexpr (false) {
      const uint2 prepass_data = texelFetch(ellipses_comp_tx, int(shape.id)).xy;
      if (prepass_data.x == 0u) {
        return SplatShape::culled();
      }

      
      axes = AxisTuple::unpack(prepass_data.x);
      const uint4 shape_data = texelFetch(shape_data_tx, int(shape.id));
      shape.mean = detail::unpack_gaussian_mean(shape_data, infos.splat_mean_range);
      shape.wP = object.point_object_to_world(shape.mean);
      shape.wN = normalize(octahedral_uv_to_direction(unpackSnorm2x16(prepass_data.y)));
    }
    else {
      const Gaussian gs = get_gaussian(shape.id);

      
      float3 covmat_2d_v = project_gaussian(object, view, gs);
      axes = covmat_to_axes(covmat_2d_v);

      
      float3 wP = object.point_object_to_world(gs.mean);
      float3 lN = normalize(get_planar_normal(gs.rotation, gs.scale));
      float3 wN = object.normal_object_to_world(lN);
      if (dot(wN, view.world_incident_vector(wP)) < 0.0f) {
        wN = -wN;
      }

      shape.mean = gs.mean;
      shape.wP = wP;
      shape.wN = wN;
    }

    
    float2 ss_delta = shape.shape_offset.x * axes.axis_0 + shape.shape_offset.y * axes.axis_1;

    
    shape.hP = view.point_world_to_homogenous(shape.wP);
    shape.hP.xy += ss_delta * shape.hP.w;
    shape.wP = view.point_homogeneous_to_world(shape.hP);

    return shape;
  }

 public:
  
  float3 get_radiance(uint gs_id) const
  {
    return texelFetch(radiance_comp_tx, int(gs_id)).rgb;
  }

  
  float get_opacity(uint gs_id) const
  {
    const uint4 shape_data = texelFetch(shape_data_tx, int(gs_id));
    return detail::unpack_gaussian_opacity(shape_data);
  }

  
  PointShape get_point(uint vert_id, ObjectMatrices object, ViewMatrices view) const
  {
    PointShape gs;
    gs.id = vert_id;

    const uint4 shape_data = texelFetch(shape_data_tx, int(vert_id));
    gs.mean = detail::unpack_gaussian_mean(shape_data, infos.splat_mean_range);
    gs.wP = object.point_object_to_world(gs.mean);
    gs.hP = view.point_world_to_homogenous(gs.wP);
    return gs;
  }

  
  SplatShape get_splat(uint vert_id, ObjectMatrices object, ViewMatrices view) const
  {
    return get_splat_implementation(vert_id, object, view);
  }
};

float evaluate_gaussian(float2 x_min_mu, float opacity)
{
  return saturate(exp(-dot(x_min_mu, x_min_mu)) * opacity);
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
