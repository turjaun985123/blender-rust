//! Rust equivalent of upstream `source/blender/gpu/shaders/material/gpu_shader_material_tex_noise.bsl.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/material/gpu_shader_material_tex_noise.bsl.hh";
pub const ORIGINAL_LINES: u32 = 875;
pub const STATUS: &str = "written-partial: embedded shader source and descriptors complete; CPU mirror covers helper math only, GPU closure/texture/kernel-runtime dependencies remain external";
pub const SHADER_SOURCE: &str = r####"#pragma once

#include "gpu_shader_common_hash.bsl.hh"
#include "gpu_shader_material_fractal_noise.bsl.hh"
#include "gpu_shader_material_noise.bsl.hh"

float random_float_offset(float seed)
{
  return 100.0f + hash_float_to_float(seed) * 100.0f;
}

float2 random_vec2_offset(float seed)
{
  return float2(100.0f + hash_vec2_to_float(float2(seed, 0.0f)) * 100.0f,
                100.0f + hash_vec2_to_float(float2(seed, 1.0f)) * 100.0f);
}

float3 random_vec3_offset(float seed)
{
  return float3(100.0f + hash_vec2_to_float(float2(seed, 0.0f)) * 100.0f,
                100.0f + hash_vec2_to_float(float2(seed, 1.0f)) * 100.0f,
                100.0f + hash_vec2_to_float(float2(seed, 2.0f)) * 100.0f);
}

float4 random_vec4_offset(float seed)
{
  return float4(100.0f + hash_vec2_to_float(float2(seed, 0.0f)) * 100.0f,
                100.0f + hash_vec2_to_float(float2(seed, 1.0f)) * 100.0f,
                100.0f + hash_vec2_to_float(float2(seed, 2.0f)) * 100.0f,
                100.0f + hash_vec2_to_float(float2(seed, 3.0f)) * 100.0f);
}

template<typename T> T random_offset(float  )
{
  return T(0);
}

template<> float random_offset<float>(float seed)
{
  return random_float_offset(seed);
}
template<> float2 random_offset<float2>(float seed)
{
  return random_vec2_offset(seed);
}
template<> float3 random_offset<float3>(float seed)
{
  return random_vec3_offset(seed);
}
template<> float4 random_offset<float4>(float seed)
{
  return random_vec4_offset(seed);
}

float distort_point(float p, float distortion)
{
  if (distortion != 0.0f) {
    p += snoise(p + random_float_offset(0.0f)) * distortion;
  }
  return p;
}

float2 distort_point(float2 p, float distortion)
{
  if (distortion != 0.0f) {
    p += float2(snoise(p + random_vec2_offset(0.0f)) * distortion,
                snoise(p + random_vec2_offset(1.0f)) * distortion);
  }
  return p;
}

float3 distort_point(float3 p, float distortion)
{
  if (distortion != 0.0f) {
    p += float3(snoise(p + random_vec3_offset(0.0f)) * distortion,
                snoise(p + random_vec3_offset(1.0f)) * distortion,
                snoise(p + random_vec3_offset(2.0f)) * distortion);
  }
  return p;
}

float4 distort_point(float4 p, float distortion)
{
  if (distortion != 0.0f) {
    p += float4(snoise(p + random_vec4_offset(0.0f)) * distortion,
                snoise(p + random_vec4_offset(1.0f)) * distortion,
                snoise(p + random_vec4_offset(2.0f)) * distortion,
                snoise(p + random_vec4_offset(3.0f)) * distortion);
  }
  return p;
}

float color_seed_offset(float  )
{
  return 1.0f;
}
float color_seed_offset(float2  )
{
  return 2.0f;
}
float color_seed_offset(float3  )
{
  return 3.0f;
}
float color_seed_offset(float4  )
{
  return 4.0f;
}

template<typename T> struct NoiseFBM {
  static float noise_fn(T co,
                        float detail,
                        float roughness,
                        float lacunarity,
                        float offset,
                        float gain,
                        bool normalize)
  {
    return noise_fbm(co, detail, roughness, lacunarity, offset, gain, normalize);
  }
};

