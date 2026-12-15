//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_codegen_lib.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_codegen_lib.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 354;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: closure/light evaluation and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"
#include "gpu_shader_math_vector_compare.bsl.hh"
#include "gpu_shader_math_vector_reduce.bsl.hh"

float3 calc_barycentric_distances(float3 pos0, float3 pos1, float3 pos2)
{
  float3 edge21 = pos2 - pos1;
  float3 edge10 = pos1 - pos0;
  float3 edge02 = pos0 - pos2;
  float3 d21 = normalize(edge21);
  float3 d10 = normalize(edge10);
  float3 d02 = normalize(edge02);

  float3 dists;
  float d = dot(d21, edge02);
  dists.x = sqrt(dot(edge02, edge02) - d * d);
  d = dot(d02, edge10);
  dists.y = sqrt(dot(edge10, edge10) - d * d);
  d = dot(d10, edge21);
  dists.z = sqrt(dot(edge21, edge21) - d * d);
  return dists;
}

float2 calc_barycentric_co(int vertid)
{
  float2 bary;
  bary.x = float((vertid % 3) == 0);
  bary.y = float((vertid % 3) == 1);
  return bary;
}

#define float_from_float4(v, luminance_coefficients) dot(v.rgb, luminance_coefficients)
#define float_from_float3(v) ((v.r + v.g + v.b) * (1.0f / 3.0f))
#define float_from_float2(v) ((v.x + v.y) * (1.0f / 2.0f))
#define float_from_int(v) float(v)
#define float_from_bool(v) float(v)

#define float2_from_float4(v) v.xy
#define float2_from_float3(v) v.xy
#define float2_from_float(v) float2(v)
#define float2_from_int(v) float2(float(v))
#define float2_from_bool(v) float2(float(v))

#define float3_from_float4(v) v.rgb
#define float3_from_float2(v) float3(v.xy, 0.0f)
#define float3_from_float(v) float3(v)
#define float3_from_int(v) float3(float(v))
#define float3_from_bool(v) float3(float(v))

#define float4_from_float3(v) float4(v, 1.0f)
#define float4_from_float2(v) float4(v.xy, 0.0f, 1.0f)
#define float4_from_float(v) float4(float3(v), 1.0f)
#define float4_from_int(v) float4(float3(float(v)), 1.0f)
#define float4_from_bool(v) float4(float3(float(v)), 1.0f)

#define int_from_float(v) int(v)
#define int_from_bool(v) int(v)
#define int_from_float2(v) int(float_from_float2(v))
#define int_from_float3(v) int_from_float(float_from_float3(v))

#define int_from_float4(v, luminance_coefficients) int(dot(v.rgb, luminance_coefficients))

#define bool_from_float(v) ((v) > 0.0f)
#define bool_from_int(v) ((v) > 0)
#define bool_from_float2(v) (!is_zero(v))
#define bool_from_float3(v) (!is_zero(v))

#define bool_from_float4(v, luminance_coefficients) (dot(v.rgb, luminance_coefficients) > 0.0f)

#ifdef GPU_FRAGMENT_SHADER
#  define FrontFacing gl_FrontFacing
#else
#  undef FrontFacing
#  define FrontFacing true
#endif

enum ClosureType : uchar {
  CLOSURE_NONE_ID = 0u,

  CLOSURE_BSDF_DIFFUSE_ID = 1u,
  CLOSURE_BSDF_OREN_NAYAR_ID = 2u,
  CLOSURE_BSDF_SHEEN_ID = 4u,

  CLOSURE_BSDF_TRANSLUCENT_ID = 6u,

  CLOSURE_BSDF_MICROFACET_GGX_REFLECTION_ID = 7u,

  CLOSURE_BSDF_MICROFACET_GGX_REFRACTION_ID = 12u,
  CLOSURE_BSDF_THIN_GLASS_TRANSMISSION_ID = 13u,

  CLOSURE_BSSRDF_BURLEY_ID = 15u,
};

struct ClosureUndetermined {
  packed_float3 color;
  packed_float3 N;
  ClosureType type;

  packed_float4 data;

  float weight() const
  {
    return reduce_add(abs(color));
  }
};

bool closure_has_transmission(const ClosureType closure)
{
  return closure == CLOSURE_BSDF_TRANSLUCENT_ID ||
         closure == CLOSURE_BSDF_MICROFACET_GGX_REFRACTION_ID ||
         closure == CLOSURE_BSDF_THIN_GLASS_TRANSMISSION_ID;
}

ClosureUndetermined closure_new(ClosureType type)
{
  ClosureUndetermined cl;
  cl.type = type;
  return cl;
}

struct ClosureOcclusion {
  packed_float3 N;
};

struct ClosureDiffuse {
  packed_float3 color;
  packed_float3 N;
};

struct ClosureSubsurface {
  packed_float3 color;
  packed_float3 N;
  packed_float3 sss_radius;
};

struct ClosureTranslucent {
  packed_float3 color;
  packed_float3 N;
};

