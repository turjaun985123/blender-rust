//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_interface.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_interface.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 516;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: closure/light evaluation and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_codegen_lib.bsl.hh"

#pragma runtime_generated

struct Closure {};
Closure closure_default()
{
  return {};
}

enum eObjectInfoFlag : uint32_t {
  OBJECT_SELECTED = (1u << 0u),
  OBJECT_FROM_DUPLI = (1u << 1u),
  OBJECT_FROM_SET = (1u << 2u),
  OBJECT_ACTIVE = (1u << 3u),
  OBJECT_NEGATIVE_SCALE = (1u << 4u),
  OBJECT_HOLDOUT = (1u << 5u),

  OBJECT_ACTIVE_EDIT_MODE = (1u << 6u),

  OBJECT_NO_INFO = ~OBJECT_HOLDOUT
};

enum RayPipelineType : uint32_t {
  RAY_TYPE_CAMERA,
  RAY_TYPE_SHADOW,
  RAY_TYPE_DIFFUSE,
  RAY_TYPE_GLOSSY,
};

struct ViewMatrices {
  float4x4 viewmat;
  float4x4 viewinv;
  float4x4 winmat;
  float4x4 wininv;
};

struct ObjectMatrices {
  float4x4 model;
  float4x4 model_inverse;
};

struct ObjectInfos {
  float4 ob_color;
  uint index;
  float random;
  eObjectInfoFlag flag;
};

struct ShadingData {

  float4 frag_co;

  packed_float3 P;

  packed_float3 N;

  packed_float3 Ni;

  packed_float3 Ng;

  packed_float3 curve_T, curve_B, curve_N;

  packed_float2 barycentric_coords;
  packed_float3 barycentric_dists;

  float hair_diameter;

  int hair_strand_id;

  packed_float3 point_position;
  float point_radius;
  int point_id;

  float ray_depth;
  float ray_length;
  uchar ray_type;

  bool is_strand;

  bool front_facing;

  float holdout;
};

struct KernelGlobals {

  [[push_constant]] int dummy_;

  ViewMatrices view_matrices_get(const ShadingData & )
  {
    return {};
  }

  ViewMatrices camera_matrices_get(const ShadingData & )
  {
    return {};
  }

  ObjectMatrices object_matrices_get(const ShadingData & )
  {
    return {};
  }

  ObjectInfos object_infos_get(const ShadingData & )
  {
    return {};
  }

  ObjectMatrices light_matrices_get(int )
  {
    return {};
  }
};

Closure closure_add(Closure , Closure )
{
  return {};
}
Closure closure_mix(Closure , Closure , float )
{
  return {};
}
Closure closure_eval(KernelGlobals & , ShadingData & , ClosureDiffuse )
{
  return {};
}
Closure closure_eval(KernelGlobals & , ShadingData & , ClosureOrenNayar )
{
  return {};
}
Closure closure_eval(KernelGlobals & , ShadingData & , ClosureSubsurface )
{
  return {};
}
Closure closure_eval(KernelGlobals & ,
                     ShadingData & ,
                     ClosureTranslucent )
{
  return {};
}
Closure closure_eval(KernelGlobals & ,
                     ShadingData & ,
                     ClosureReflection )
{
  return {};
}
Closure closure_eval(KernelGlobals & ,
                     ShadingData & ,
                     ClosureRefraction )
{
  return {};
}
Closure closure_eval(KernelGlobals & ,
                     ShadingData & ,
                     ClosureThinRefraction )
{
  return {};
}
Closure closure_eval(KernelGlobals & , ShadingData & , ClosureEmission )
{
  return {};
}
Closure closure_eval(KernelGlobals & ,
                     ShadingData & ,
                     ClosureTransparency )
{
  return {};
}
Closure closure_eval(KernelGlobals & ,
                     ShadingData & ,
                     ClosureVolumeScatter )
{
  return {};
}
Closure closure_eval(KernelGlobals & ,
                     ShadingData & ,
                     ClosureVolumeAbsorption )
{
  return {};
}
Closure closure_eval(KernelGlobals & , ShadingData & , ClosureHair )
{
  return {};
}
Closure closure_eval(KernelGlobals & ,
                     ShadingData & ,
                     ClosureReflection ,
                     ClosureRefraction )
{
  return {};
}
Closure closure_eval(KernelGlobals & ,
                     ShadingData & ,
                     ClosureDiffuse ,
                     ClosureReflection )
{
  return {};
}
Closure closure_eval(KernelGlobals & ,
                     ShadingData & ,
                     ClosureReflection ,
                     ClosureReflection )
{
  return {};
}
Closure closure_eval(KernelGlobals & ,
                     ShadingData & ,
                     ClosureVolumeScatter ,
                     ClosureVolumeAbsorption ,
                     ClosureEmission )
{
  return {};
}
Closure closure_eval(KernelGlobals & ,
                     ShadingData & ,
                     ClosureDiffuse ,
                     ClosureReflection ,
                     ClosureReflection )
{
  return {};
}
Closure closure_eval(KernelGlobals & , ShadingData & , ClosureSheen )
{
  return {};
}

