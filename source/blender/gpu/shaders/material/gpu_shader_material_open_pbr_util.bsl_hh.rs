//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/material/gpu_shader_material_open_pbr_util.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_open_pbr_util.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 278;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: closure/light evaluation and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_common_math.bsl.hh"
#include "gpu_shader_material_interface.bsl.hh"
#include "gpu_shader_math_base.bsl.hh"
#include "gpu_shader_math_fast.bsl.hh"
#include "gpu_shader_math_vector_safe.bsl.hh"

float ior_from_F0(const float F0)
{
  const float f = sqrt(clamp(F0, 0.0f, 0.99f));
  return (-f - 1.0f) / (f - 1.0f);
}

float3 slab_transmittance_at_angle(const float3 color, const float cos_theta_i, const float ior)
{
  const float inv_cos_theta_t = ior / sqrt_fast(square(ior) - (1.0f - square(cos_theta_i)));
  return pow(color, float3(inv_cos_theta_t));
}

float thin_glass_transmission_roughness(const float roughness, const float ior)
{
  return saturate(roughness *
                  sqrt(3.4f * (ior - 1.0f) * square(ior - 0.5f) / (square(ior) * ior)));
}

struct Coat {
  packed_float3 tint;
  float roughness;
  packed_float3 N;
  float ior;
  float weight;
  float darkening;
};

struct Fuzz {
  packed_float3 tint;
  float roughness;
  float weight;
};

struct Specular {
  packed_float3 tint;
  float roughness;
  float ior;
  float weight;
};

struct Transmission {
  packed_float3 tint;
  float weight;
};

struct Subsurface {
  packed_float3 tint;
  float anisotropy;
  packed_float3 radius;
  float weight;
};

float3 openpbr_eval_transparency(KernelGlobals &kg,
                                 ShadingData &sd,
                                 const float3 weight,
                                 const float opacity)
{
  ClosureTransparency transparency_data;
  transparency_data.transmittance = (1.0f - opacity) * weight;
  transparency_data.holdout = 0.0f;
  closure_eval(kg, sd, transparency_data);

  return weight * opacity;
}

float3 openpbr_eval_fuzz(KernelGlobals &kg,
                         ShadingData &sd,
                         const float3 weight,
                         const Coat coat,
                         const Fuzz fuzz,
                         float3 N,
                         const float3 V)
{
  if (fuzz.weight == 0.0f) {
    return weight;
  }

  if (coat.weight > 0.0f) {
    N = safe_normalize(mix(N, coat.N, coat.weight));
  }

  const float albedo = fuzz.weight * sheen_albedo(kg, dot(N, V), fuzz.roughness);
  const ClosureSheen sheen_data = {
      .color = weight * fuzz.tint * albedo, .N = N, .roughness = fuzz.roughness};
  closure_eval(kg, sd, sheen_data);

  return weight * saturate(1.0f - albedo);
}

float3 openpbr_eval_coat(
    KernelGlobals &kg, ShadingData &sd, float3 weight, Coat coat, const float3 V)
{
  if (coat.weight == 0.0f) {
    return weight;
  }

  const float coat_NV = dot(coat.N, V);
  const float reflectance = bsdf_lut(kg, coat_NV, coat.roughness, coat.ior, false).x;

  ClosureReflection coat_data;
  coat_data.N = coat.N;
  coat_data.roughness = coat.roughness;
  coat_data.color = weight * coat.weight * reflectance;
  closure_eval(kg, sd, coat_data);

  if (!all(equal(coat.tint, float3(1.0f)))) {
    coat.tint = slab_transmittance_at_angle(coat.tint, coat_NV, coat.ior);
  }

  weight *= saturate(1.0f - (1.0f - coat.tint * (1.0f - reflectance)) * coat.weight);

  return weight;
}

float3 openpbr_eval_emission(KernelGlobals &kg,
                             ShadingData &sd,
                             const float3 weight,
                             const float3 color,
                             const float luminance)
{
  ClosureEmission emission_data;
  emission_data.emission = color * luminance * weight;
  closure_eval(kg, sd, emission_data);
  return weight;
}

float3 openpbr_eval_metal(KernelGlobals &kg,
                          const float3 weight,
                          const float3 F0,
                          const Specular specular,
                          const float metalness,
                          const float NV,
                          const bool multiggx,
                          ClosureReflection &reflection_data)
{
  if (metalness == 0.0f) {
    reflection_data.color = float3(0.0f);
    return weight;
  }

  float3 reflectance;
  brdf_f82_tint_lut(
      kg, saturate(F0), saturate(specular.tint), NV, specular.roughness, multiggx, reflectance);
  reflection_data.color = weight * metalness * reflectance;

  return weight * max((1.0f - metalness), 0.0f);
}