struct ClosureReflection {
  packed_float3 color;
  packed_float3 N;
  float roughness;
};

struct ClosureRefraction {
  packed_float3 color;
  packed_float3 N;
  float roughness;
  float ior;
};

struct ClosureHair {
  packed_float3 color;
  packed_float3 T;
  float offset;
  packed_float2 roughness;
};

struct ClosureVolumeScatter {
  packed_float3 scattering;
  float anisotropy;
};

struct ClosureVolumeAbsorption {
  packed_float3 absorption;
};

struct ClosureEmission {
  packed_float3 emission;
};

struct ClosureTransparency {
  packed_float3 transmittance;
  float holdout;
};

struct ClosureThinRefraction {
  packed_float3 color;
  packed_float3 N;
  float roughness;
};

struct ClosureOrenNayar {
  packed_float3 color;
  packed_float3 N;
  float roughness;
};

struct ClosureSheen {
  packed_float3 color;
  packed_float3 N;
  float roughness;
};

ClosureDiffuse to_closure_diffuse(ClosureUndetermined cl)
{
  ClosureDiffuse closure;
  closure.N = cl.N;
  closure.color = cl.color;
  return closure;
}

ClosureSubsurface to_closure_subsurface(ClosureUndetermined cl)
{
  ClosureSubsurface closure;
  closure.N = cl.N;
  closure.color = cl.color;
  closure.sss_radius = cl.data.xyz;
  return closure;
}

ClosureTranslucent to_closure_translucent(ClosureUndetermined cl)
{
  ClosureTranslucent closure;
  closure.N = cl.N;
  closure.color = cl.color;
  return closure;
}

ClosureReflection to_closure_reflection(ClosureUndetermined cl)
{
  ClosureReflection closure;
  closure.N = cl.N;
  closure.color = cl.color;
  closure.roughness = cl.data.x;
  return closure;
}

ClosureRefraction to_closure_refraction(ClosureUndetermined cl)
{
  ClosureRefraction closure;
  closure.N = cl.N;
  closure.color = cl.color;
  closure.roughness = cl.data.x;
  closure.ior = cl.data.y;
  return closure;
}

ClosureThinRefraction to_closure_thin_refraction(ClosureUndetermined cl)
{
  ClosureThinRefraction closure;
  closure.N = cl.N;
  closure.color = cl.color;
  closure.roughness = cl.data.x;
  return closure;
}

ClosureOrenNayar to_closure_oren_nayar(ClosureUndetermined cl)
{
  ClosureOrenNayar closure;
  closure.N = cl.N;
  closure.color = cl.color;
  closure.roughness = cl.data.x;
  return closure;
}

ClosureSheen to_closure_sheen(ClosureUndetermined cl)
{
  ClosureSheen closure;
  closure.N = cl.N;
  closure.color = cl.color;
  closure.roughness = cl.data.x;
  return closure;
}

float g_derivative_filter_width = 0.0f;

int g_derivative_flag = 0;

float3 dF_impl([[maybe_unused]] float3 v)
{
#ifndef GPU_FRAGMENT_SHADER
  return float3(0.0f);
#elif defined(GPU_FAST_DERIVATIVE)
  return float3(0.0f);
#else
  if (g_derivative_flag > 0) {
    return gpu_dfdx(v) * g_derivative_filter_width;
  }
  else if (g_derivative_flag < 0) {
    return gpu_dfdy(v) * g_derivative_filter_width;
  }
  return float3(0.0f);
#endif
}

void dF_branch([[maybe_unused]] float fn, [[maybe_unused]] float filter_width, float2 &result)
{
#ifndef GPU_FRAGMENT_SHADER
  result = float2(0.0f);
#elif defined(GPU_FAST_DERIVATIVE)

#else
#endif
}

void dF_branch_incomplete([[maybe_unused]] float fn,
                          [[maybe_unused]] float filter_width,
                          float2 &result)
{
#ifndef GPU_FRAGMENT_SHADER
  result = float2(0.0f);
#elif defined(GPU_FAST_DERIVATIVE)

#endif
}

#if defined(GPU_FRAGMENT_SHADER) && !defined(GPU_FAST_DERIVATIVE)
#  define dF_branch(fn, filter_width, result) \
    if (true) { \
      g_derivative_filter_width = filter_width * derivative_scale_get(kg); \
      g_derivative_flag = 1; \
      result.x = (fn); \
      g_derivative_flag = -1; \
      result.y = (fn); \
      g_derivative_flag = 0; \
      result -= float2((fn)); \
    }

#  define dF_branch_incomplete(fn, filter_width, result) \
    if (true) { \
      g_derivative_filter_width = filter_width * derivative_scale_get(kg); \
      g_derivative_flag = 1; \
      result.x = (fn); \
      g_derivative_flag = -1; \
      result.y = (fn); \
      g_derivative_flag = 0; \
    }