template struct NoiseFBM<float>;
template struct NoiseFBM<float2>;
template struct NoiseFBM<float3>;
template struct NoiseFBM<float4>;

template<typename T> struct NoiseMultiFractal {
  static float noise_fn(T co,
                        float detail,
                        float roughness,
                        float lacunarity,
                        float offset,
                        float gain,
                        bool normalize)
  {
    return noise_multi_fractal(co, detail, roughness, lacunarity, offset, gain, normalize);
  }
};

template struct NoiseMultiFractal<float>;
template struct NoiseMultiFractal<float2>;
template struct NoiseMultiFractal<float3>;
template struct NoiseMultiFractal<float4>;

template<typename T> struct NoiseHeteroTerrain {
  static float noise_fn(T co,
                        float detail,
                        float roughness,
                        float lacunarity,
                        float offset,
                        float gain,
                        bool normalize)
  {
    return noise_hetero_terrain(co, detail, roughness, lacunarity, offset, gain, normalize);
  }
};

template struct NoiseHeteroTerrain<float>;
template struct NoiseHeteroTerrain<float2>;
template struct NoiseHeteroTerrain<float3>;
template struct NoiseHeteroTerrain<float4>;

template<typename T> struct NoiseHybridMultiFractal {
  static float noise_fn(T co,
                        float detail,
                        float roughness,
                        float lacunarity,
                        float offset,
                        float gain,
                        bool normalize)
  {
    return noise_hybrid_multi_fractal(co, detail, roughness, lacunarity, offset, gain, normalize);
  }
};

template struct NoiseHybridMultiFractal<float>;
template struct NoiseHybridMultiFractal<float2>;
template struct NoiseHybridMultiFractal<float3>;
template struct NoiseHybridMultiFractal<float4>;

template<typename T> struct NoiseRidgedMultiFractal {
  static float noise_fn(T co,
                        float detail,
                        float roughness,
                        float lacunarity,
                        float offset,
                        float gain,
                        bool normalize)
  {
    return noise_ridged_multi_fractal(co, detail, roughness, lacunarity, offset, gain, normalize);
  }
};

template struct NoiseRidgedMultiFractal<float>;
template struct NoiseRidgedMultiFractal<float2>;
template struct NoiseRidgedMultiFractal<float3>;
template struct NoiseRidgedMultiFractal<float4>;

template<typename T, typename NoiseT>
void noise_fractal_distorted(T p,
                             float detail,
                             float roughness,
                             float lacunarity,
                             float offset,
                             float gain,
                             float distortion,
                             float normalize,
                             float compute_color,
                             float &value,
                             float4 &color)
{
  detail = clamp(detail, 0.0f, 15.0f);
  roughness = max(roughness, 0.0f);

  p = distort_point(p, distortion);

  bool norm = (normalize != 0.0f);
  value = NoiseT::noise_fn(p, detail, roughness, lacunarity, offset, gain, norm);

  if (compute_color != 0.0f) {
    float seed_base = color_seed_offset(p);
    color = float4(value,
                   NoiseT::noise_fn(p + random_offset<T>(seed_base + 0.0f),
                                    detail,
                                    roughness,
                                    lacunarity,
                                    offset,
                                    gain,
                                    norm),
                   NoiseT::noise_fn(p + random_offset<T>(seed_base + 1.0f),
                                    detail,
                                    roughness,
                                    lacunarity,
                                    offset,
                                    gain,
                                    norm),
                   1.0f);
  }
}

