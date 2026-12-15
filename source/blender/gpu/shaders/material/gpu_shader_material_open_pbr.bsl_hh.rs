//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_open_pbr.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_open_pbr.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 332;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: closure/light evaluation and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_material_fresnel.bsl.hh"
#include "gpu_shader_material_open_pbr_util.bsl.hh"

struct Base {
  packed_float3 tint;
  float weight;
  float metalness;
  float diffuse_roughness;
};

float openpbr_specular_ior(const Specular specular, const Coat coat)
{
  float specular_ior = specular.ior;
  if (coat.weight > 0.0f) {

    const float tir_fixed_ratio = (coat.ior > specular_ior) ? (coat.ior / specular_ior) :
                                                              (specular_ior / coat.ior);

    const float ambient_ior = 1.0f;

    specular_ior = mix(specular_ior / ambient_ior, tir_fixed_ratio, coat.weight);
  }

  return openpbr_modulate_ior(specular.weight, specular_ior);
}

float3 openpbr_eval_translucent(KernelGlobals &kg,
                                ShadingData &sd,
                                float3 weight,
                                const Specular specular,
                                const Transmission transmission,
                                const float3 N,
                                const float NV,
                                const bool thin_walled,
                                ClosureReflection &reflection_data)
{
  if (transmission.weight == 0.0f) {
    return weight;
  }

  const bool multiggx = true;
  const float2 bsdf = bsdf_lut(kg, NV, specular.roughness, specular.ior, multiggx);
  float3 R, T;
  if (thin_walled) {

    const float3 C = slab_transmittance_at_angle(transmission.tint, NV, specular.ior);

    T = safe_divide(C * square(bsdf.y), (1.0f - square(bsdf.x * C)));

    R = bsdf.x * (specular.tint + T * C);
  }
  else {

    R = bsdf.x * (specular.tint + square(bsdf.y * transmission.tint));
    T = transmission.tint * bsdf.y;
  }

  weight = openpbr_eval_translucent(
      kg, sd, weight, transmission.weight, R, T, N, specular, thin_walled, reflection_data);

  return weight;
}

float3 openpbr_eval_gloss(const KernelGlobals &kg,
                          const float3 weight,
                          const Specular specular,
                          const float3 N,
                          const float NV,
                          ClosureReflection &reflection_data)
{
  if (specular.ior == 1.0f) {
    return weight;
  }

  const bool multiggx = true;
  const float reflectance = bsdf_lut(kg, NV, specular.roughness, specular.ior, multiggx).x;

  reflection_data.color += weight * reflectance * specular.tint;

  return weight * max(1.0f - reflectance, 0.0f);
}

float hemispherical_albedo(float eta)
{
  float eta_ = (eta < 1.0f) ? 1.0f / eta : eta;

  float nominator = (10893.0f * eta_) - 1438.2f;
  float denominator = (-774.4f * square(eta_)) + (10212.0f * eta_) + 1.0f;
  float albedo = log(nominator / denominator);

  if (eta < 1.0f) {

    albedo = 1.0f - square(eta) * (1.0f - albedo);
  }

  return albedo;
}

float3 openpbr_coat_darkening(const float3 wi,
                              const Base &base,
                              const Coat &coat,
                              const Transmission &transmission,
                              const Specular &specular,
                              const Subsurface &subsurface)
{
  constexpr float3 white = float3(1.0f);
  if (!(coat.weight > 0.0f)) {
    return white;
  }

  if (coat.darkening == 0.0f) {
    return white;
  }

  float3 E_b;
  {
    const float F0 = F0_from_ior(specular.ior);
    const float3 E_glossy = F0 * specular.tint;
    const float3 E_glossy_diffuse = E_glossy + (1.0f - E_glossy) * base.tint;
    const float3 E_opaque = mix(E_glossy_diffuse, subsurface.tint, subsurface.weight);

    const float3 E_translucent = E_glossy + (1.0f - F0) * transmission.tint;
    const float3 E_dielectric = mix(E_opaque, E_translucent, transmission.weight);

    const float3 E_metal = base.tint;
    E_b = mix(E_dielectric, E_metal, base.metalness);
  }

  if (all(equal(E_b, white))) {

    return white;
  }

  float K;
  {

    const float eta_c = coat.ior;

    const float E_F = hemispherical_albedo(eta_c);
    const float K_r = 1.0f - (1.0f - E_F) / square(eta_c);
    const float cos_i = dot(coat.N, wi);
    const float K_s = fresnel_dielectric_cos(cos_i, eta_c);

    const float r = specular.roughness;

    const float r_m = r;

    const float r_d = mix(1.0f, r, F0_from_ior(specular.ior));

    const float r_b = mix(r_d, r_m, base.metalness);

    K = mix(K_s, K_r, r_b);
  }

  const float3 Delta = (1.0f - K) / (1.0f - E_b * K);

  return mix(white, Delta, coat.weight * coat.darkening);
}