#endif
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
    "gpu_shader_math_vector_compare.bsl.hh",
    "gpu_shader_math_vector_reduce.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[
    "ClosureDiffuse",
    "ClosureEmission",
    "ClosureHair",
    "ClosureOcclusion",
    "ClosureOrenNayar",
    "ClosureReflection",
    "ClosureRefraction",
    "ClosureSheen",
    "ClosureSubsurface",
    "ClosureThinRefraction",
    "ClosureTranslucent",
    "ClosureTransparency",
    "ClosureUndetermined",
    "ClosureVolumeAbsorption",
    "ClosureVolumeScatter",
];
pub const ENUMS: &[&str] = &[
    "ClosureType",
];
pub const ATTRIBUTES: &[&str] = &[
    "maybe_unused",
];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[
    "#define float_from_float4(v, luminance_coefficients) dot(v.rgb, luminance_coefficients)",
    "#define float_from_float3(v) ((v.r + v.g + v.b) * (1.0f / 3.0f))",
    "#define float_from_float2(v) ((v.x + v.y) * (1.0f / 2.0f))",
    "#define float_from_int(v) float(v)",
    "#define float_from_bool(v) float(v)",
    "#define float2_from_float4(v) v.xy",
    "#define float2_from_float3(v) v.xy",
    "#define float2_from_float(v) float2(v)",
    "#define float2_from_int(v) float2(float(v))",
    "#define float2_from_bool(v) float2(float(v))",
    "#define float3_from_float4(v) v.rgb",
    "#define float3_from_float2(v) float3(v.xy, 0.0f)",
    "#define float3_from_float(v) float3(v)",
    "#define float3_from_int(v) float3(float(v))",
    "#define float3_from_bool(v) float3(float(v))",
    "#define float4_from_float3(v) float4(v, 1.0f)",
    "#define float4_from_float2(v) float4(v.xy, 0.0f, 1.0f)",
    "#define float4_from_float(v) float4(float3(v), 1.0f)",
    "#define float4_from_int(v) float4(float3(float(v)), 1.0f)",
    "#define float4_from_bool(v) float4(float3(float(v)), 1.0f)",
    "#define int_from_float(v) int(v)",
    "#define int_from_bool(v) int(v)",
    "#define int_from_float2(v) int(float_from_float2(v))",
    "#define int_from_float3(v) int_from_float(float_from_float3(v))",
    "#define int_from_float4(v, luminance_coefficients) int(dot(v.rgb, luminance_coefficients))",
    "#define bool_from_float(v) ((v) > 0.0f)",
    "#define bool_from_int(v) ((v) > 0)",
    "#define bool_from_float2(v) (!is_zero(v))",
    "#define bool_from_float3(v) (!is_zero(v))",
    "#define bool_from_float4(v, luminance_coefficients) (dot(v.rgb, luminance_coefficients) > 0.0f)",
];

/// One declared function in the embedded source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDesc {
    pub name: &'static str,
    pub return_type: &'static str,
    pub params: &'static str,
    pub attributes: &'static str,
}

pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "calc_barycentric_distances", return_type: "float3", params: "float3 pos0, float3 pos1, float3 pos2", attributes: "" },
    FunctionDesc { name: "calc_barycentric_co", return_type: "float2", params: "int vertid", attributes: "" },
    FunctionDesc { name: "weight", return_type: "float", params: "", attributes: "" },
    FunctionDesc { name: "closure_has_transmission", return_type: "bool", params: "const ClosureType closure", attributes: "" },
    FunctionDesc { name: "closure_new", return_type: "ClosureUndetermined", params: "ClosureType type", attributes: "" },
    FunctionDesc { name: "to_closure_diffuse", return_type: "ClosureDiffuse", params: "ClosureUndetermined cl", attributes: "" },
    FunctionDesc { name: "to_closure_subsurface", return_type: "ClosureSubsurface", params: "ClosureUndetermined cl", attributes: "" },
    FunctionDesc { name: "to_closure_translucent", return_type: "ClosureTranslucent", params: "ClosureUndetermined cl", attributes: "" },
    FunctionDesc { name: "to_closure_reflection", return_type: "ClosureReflection", params: "ClosureUndetermined cl", attributes: "" },
    FunctionDesc { name: "to_closure_refraction", return_type: "ClosureRefraction", params: "ClosureUndetermined cl", attributes: "" },
    FunctionDesc { name: "to_closure_thin_refraction", return_type: "ClosureThinRefraction", params: "ClosureUndetermined cl", attributes: "" },
    FunctionDesc { name: "to_closure_oren_nayar", return_type: "ClosureOrenNayar", params: "ClosureUndetermined cl", attributes: "" },
    FunctionDesc { name: "to_closure_sheen", return_type: "ClosureSheen", params: "ClosureUndetermined cl", attributes: "" },
    FunctionDesc { name: "dF_impl", return_type: "float3", params: "[[maybe_unused]] float3 v", attributes: "" },
    FunctionDesc { name: "dF_branch", return_type: "void", params: "[[maybe_unused]] float fn, [[maybe_unused]] float filter_width, float2 &result", attributes: "" },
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