float4 closure_to_rgba(KernelGlobals & , ShadingData & , Closure )
{
  return float4(0);
}

template<typename T> float3 F_brdf_single_scatter(float3 , float3 , T )
{
  return float3(0);
}

template<typename T> float3 F_brdf_multi_scatter(float3 , float3 , T )
{
  return float3(0);
}

void brdf_f82_tint_lut(const KernelGlobals & ,
                       float3 ,
                       float3 ,
                       float ,
                       float ,
                       bool ,
                       float3 & )
{
}

void bsdf_lut(const KernelGlobals & ,
              float3 ,
              float3 ,
              float3 ,
              float ,
              float ,
              float ,
              bool ,
              float3 & ,
              float3 & )
{
}

float2 bsdf_lut(const KernelGlobals & ,
                float ,
                float ,
                float ,
                bool )
{
  return float2(0);
}

float3 brdf_lut(KernelGlobals & ,
                float3 ,
                float3 ,
                float ,
                float ,
                bool )
{
  return float3(0.0f);
}

float3 oren_nayar_lut(const KernelGlobals & ,
                      const float3 ,
                      const float ,
                      const float )
{
  return float3(0.0f);
}

float sheen_albedo(const KernelGlobals & ,
                   const float ,
                   const float )
{
  return 0.0f;
}

float f0_from_ior(float )
{
  return 0.0f;
}

float F0_from_ior(float )
{
  return 0.0f;
}

struct Coordinates {
  float3 camera;
  float3 screen;
  float3 reflect;
  float3 incoming;
};

Coordinates coordinate_impl(KernelGlobals & ,
                            const ShadingData & ,
                            float3 ,
                            float3 )
{
  return {};
}

float ambient_occlusion_eval(const KernelGlobals & ,
                             const ShadingData & ,
                             float3 ,
                             float ,
                             float ,
                             float )
{
  return 0.0f;
}

float4 attr_load_color_post(KernelGlobals & , float4 attr)
{
  return attr;
}
float attr_load_temperature_post(KernelGlobals & , float attr)
{
  return attr;
}

float4 attr_load_uniform(KernelGlobals & ,
                         const ShadingData & ,
                         float4 ,
                         uint )
{
  return float4(0);
}
float4 node_attribute_layer_impl(KernelGlobals & , const uint )
{
  return float4(0);
}
float4 node_attribute_light_impl(KernelGlobals & , int , uint )
{
  return float4(0);
}
bool node_attribute_light_is_sun_impl(KernelGlobals & , int )
{
  return false;
}
bool node_attribute_light_is_point_impl(KernelGlobals & , int )
{
  return false;
}
bool node_attribute_light_is_spot_impl(KernelGlobals & , int )
{
  return false;
}
bool node_attribute_light_is_area_impl(KernelGlobals & , int )
{
  return false;
}
float node_attribute_light_cutoff_distance_impl(KernelGlobals & , int )
{
  return float(0);
}