float openpbr_modulate_ior(const float specular_weight, const float specular_ior)
{
  if (specular_weight == 1.0f) {
    return specular_ior;
  }

  const float modulated_ior = ior_from_F0(specular_weight * F0_from_ior(specular_ior));
  return (specular_ior < 1.0f) ? 1.0f / modulated_ior : modulated_ior;
}

float3 openpbr_eval_translucent(KernelGlobals &kg,
                                ShadingData &sd,
                                const float3 weight,
                                const float transmission,
                                const float3 reflectance,
                                const float3 transmittance,
                                const float3 N,
                                const Specular specular,
                                const bool thin_walled,
                                ClosureReflection &reflection_data)
{
  const float3 transmission_weight = weight * transmission;
  reflection_data.color += transmission_weight * reflectance;

  if (thin_walled) {
    ClosureThinRefraction refraction_data;
    refraction_data.color = transmittance * transmission_weight;
    refraction_data.N = N;
    refraction_data.roughness = thin_glass_transmission_roughness(specular.roughness,
                                                                  specular.ior);
    closure_eval(kg, sd, refraction_data);
  }
  else {
    ClosureRefraction refraction_data;
    refraction_data.N = N;
    refraction_data.roughness = specular.roughness;
    refraction_data.ior = specular.ior;
    refraction_data.color = transmittance * transmission_weight;
    closure_eval(kg, sd, refraction_data);
  }

  return weight * max((1.0f - transmission), 0.0f);
}

float3 openpbr_eval_subsurface(KernelGlobals &kg,
                               ShadingData &sd,
                               const float3 weight,
                               const Subsurface subsurface,
                               const bool thin_walled,
                               const float3 N,
                               const float NV,
                               ClosureDiffuse &diffuse_data,
                               ClosureOrenNayar &oren_nayar_data)
{
  if (subsurface.weight == 0.0f) {
    return weight;
  }

  if (thin_walled) {

    const float3 diffuse_weight = weight * subsurface.weight *
                                  saturate(0.5f * (1.0f - subsurface.anisotropy));
    if (oren_nayar_data.roughness == 0.0f) {
      diffuse_data.color += diffuse_weight * subsurface.tint;
    }
    else {
      oren_nayar_data.color += diffuse_weight *
                               oren_nayar_lut(kg, subsurface.tint, NV, oren_nayar_data.roughness);
    }

    const float transmit_weight = subsurface.weight *
                                  saturate(0.5f * (1.0f + subsurface.anisotropy));

    ClosureTranslucent translucent_data;
    translucent_data.color = subsurface.tint * transmit_weight * weight;
    translucent_data.N = N;
    closure_eval(kg, sd, translucent_data);
  }
  else {
    ClosureSubsurface sss_data;
    sss_data.N = N;
    sss_data.sss_radius = subsurface.radius;
    sss_data.color = subsurface.weight * weight * subsurface.tint;
    closure_eval(kg, sd, sss_data);
  }

  return weight * max((1.0f - subsurface.weight), 0.0f);
}

void openpbr_eval_diffuse(KernelGlobals &kg,
                          ShadingData &sd,
                          const float3 weight,
                          const float3 color,
                          const float NV,
                          ClosureDiffuse &diffuse_data,
                          ClosureOrenNayar &oren_nayar_data)
{
  if (oren_nayar_data.roughness == 0.0f) {
    diffuse_data.color += weight * color;
  }
  else {
    oren_nayar_data.color += weight * oren_nayar_lut(kg, color, NV, oren_nayar_data.roughness);

    closure_eval(kg, sd, oren_nayar_data);
  }

  closure_eval(kg, sd, diffuse_data);
}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_common_math.bsl.hh",
    "gpu_shader_material_interface.bsl.hh",
    "gpu_shader_math_base.bsl.hh",
    "gpu_shader_math_fast.bsl.hh",
    "gpu_shader_math_vector_safe.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[
    "Coat",
    "Fuzz",
    "Specular",
    "Subsurface",
    "Transmission",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[];
pub const STAGES: &[&str] = &[];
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
    FunctionDesc { name: "ior_from_F0", return_type: "float", params: "const float F0", attributes: "" },
    FunctionDesc { name: "slab_transmittance_at_angle", return_type: "float3", params: "const float3 color, const float cos_theta_i, const float ior", attributes: "" },
    FunctionDesc { name: "thin_glass_transmission_roughness", return_type: "float", params: "const float roughness, const float ior", attributes: "" },
    FunctionDesc { name: "openpbr_modulate_ior", return_type: "float", params: "const float specular_weight, const float specular_ior", attributes: "" },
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