[[node]]
void node_bsdf_open_pbr(const float float_weight,
                        const float base_weight,
                        const float4 base_color,
                        const float base_metalness,
                        const float base_diffuse_roughness,
                        const float specular_weight,
                        const float4 specular_color,
                        const float specular_roughness,
                        const float ,
                        const float specular_ior,
                        const float transmission_weight,
                        const float4 transmission_color,
                        const float ,
                        const float4 ,
                        const float ,
                        const float ,
                        const float ,
                        const float subsurface_weight,
                        const float4 subsurface_color,
                        const float subsurface_radius,
                        const float4 subsurface_radius_scale,
                        const float subsurface_scatter_anisotropy,
                        const float coat_weight,
                        const float4 coat_color,
                        const float coat_roughness,
                        const float ,
                        const float coat_ior,
                        const float coat_darkening,
                        const float fuzz_weight,
                        const float4 fuzz_color,
                        const float fuzz_roughness,
                        float emission_luminance,
                        float4 emission_color,
                        const float ,
                        const float ,
                        const float ,
                        float geometry_opacity,
                        const bool geometry_thin_walled,
                        const float3 geometry_normal,
                        const float3 geometry_tangent,
                        const float3 geometry_coat_normal,
                        const float3 ,
                        KernelGlobals &kg,
                        ShadingData &sd,
                        Closure &result)
{

  constexpr float CLOSURE_EPS = 1e-5f;

  Base base;
  base.tint = saturate(base_color.rgb);
  base.weight = saturate(base_weight);
  base.metalness = saturate(base_metalness);
  base.diffuse_roughness = saturate(base_diffuse_roughness);

  Specular specular;
  specular.tint = saturate(specular_color.rgb);
  specular.roughness = saturate(specular_roughness);
  specular.ior = max(specular_ior, CLOSURE_EPS);
  specular.weight = max(specular_weight, 0.0f);

  Transmission transmission;

  transmission.tint = clamp(transmission_color.rgb, float3(CLOSURE_EPS), float3(1.0f));
  transmission.weight = saturate(transmission_weight);

  Subsurface subsurface;
  subsurface.tint = saturate(subsurface_color.rgb);
  subsurface.anisotropy = clamp(subsurface_scatter_anisotropy, -1.0f, 1.0f);
  subsurface.radius = max(subsurface_radius, 0.0f) * saturate(subsurface_radius_scale.rgb);

  subsurface.radius *= 4.0f * M_PI;
  subsurface.weight = saturate(subsurface_weight);

  Coat coat;
  coat.tint = saturate(coat_color.rgb);
  coat.roughness = saturate(coat_roughness);
  coat.N = normalize_fallback(geometry_coat_normal, sd.N);
  coat.ior = max(coat_ior, CLOSURE_EPS);
  coat.weight = saturate(coat_weight);
  coat.darkening = saturate(coat_darkening);

  Fuzz fuzz;
  fuzz.tint = saturate(fuzz_color.rgb);
  fuzz.roughness = saturate(fuzz_roughness);
  fuzz.weight = saturate(fuzz_weight);

  emission_luminance = max(emission_luminance, 0.0f);
  emission_color = max(emission_color, float4(0.0f));

  geometry_opacity = saturate(geometry_opacity);
  const float3 N = normalize_fallback(geometry_normal, sd.N);
  [[maybe_unused]] float3 T = geometry_tangent;

  base.tint = base.weight * base.tint;
  specular.ior = openpbr_specular_ior(specular, coat);
  const float3 V = coordinate_impl(kg, sd, sd.P, sd.N).incoming;
  const float NV = dot(N, V);
  const bool multiggx = true;

  float3 weight = float3(float_weight);
  ClosureDiffuse diffuse_data = {.color = float3(0.0f), .N = N};
  ClosureReflection reflection_data = {
      .color = float3(0.0f), .N = N, .roughness = specular.roughness};
  ClosureOrenNayar oren_nayar_data = {
      .color = float3(0.0f), .N = N, .roughness = base.diffuse_roughness};

  weight = openpbr_eval_transparency(kg, sd, weight, geometry_opacity);
  weight = openpbr_eval_fuzz(kg, sd, weight, coat, fuzz, N, V);
  weight = openpbr_eval_coat(kg, sd, weight, coat, V);
  weight = openpbr_eval_emission(kg, sd, weight, emission_color.rgb, emission_luminance);
  weight *= openpbr_coat_darkening(V, base, coat, transmission, specular, subsurface);
  weight = openpbr_eval_metal(
      kg, weight, base.tint, specular, base.metalness, NV, multiggx, reflection_data);
  reflection_data.color *= saturate(specular.weight);
  weight = openpbr_eval_translucent(
      kg, sd, weight, specular, transmission, N, NV, geometry_thin_walled, reflection_data);
  weight = openpbr_eval_gloss(kg, weight, specular, N, NV, reflection_data);
  weight = openpbr_eval_subsurface(
      kg, sd, weight, subsurface, geometry_thin_walled, N, NV, diffuse_data, oren_nayar_data);
  openpbr_eval_diffuse(kg, sd, weight, base.tint, NV, diffuse_data, oren_nayar_data);

  closure_eval(kg, sd, reflection_data);

  result = closure_default();
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_material_fresnel.bsl.hh",
    "gpu_shader_material_open_pbr_util.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[
    "Base",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "maybe_unused",
    "node",
];
pub const STAGES: &[&str] = &[
    "node",
];
pub const BINDINGS: &[&str] = &[];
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
    FunctionDesc { name: "openpbr_specular_ior", return_type: "float", params: "const Specular specular, const Coat coat", attributes: "" },
    FunctionDesc { name: "hemispherical_albedo", return_type: "float", params: "float eta", attributes: "" },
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