void scene_time_uniforms(KernelGlobals & , float & , float & ) {}

void node_shadow_raycast_impl(KernelGlobals & ,
                              const ShadingData & ,
                              int ,
                              float3 ,
                              float ,
                              float4 & )
{
}

void node_light_accumulation_impl(KernelGlobals & ,
                                  ShadingData & ,
                                  int ,
                                  float3 ,
                                  float3 ,
                                  float3 ,
                                  float3 ,
                                  float3 ,
                                  float3 ,
                                  float ,
                                  Closure & )
{
}

void node_light_info_impl(KernelGlobals & ,
                          const int ,
                          float4 & ,
                          float & ,
                          float3 & )
{
}

void node_light_evaluation_common_impl(KernelGlobals & ,
                                       int ,
                                       float3 ,
                                       float3 & ,
                                       float & ,
                                       float & )
{
}

template<bool use_diffuse>
void node_light_evaluation_impl(KernelGlobals & ,
                                const ShadingData & ,
                                int ,
                                float3 ,
                                float3 ,
                                float ,
                                float & )
{
}

template void node_light_evaluation_impl<true>(
    KernelGlobals &, const ShadingData &, int, float3, float3, float, float &);
template void node_light_evaluation_impl<false>(
    KernelGlobals &, const ShadingData &, int, float3, float3, float, float &);

void raycast_eval(KernelGlobals & ,
                  const ShadingData & ,
                  float3 ,
                  float3 ,
                  float ,
                  bool ,
                  bool & ,
                  bool & ,
                  float & ,
                  float3 & ,
                  float3 & )
{
}

float texture_lod_bias_get(KernelGlobals & )
{
  return 0.0f;
}

float derivative_scale_get(KernelGlobals & )
{
  return 1.0f;
}

void output_aov(KernelGlobals & ,
                int2 ,
                float4 ,
                float ,
                uint ,
                float ,
                eObjectInfoFlag )
{
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_codegen_lib.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[
    "Closure",
    "Coordinates",
    "KernelGlobals",
    "ObjectInfos",
    "ObjectMatrices",
    "ShadingData",
    "ViewMatrices",
    "as",
];
pub const ENUMS: &[&str] = &[
    "RayPipelineType",
    "eObjectInfoFlag",
];
pub const ATTRIBUTES: &[&str] = &[
    "push_constant",
];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[
    "[[push_constant]] int dummy_;",
];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[];

/// One declared function in the embedded source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDesc {
    pub name: &'static str,
    pub return_type: &'static str,
    pub params: &'static str,
    pub attributes: &'static str,
}

pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "closure_default", return_type: "Closure", params: "", attributes: "" },
    FunctionDesc { name: "view_matrices_get", return_type: "ViewMatrices", params: "const ShadingData &", attributes: "" },
    FunctionDesc { name: "camera_matrices_get", return_type: "ViewMatrices", params: "const ShadingData &", attributes: "" },
    FunctionDesc { name: "object_matrices_get", return_type: "ObjectMatrices", params: "const ShadingData &", attributes: "" },
    FunctionDesc { name: "object_infos_get", return_type: "ObjectInfos", params: "const ShadingData &", attributes: "" },
    FunctionDesc { name: "light_matrices_get", return_type: "ObjectMatrices", params: "int", attributes: "" },
    FunctionDesc { name: "closure_add", return_type: "Closure", params: "Closure , Closure", attributes: "" },
    FunctionDesc { name: "closure_mix", return_type: "Closure", params: "Closure , Closure , float", attributes: "" },
    FunctionDesc { name: "closure_eval", return_type: "Closure", params: "KernelGlobals & , ShadingData & , ClosureDiffuse", attributes: "" },
    FunctionDesc { name: "closure_to_rgba", return_type: "float4", params: "KernelGlobals & , ShadingData & , Closure", attributes: "" },
    FunctionDesc { name: "f0_from_ior", return_type: "float", params: "float", attributes: "" },
    FunctionDesc { name: "F0_from_ior", return_type: "float", params: "float", attributes: "" },
    FunctionDesc { name: "attr_load_color_post", return_type: "float4", params: "KernelGlobals & , float4 attr", attributes: "" },
    FunctionDesc { name: "attr_load_temperature_post", return_type: "float", params: "KernelGlobals & , float attr", attributes: "" },
    FunctionDesc { name: "node_attribute_layer_impl", return_type: "float4", params: "KernelGlobals & , const uint", attributes: "" },
    FunctionDesc { name: "node_attribute_light_impl", return_type: "float4", params: "KernelGlobals & , int , uint", attributes: "" },
    FunctionDesc { name: "node_attribute_light_is_sun_impl", return_type: "bool", params: "KernelGlobals & , int", attributes: "" },
    FunctionDesc { name: "node_attribute_light_is_point_impl", return_type: "bool", params: "KernelGlobals & , int", attributes: "" },
    FunctionDesc { name: "node_attribute_light_is_spot_impl", return_type: "bool", params: "KernelGlobals & , int", attributes: "" },
    FunctionDesc { name: "node_attribute_light_is_area_impl", return_type: "bool", params: "KernelGlobals & , int", attributes: "" },
    FunctionDesc { name: "node_attribute_light_cutoff_distance_impl", return_type: "float", params: "KernelGlobals & , int", attributes: "" },
    FunctionDesc { name: "texture_lod_bias_get", return_type: "float", params: "KernelGlobals &", attributes: "" },
    FunctionDesc { name: "derivative_scale_get", return_type: "float", params: "KernelGlobals &", attributes: "" },
];

/// CPU mirror helpers shared by the shader math in this file.
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn saturate(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn stepf(edge: f32, x: f32) -> f32 { if x < edge { 0.0 } else { 1.0 } }
pub fn smoothstepf(e0: f32, e1: f32, x: f32) -> f32 {
    let t = saturate((x - e0) / (e1 - e0));
    t * t * (3.0 - 2.0 * t)
}
pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
pub fn dot3(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn length3(a: Vec3) -> f32 { dot3(a, a).sqrt() }
pub fn normalize3(a: Vec3) -> Vec3 {
    let l = length3(a);
    if l == 0.0 { [0.0; 3] } else { [a[0]/l, a[1]/l, a[2]/l] }
}
pub fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn mix3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}
pub fn mix4(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t), mixf(a[3],b[3],t)]
}
/// Look up a declared function descriptor by name.
pub fn function_named(name: &str) -> Option<&'static FunctionDesc> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
/// Whether the embedded source declares the given stage attribute.
pub fn has_stage(stage: &str) -> bool { STAGES.contains(&stage) }


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_source_present() {
        assert!(!SHADER_SOURCE.trim().is_empty());
        assert!(ORIGINAL_LINES > 0);
    }

    #[test]
    fn cpu_helpers_behave() {
        assert_eq!(clampf(2.0, 0.0, 1.0), 1.0);
        assert_eq!(mixf(0.0, 10.0, 0.25), 2.5);
        assert_eq!(stepf(0.5, 0.5), 1.0);
        assert!((smoothstepf(0.0, 1.0, 0.5) - 0.5).abs() < 1e-6);
        assert!((length3([3.0, 4.0, 0.0]) - 5.0).abs() < 1e-6);
        assert_eq!(cross3([1.0,0.0,0.0],[0.0,1.0,0.0]), [0.0,0.0,1.0]);
    }

    #[test]
    fn descriptors_consistent() {
        for f in FUNCTIONS {
            assert!(!f.name.is_empty());
            assert!(function_named(f.name).is_some());
        }
        for s in STAGES {
            assert!(has_stage(s));
        }
    }
}