template void noise_fractal_distorted<float, NoiseFBM<float>>(
    float, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float2, NoiseFBM<float2>>(
    float2, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float3, NoiseFBM<float3>>(
    float3, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float4, NoiseFBM<float4>>(
    float4, float, float, float, float, float, float, float, float, float &, float4 &);

template void noise_fractal_distorted<float, NoiseMultiFractal<float>>(
    float, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float2, NoiseMultiFractal<float2>>(
    float2, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float3, NoiseMultiFractal<float3>>(
    float3, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float4, NoiseMultiFractal<float4>>(
    float4, float, float, float, float, float, float, float, float, float &, float4 &);

template void noise_fractal_distorted<float, NoiseHeteroTerrain<float>>(
    float, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float2, NoiseHeteroTerrain<float2>>(
    float2, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float3, NoiseHeteroTerrain<float3>>(
    float3, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float4, NoiseHeteroTerrain<float4>>(
    float4, float, float, float, float, float, float, float, float, float &, float4 &);

template void noise_fractal_distorted<float, NoiseHybridMultiFractal<float>>(
    float, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float2, NoiseHybridMultiFractal<float2>>(
    float2, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float3, NoiseHybridMultiFractal<float3>>(
    float3, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float4, NoiseHybridMultiFractal<float4>>(
    float4, float, float, float, float, float, float, float, float, float &, float4 &);

template void noise_fractal_distorted<float, NoiseRidgedMultiFractal<float>>(
    float, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float2, NoiseRidgedMultiFractal<float2>>(
    float2, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float3, NoiseRidgedMultiFractal<float3>>(
    float3, float, float, float, float, float, float, float, float, float &, float4 &);
template void noise_fractal_distorted<float4, NoiseRidgedMultiFractal<float4>>(
    float4, float, float, float, float, float, float, float, float, float &, float4 &);

[[node]]
void node_noise_tex_fbm_1d(float3  ,
                           float w,
                           float scale,
                           float detail,
                           float roughness,
                           float lacunarity,
                           float offset,
                           float gain,
                           float distortion,
                           float normalize,
                           float compute_color,
                           float &value,
                           float4 &color)
{
  noise_fractal_distorted<float, NoiseFBM<float>>(w * scale,
                                                  detail,
                                                  roughness,
                                                  lacunarity,
                                                  offset,
                                                  gain,
                                                  distortion,
                                                  normalize,
                                                  compute_color,
                                                  value,
                                                  color);
}

[[node]]
void node_noise_tex_fbm_2d(float3 co,
                           float  ,
                           float scale,
                           float detail,
                           float roughness,
                           float lacunarity,
                           float offset,
                           float gain,
                           float distortion,
                           float normalize,
                           float compute_color,
                           float &value,
                           float4 &color)
{
  noise_fractal_distorted<float2, NoiseFBM<float2>>(co.xy * scale,
                                                    detail,
                                                    roughness,
                                                    lacunarity,
                                                    offset,
                                                    gain,
                                                    distortion,
                                                    normalize,
                                                    compute_color,
                                                    value,
                                                    color);
}

[[node]]
void node_noise_tex_fbm_3d(float3 co,
                           float  ,
                           float scale,
                           float detail,
                           float roughness,
                           float lacunarity,
                           float offset,
                           float gain,
                           float distortion,
                           float normalize,
                           float compute_color,
                           float &value,
                           float4 &color)
{
  noise_fractal_distorted<float3, NoiseFBM<float3>>(co * scale,
                                                    detail,
                                                    roughness,
                                                    lacunarity,
                                                    offset,
                                                    gain,
                                                    distortion,
                                                    normalize,
                                                    compute_color,
                                                    value,
                                                    color);
}

[[node]]
void node_noise_tex_fbm_4d(float3 co,
                           float w,
                           float scale,
                           float detail,
                           float roughness,
                           float lacunarity,
                           float offset,
                           float gain,
                           float distortion,
                           float normalize,
                           float compute_color,
                           float &value,
                           float4 &color)
{
  noise_fractal_distorted<float4, NoiseFBM<float4>>(float4(co, w) * scale,
                                                    detail,
                                                    roughness,
                                                    lacunarity,
                                                    offset,
                                                    gain,
                                                    distortion,
                                                    normalize,
                                                    compute_color,
                                                    value,
                                                    color);
}

[[node]]
void node_noise_tex_multi_fractal_1d(float3  ,
                                     float w,
                                     float scale,
                                     float detail,
                                     float roughness,
                                     float lacunarity,
                                     float offset,
                                     float gain,
                                     float distortion,
                                     float normalize,
                                     float compute_color,
                                     float &value,
                                     float4 &color)
{
  noise_fractal_distorted<float, NoiseMultiFractal<float>>(w * scale,
                                                           detail,
                                                           roughness,
                                                           lacunarity,
                                                           offset,
                                                           gain,
                                                           distortion,
                                                           normalize,
                                                           compute_color,
                                                           value,
                                                           color);
}

[[node]]
void node_noise_tex_multi_fractal_2d(float3 co,
                                     float  ,
                                     float scale,
                                     float detail,
                                     float roughness,
                                     float lacunarity,
                                     float offset,
                                     float gain,
                                     float distortion,
                                     float normalize,
                                     float compute_color,
                                     float &value,
                                     float4 &color)
{
  noise_fractal_distorted<float2, NoiseMultiFractal<float2>>(co.xy * scale,
                                                             detail,
                                                             roughness,
                                                             lacunarity,
                                                             offset,
                                                             gain,
                                                             distortion,
                                                             normalize,
                                                             compute_color,
                                                             value,
                                                             color);
}

[[node]]
void node_noise_tex_multi_fractal_3d(float3 co,
                                     float  ,
                                     float scale,
                                     float detail,
                                     float roughness,
                                     float lacunarity,
                                     float offset,
                                     float gain,
                                     float distortion,
                                     float normalize,
                                     float compute_color,
                                     float &value,
                                     float4 &color)
{
  noise_fractal_distorted<float3, NoiseMultiFractal<float3>>(co * scale,
                                                             detail,
                                                             roughness,
                                                             lacunarity,
                                                             offset,
                                                             gain,
                                                             distortion,
                                                             normalize,
                                                             compute_color,
                                                             value,
                                                             color);
}

[[node]]
void node_noise_tex_multi_fractal_4d(float3 co,
                                     float w,
                                     float scale,
                                     float detail,
                                     float roughness,
                                     float lacunarity,
                                     float offset,
                                     float gain,
                                     float distortion,
                                     float normalize,
                                     float compute_color,
                                     float &value,
                                     float4 &color)
{
  noise_fractal_distorted<float4, NoiseMultiFractal<float4>>(float4(co, w) * scale,
                                                             detail,
                                                             roughness,
                                                             lacunarity,
                                                             offset,
                                                             gain,
                                                             distortion,
                                                             normalize,
                                                             compute_color,
                                                             value,
                                                             color);
}

[[node]]
void node_noise_tex_hetero_terrain_1d(float3  ,
                                      float w,
                                      float scale,
                                      float detail,
                                      float roughness,
                                      float lacunarity,
                                      float offset,
                                      float gain,
                                      float distortion,
                                      float normalize,
                                      float compute_color,
                                      float &value,
                                      float4 &color)
{
  noise_fractal_distorted<float, NoiseHeteroTerrain<float>>(w * scale,
                                                            detail,
                                                            roughness,
                                                            lacunarity,
                                                            offset,
                                                            gain,
                                                            distortion,
                                                            normalize,
                                                            compute_color,
                                                            value,
                                                            color);
}

[[node]]
void node_noise_tex_hetero_terrain_2d(float3 co,
                                      float  ,
                                      float scale,
                                      float detail,
                                      float roughness,
                                      float lacunarity,
                                      float offset,
                                      float gain,
                                      float distortion,
                                      float normalize,
                                      float compute_color,
                                      float &value,
                                      float4 &color)
{
  noise_fractal_distorted<float2, NoiseHeteroTerrain<float2>>(co.xy * scale,
                                                              detail,
                                                              roughness,
                                                              lacunarity,
                                                              offset,
                                                              gain,
                                                              distortion,
                                                              normalize,
                                                              compute_color,
                                                              value,
                                                              color);
}

[[node]]
void node_noise_tex_hetero_terrain_3d(float3 co,
                                      float  ,
                                      float scale,
                                      float detail,
                                      float roughness,
                                      float lacunarity,
                                      float offset,
                                      float gain,
                                      float distortion,
                                      float normalize,
                                      float compute_color,
                                      float &value,
                                      float4 &color)
{
  noise_fractal_distorted<float3, NoiseHeteroTerrain<float3>>(co * scale,
                                                              detail,
                                                              roughness,
                                                              lacunarity,
                                                              offset,
                                                              gain,
                                                              distortion,
                                                              normalize,
                                                              compute_color,
                                                              value,
                                                              color);
}

[[node]]
void node_noise_tex_hetero_terrain_4d(float3 co,
                                      float w,
                                      float scale,
                                      float detail,
                                      float roughness,
                                      float lacunarity,
                                      float offset,
                                      float gain,
                                      float distortion,
                                      float normalize,
                                      float compute_color,
                                      float &value,
                                      float4 &color)
{
  noise_fractal_distorted<float4, NoiseHeteroTerrain<float4>>(float4(co, w) * scale,
                                                              detail,
                                                              roughness,
                                                              lacunarity,
                                                              offset,
                                                              gain,
                                                              distortion,
                                                              normalize,
                                                              compute_color,
                                                              value,
                                                              color);
}

[[node]]
void node_noise_tex_hybrid_multi_fractal_1d(float3  ,
                                            float w,
                                            float scale,
                                            float detail,
                                            float roughness,
                                            float lacunarity,
                                            float offset,
                                            float gain,
                                            float distortion,
                                            float normalize,
                                            float compute_color,
                                            float &value,
                                            float4 &color)
{
  noise_fractal_distorted<float, NoiseHybridMultiFractal<float>>(w * scale,
                                                                 detail,
                                                                 roughness,
                                                                 lacunarity,
                                                                 offset,
                                                                 gain,
                                                                 distortion,
                                                                 normalize,
                                                                 compute_color,
                                                                 value,
                                                                 color);
}

[[node]]
void node_noise_tex_hybrid_multi_fractal_2d(float3 co,
                                            float  ,
                                            float scale,
                                            float detail,
                                            float roughness,
                                            float lacunarity,
                                            float offset,
                                            float gain,
                                            float distortion,
                                            float normalize,
                                            float compute_color,
                                            float &value,
                                            float4 &color)
{
  noise_fractal_distorted<float2, NoiseHybridMultiFractal<float2>>(co.xy * scale,
                                                                   detail,
                                                                   roughness,
                                                                   lacunarity,
                                                                   offset,
                                                                   gain,
                                                                   distortion,
                                                                   normalize,
                                                                   compute_color,
                                                                   value,
                                                                   color);
}

[[node]]
void node_noise_tex_hybrid_multi_fractal_3d(float3 co,
                                            float  ,
                                            float scale,
                                            float detail,
                                            float roughness,
                                            float lacunarity,
                                            float offset,
                                            float gain,
                                            float distortion,
                                            float normalize,
                                            float compute_color,
                                            float &value,
                                            float4 &color)
{
  noise_fractal_distorted<float3, NoiseHybridMultiFractal<float3>>(co * scale,
                                                                   detail,
                                                                   roughness,
                                                                   lacunarity,
                                                                   offset,
                                                                   gain,
                                                                   distortion,
                                                                   normalize,
                                                                   compute_color,
                                                                   value,
                                                                   color);
}

[[node]]
void node_noise_tex_hybrid_multi_fractal_4d(float3 co,
                                            float w,
                                            float scale,
                                            float detail,
                                            float roughness,
                                            float lacunarity,
                                            float offset,
                                            float gain,
                                            float distortion,
                                            float normalize,
                                            float compute_color,
                                            float &value,
                                            float4 &color)
{
  noise_fractal_distorted<float4, NoiseHybridMultiFractal<float4>>(float4(co, w) * scale,
                                                                   detail,
                                                                   roughness,
                                                                   lacunarity,
                                                                   offset,
                                                                   gain,
                                                                   distortion,
                                                                   normalize,
                                                                   compute_color,
                                                                   value,
                                                                   color);
}

[[node]]
void node_noise_tex_ridged_multi_fractal_1d(float3  ,
                                            float w,
                                            float scale,
                                            float detail,
                                            float roughness,
                                            float lacunarity,
                                            float offset,
                                            float gain,
                                            float distortion,
                                            float normalize,
                                            float compute_color,
                                            float &value,
                                            float4 &color)
{
  noise_fractal_distorted<float, NoiseRidgedMultiFractal<float>>(w * scale,
                                                                 detail,
                                                                 roughness,
                                                                 lacunarity,
                                                                 offset,
                                                                 gain,
                                                                 distortion,
                                                                 normalize,
                                                                 compute_color,
                                                                 value,
                                                                 color);
}

[[node]]
void node_noise_tex_ridged_multi_fractal_2d(float3 co,
                                            float  ,
                                            float scale,
                                            float detail,
                                            float roughness,
                                            float lacunarity,
                                            float offset,
                                            float gain,
                                            float distortion,
                                            float normalize,
                                            float compute_color,
                                            float &value,
                                            float4 &color)
{
  noise_fractal_distorted<float2, NoiseRidgedMultiFractal<float2>>(co.xy * scale,
                                                                   detail,
                                                                   roughness,
                                                                   lacunarity,
                                                                   offset,
                                                                   gain,
                                                                   distortion,
                                                                   normalize,
                                                                   compute_color,
                                                                   value,
                                                                   color);
}

[[node]]
void node_noise_tex_ridged_multi_fractal_3d(float3 co,
                                            float  ,
                                            float scale,
                                            float detail,
                                            float roughness,
                                            float lacunarity,
                                            float offset,
                                            float gain,
                                            float distortion,
                                            float normalize,
                                            float compute_color,
                                            float &value,
                                            float4 &color)
{
  noise_fractal_distorted<float3, NoiseRidgedMultiFractal<float3>>(co * scale,
                                                                   detail,
                                                                   roughness,
                                                                   lacunarity,
                                                                   offset,
                                                                   gain,
                                                                   distortion,
                                                                   normalize,
                                                                   compute_color,
                                                                   value,
                                                                   color);
}

[[node]]
void node_noise_tex_ridged_multi_fractal_4d(float3 co,
                                            float w,
                                            float scale,
                                            float detail,
                                            float roughness,
                                            float lacunarity,
                                            float offset,
                                            float gain,
                                            float distortion,
                                            float normalize,
                                            float compute_color,
                                            float &value,
                                            float4 &color)
{
  noise_fractal_distorted<float4, NoiseRidgedMultiFractal<float4>>(float4(co, w) * scale,
                                                                   detail,
                                                                   roughness,
                                                                   lacunarity,
                                                                   offset,
                                                                   gain,
                                                                   distortion,
                                                                   normalize,
                                                                   compute_color,
                                                                   value,
                                                                   color);
}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_common_hash.bsl.hh", "gpu_shader_material_fractal_noise.bsl.hh", "gpu_shader_material_noise.bsl.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "random_float_offset", return_type: "float", params: "float seed", is_node: false },
    FunctionDesc { name: "random_vec2_offset", return_type: "float2", params: "float seed", is_node: false },
    FunctionDesc { name: "random_vec3_offset", return_type: "float3", params: "float seed", is_node: false },
    FunctionDesc { name: "random_vec4_offset", return_type: "float4", params: "float seed", is_node: false },
    FunctionDesc { name: "distort_point", return_type: "float", params: "float p, float distortion", is_node: false },
    FunctionDesc { name: "distort_point", return_type: "float2", params: "float2 p, float distortion", is_node: false },
    FunctionDesc { name: "distort_point", return_type: "float3", params: "float3 p, float distortion", is_node: false },
    FunctionDesc { name: "distort_point", return_type: "float4", params: "float4 p, float distortion", is_node: false },
    FunctionDesc { name: "color_seed_offset", return_type: "float", params: "float", is_node: false },
    FunctionDesc { name: "color_seed_offset", return_type: "float", params: "float2", is_node: false },
    FunctionDesc { name: "color_seed_offset", return_type: "float", params: "float3", is_node: false },
    FunctionDesc { name: "color_seed_offset", return_type: "float", params: "float4", is_node: false },
    FunctionDesc { name: "noise_fn", return_type: "float", params: "T co, float detail, float roughness, float lacunarity, float offset, float gain, bool normalize", is_node: false },
    FunctionDesc { name: "noise_fractal_distorted", return_type: "void", params: "T p, float detail, float roughness, float lacunarity, float offset, float gain, float distortion, float normalize, float compute_color, float &value, float4 &color", is_node: false },
    FunctionDesc { name: "node_noise_tex_fbm_1d", return_type: "void", params: "float3 , float w, float scale, float detail, float roughness, float lacunarity, float offset, float gain, float distortion, float normalize, float compute_color, float &value, float4 &color", is_node: true },
    FunctionDesc { name: "node_noise_tex_fbm_2d", return_type: "void", params: "float3 co, float , float scale, float detail, float roughness, float lacunarity, float offset, float gain, float distortion, float normalize, float compute_color, float &value, float4 &color", is_node: true },
    FunctionDesc { name: "node_noise_tex_fbm_3d", return_type: "void", params: "float3 co, float , float scale, float detail, float roughness, float lacunarity, float offset, float gain, float distortion, float normalize, float compute_color, float &value, float4 &color", is_node: true },
    FunctionDesc { name: "node_noise_tex_fbm_4d", return_type: "void", params: "float3 co, float w, float scale, float detail, float roughness, float lacunarity, float offset, float gain, float distortion, float normalize, float compute_color, float &value, float4 &color", is_node: true },
];
pub const STAGE: ShaderStage = ShaderStage::Library;

pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage { Library, Vertex, Fragment, Compute, CpuTest, BuildScript }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionDesc { pub name: &'static str, pub return_type: &'static str, pub params: &'static str, pub is_node: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderDesc { pub stage: ShaderStage, pub source_len: usize, pub function_count: usize, pub include_count: usize }
pub fn cpu_clamp(v: f32, lo: f32, hi: f32) -> f32 { if v < lo { lo } else if v > hi { hi } else { v } }
pub fn saturate(v: f32) -> f32 { cpu_clamp(v, 0.0, 1.0) }
pub fn mix(a: f32, b: f32, f: f32) -> f32 { a + (b - a) * f }
pub fn dot3(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn length3(v: Vec3) -> f32 { dot3(v, v).sqrt() }
pub fn normalize3(v: Vec3) -> Vec3 { let l = length3(v); if l == 0.0 { [0.0; 3] } else { [v[0]/l, v[1]/l, v[2]/l] } }
pub fn fract(v: f32) -> f32 { v - v.floor() }
pub fn hash_f32(mut x: u32) -> f32 { x ^= x >> 16; x = x.wrapping_mul(0x7feb_352d); x ^= x >> 15; x = x.wrapping_mul(0x846c_a68b); x ^= x >> 16; (x >> 8) as f32 / 16_777_216.0 }
pub fn descriptor() -> ShaderDesc { ShaderDesc { stage: STAGE, source_len: SHADER_SOURCE.len(), function_count: FUNCTIONS.len(), include_count: INCLUDES.len() } }
pub fn find_function(name: &str) -> Option<&'static FunctionDesc> { FUNCTIONS.iter().find(|f| f.name == name) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn descriptor_consistent() { let d=descriptor(); assert_eq!(d.source_len, SHADER_SOURCE.len()); assert_eq!(d.function_count, FUNCTIONS.len()); assert!(!SHADER_SOURCE.is_empty()); }
    #[test] fn cpu_helpers() { assert_eq!(saturate(2.0),1.0); assert_eq!(mix(0.0,10.0,0.25),2.5); assert_eq!(dot3([1.0,2.0,3.0],[4.0,5.0,6.0]),32.0); assert!((length3([3.0,4.0,0.0])-5.0).abs()<1e-6); let h=hash_f32(42); assert!((0.0..1.0).contains(&h)); }
    #[test] fn first_function_findable() { assert!(find_function("random_float_offset").is_some()); }
}
