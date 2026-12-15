//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_math_spherical_harmonics.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_math_spherical_harmonics.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 638;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full overload set and GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_math_vector_reduce.bsl.hh"
#include "gpu_shader_math_vector_safe.bsl.hh"

namespace spherical_harmonics {

float L0_M0_coef(float3 )
{
  return 0.282094792f;
}

float L1_Mn1_coef(float3 v)
{
  return -0.488602512f * v.y;
}
float L1_M0_coef(float3 v)
{
  return 0.488602512f * v.z;
}
float L1_Mp1_coef(float3 v)
{
  return -0.488602512f * v.x;
}

float L2_Mn2_coef(float3 v)
{
  return 1.092548431f * (v.x * v.y);
}
float L2_Mn1_coef(float3 v)
{
  return -1.092548431f * (v.y * v.z);
}
float L2_M0_coef(float3 v)
{
  return 0.315391565f * (3.0f * v.z * v.z - 1.0f);
}
float L2_Mp1_coef(float3 v)
{
  return -1.092548431f * (v.x * v.z);
}
float L2_Mp2_coef(float3 v)
{
  return 0.546274215f * (v.x * v.x - v.y * v.y);
}

float L3_Mn3_coef(float3 v)
{
  return -0.590043589f * v.y * (3.0f * v.x * v.x - v.y * v.y);
}
float L3_Mn2_coef(float3 v)
{
  return 2.890611442f * (v.y * v.x * v.z);
}
float L3_Mn1_coef(float3 v)
{
  return -0.457045799f * v.y * (-1.0f + 5.0f * v.z * v.z);
}
float L3_M0_coef(float3 v)
{
  return 0.373176332f * v.z * (5.0f * v.z * v.z - 3.0f);
}
float L3_Mp1_coef(float3 v)
{
  return -0.457045799f * v.x * (-1.0f + 5.0f * v.z * v.z);
}
float L3_Mp2_coef(float3 v)
{
  return 1.445305721f * v.z * (v.x * v.x - v.y * v.y);
}
float L3_Mp3_coef(float3 v)
{
  return -0.5900435899f * v.x * (v.x * v.x - 3.0f * v.y * v.y);
}

template<typename T> struct BandL0 {
  T M0;

  void encode_signal_sample(float3 direction, T amplitude)
  {
    M0 += L0_M0_coef(direction) * amplitude;
  }

  T evaluate(float3 direction) const
  {
    return L0_M0_coef(direction) * M0;
  }

  static BandL0<T> madd(BandL0<T> a, float b, BandL0<T> c)
  {
    BandL0<T> result;
    result.M0 = a.M0 * b + c.M0;
    return result;
  }

  static BandL0<T> mul_scalar(BandL0<T> a, float b)
  {
    BandL0<T> result;
    result.M0 = a.M0 * b;
    return result;
  }

  static BandL0<T> mul(BandL0<T> a, T b)
  {
    BandL0<T> result;
    result.M0 = a.M0 * b;
    return result;
  }

  static BandL0<T> add(BandL0<T> a, BandL0<T> b)
  {
    BandL0<T> result;
    result.M0 = a.M0 + b.M0;
    return result;
  }
};

template<typename T> struct BandL1 {
  T Mn1, M0, Mp1;

  void encode_signal_sample(float3 direction, T amplitude)
  {
    Mn1 += L1_Mn1_coef(direction) * amplitude;
    M0 += L1_M0_coef(direction) * amplitude;
    Mp1 += L1_Mp1_coef(direction) * amplitude;
  }

  T evaluate(float3 direction) const
  {
    return L1_Mn1_coef(direction) * Mn1 + L1_M0_coef(direction) * M0 +
           L1_Mp1_coef(direction) * Mp1;
  }

  static BandL1<T> madd(BandL1<T> a, float b, BandL1<T> c)
  {
    BandL1<T> result;
    result.Mn1 = a.Mn1 * b + c.Mn1;
    result.M0 = a.M0 * b + c.M0;
    result.Mp1 = a.Mp1 * b + c.Mp1;
    return result;
  }

  static BandL1<T> mul_scalar(BandL1<T> a, float b)
  {
    BandL1<T> result;
    result.Mn1 = a.Mn1 * b;
    result.M0 = a.M0 * b;
    result.Mp1 = a.Mp1 * b;
    return result;
  }

  static BandL1<T> mul(BandL1<T> a, T b)
  {
    BandL1<T> result;
    result.Mn1 = a.Mn1 * b;
    result.M0 = a.M0 * b;
    result.Mp1 = a.Mp1 * b;
    return result;
  }

  static BandL1<T> add(BandL1<T> a, BandL1<T> b)
  {
    BandL1<T> result;
    result.Mn1 = a.Mn1 + b.Mn1;
    result.M0 = a.M0 + b.M0;
    result.Mp1 = a.Mp1 + b.Mp1;
    return result;
  }
};

template<typename T> struct BandL2 {
  T Mn2, Mn1, M0, Mp1, Mp2;

  void encode_signal_sample(float3 direction, T amplitude)
  {
    Mn2 += L2_Mn2_coef(direction) * amplitude;
    Mn1 += L2_Mn1_coef(direction) * amplitude;
    M0 += L2_M0_coef(direction) * amplitude;
    Mp1 += L2_Mp1_coef(direction) * amplitude;
    Mp2 += L2_Mp2_coef(direction) * amplitude;
  }

  T evaluate(float3 direction) const
  {
    return L2_Mn2_coef(direction) * Mn2 + L2_Mn1_coef(direction) * Mn1 +
           L2_M0_coef(direction) * M0 + L2_Mp1_coef(direction) * Mp1 +
           L2_Mp2_coef(direction) * Mp2;
  }

  static BandL2 madd(BandL2 a, float b, BandL2 c)
  {
    BandL2 result;
    result.Mn2 = a.Mn2 * b + c.Mn2;
    result.Mn1 = a.Mn1 * b + c.Mn1;
    result.M0 = a.M0 * b + c.M0;
    result.Mp1 = a.Mp1 * b + c.Mp1;
    result.Mp2 = a.Mp2 * b + c.Mp2;
    return result;
  }

  static BandL2 mul(BandL2 a, float b)
  {
    BandL2 result;
    result.Mn2 = a.Mn2 * b;
    result.Mn1 = a.Mn1 * b;
    result.M0 = a.M0 * b;
    result.Mp1 = a.Mp1 * b;
    result.Mp2 = a.Mp2 * b;
    return result;
  }

  static BandL2 add(BandL2 a, BandL2 b)
  {
    BandL2 result;
    result.Mn2 = a.Mn2 + b.Mn2;
    result.Mn1 = a.Mn1 + b.Mn1;
    result.M0 = a.M0 + b.M0;
    result.Mp1 = a.Mp1 + b.Mp1;
    result.Mp2 = a.Mp2 + b.Mp2;
    return result;
  }
};

template<typename T> struct BandL3 {
  T Mn3, Mn2, Mn1, M0, Mp1, Mp2, Mp3;

  void encode_signal_sample(float3 direction, T amplitude)
  {
    Mn3 += L3_Mn3_coef(direction) * amplitude;
    Mn2 += L3_Mn2_coef(direction) * amplitude;
    Mn1 += L3_Mn1_coef(direction) * amplitude;
    M0 += L3_M0_coef(direction) * amplitude;
    Mp1 += L3_Mp1_coef(direction) * amplitude;
    Mp2 += L3_Mp2_coef(direction) * amplitude;
    Mp3 += L3_Mp3_coef(direction) * amplitude;
  }

  T evaluate(float3 direction) const
  {
    return L3_Mn3_coef(direction) * Mn3 + L3_Mn2_coef(direction) * Mn2 +
           L3_Mn1_coef(direction) * Mn1 + L3_M0_coef(direction) * M0 +
           L3_Mp1_coef(direction) * Mp1 + L3_Mp2_coef(direction) * Mp2 +
           L3_Mp3_coef(direction) * Mp3;
  }

  static BandL3 madd(BandL3 a, float b, BandL3 c)
  {
    BandL3 result;
    result.Mn3 = a.Mn3 * b + c.Mn3;
    result.Mn2 = a.Mn2 * b + c.Mn2;
    result.Mn1 = a.Mn1 * b + c.Mn1;
    result.M0 = a.M0 * b + c.M0;
    result.Mp1 = a.Mp1 * b + c.Mp1;
    result.Mp2 = a.Mp2 * b + c.Mp2;
    result.Mp3 = a.Mp3 * b + c.Mp3;
    return result;
  }

  static BandL3 mul(BandL3 a, float b)
  {
    BandL3 result;
    result.Mn3 = a.Mn3 * b;
    result.Mn2 = a.Mn2 * b;
    result.Mn1 = a.Mn1 * b;
    result.M0 = a.M0 * b;
    result.Mp1 = a.Mp1 * b;
    result.Mp2 = a.Mp2 * b;
    result.Mp3 = a.Mp3 * b;
    return result;
  }

  static BandL3 add(BandL3 a, BandL3 b)
  {
    BandL3 result;
    result.Mn3 = a.Mn3 + b.Mn3;
    result.Mn2 = a.Mn2 + b.Mn2;
    result.Mn1 = a.Mn1 + b.Mn1;
    result.M0 = a.M0 + b.M0;
    result.Mp1 = a.Mp1 + b.Mp1;
    result.Mp2 = a.Mp2 + b.Mp2;
    result.Mp3 = a.Mp3 + b.Mp3;
    return result;
  }
};

template struct BandL0<float>;
template struct BandL0<float3>;
template struct BandL0<float4>;
template struct BandL1<float>;
template struct BandL1<float3>;
template struct BandL1<float4>;
template struct BandL2<float>;
template struct BandL2<float3>;
template struct BandL2<float4>;
template struct BandL3<float>;
template struct BandL3<float3>;
template struct BandL3<float4>;

}

template<typename T> struct SphericalHarmonicL1 {
  spherical_harmonics::BandL0<T> L0;
  spherical_harmonics::BandL1<T> L1;

  void encode_signal_sample(float3 direction, T amplitude)
  {
    L0.encode_signal_sample(direction, amplitude);
    L1.encode_signal_sample(direction, amplitude);
  }

  T evaluate(float3 direction) const
  {
    T eval = L0.evaluate(direction) + L1.evaluate(direction);
    return max(T(0.0f), eval);
  }

  T evaluate_lambert(float3 N) const
  {
    T radiance = L0.evaluate(N) + L1.evaluate(N) * (2.0f / 3.0f);
    return max(T(0.0f), radiance);
  }

#if 0
  float3 evaluate_lambert_non_linear(float3 N) const
  {

    float3 R1_r = float3(-L1.Mp1.r, -L1.Mn1.r, L1.M0.r);
    float3 R1_g = float3(-L1.Mp1.g, -L1.Mn1.g, L1.M0.g);
    float3 R1_b = float3(-L1.Mp1.b, -L1.Mn1.b, L1.M0.b);

    float3 radiance = float3(evaluate_non_linear(N, L0.M0.r, R1_r),
                             evaluate_non_linear(N, L0.M0.g, R1_g),
                             evaluate_non_linear(N, L0.M0.b, R1_b));

    return radiance / M_PI;
  }

 private:

  static float evaluate_non_linear(float3 N, float R0, float3 R1)
  {

    R1 /= 2.0f;

    float R1_len;
    float3 R1_dir = normalize_and_get_length(R1, R1_len);
    float rcp_R0 = safe_rcp(R0);

    float q = (1.0f + dot(R1_dir, N)) / 2.0f;
    float p = 1.0f + 2.0f * R1_len * rcp_R0;
    float a = (1.0f - R1_len * rcp_R0) * safe_rcp(1.0f + R1_len * rcp_R0);

    return R0 * (a + (1.0f - a) * (p + 1.0f) * pow(q, p));
  }
#endif
};

template struct SphericalHarmonicL1<float>;
template struct SphericalHarmonicL1<float4>;

namespace spherical_harmonics {

SphericalHarmonicL1<float4> unpack(float4 L0_L1_a,
                                   float4 L0_L1_b,
                                   float4 L0_L1_c,
                                   float4 L0_L1_vis)
{
  SphericalHarmonicL1<float4> sh;
  sh.L0.M0.xyz = L0_L1_a.xyz;
  sh.L1.Mn1.xyz = L0_L1_b.xyz;
  sh.L1.M0.xyz = L0_L1_c.xyz;
  sh.L1.Mp1.xyz = float3(L0_L1_a.w, L0_L1_b.w, L0_L1_c.w);
  sh.L0.M0.w = L0_L1_vis.x;
  sh.L1.Mn1.w = L0_L1_vis.y;
  sh.L1.M0.w = L0_L1_vis.z;
  sh.L1.Mp1.w = L0_L1_vis.w;
  return sh;
}

void pack(SphericalHarmonicL1<float4> sh,
          float4 &L0_L1_a,
          float4 &L0_L1_b,
          float4 &L0_L1_c,
          float4 &L0_L1_vis)
{
  L0_L1_a.xyz = sh.L0.M0.xyz;
  L0_L1_b.xyz = sh.L1.Mn1.xyz;
  L0_L1_c.xyz = sh.L1.M0.xyz;
  L0_L1_a.w = sh.L1.Mp1.x;
  L0_L1_b.w = sh.L1.Mp1.y;
  L0_L1_c.w = sh.L1.Mp1.z;
  L0_L1_vis = float4(sh.L0.M0.w, sh.L1.Mn1.w, sh.L1.M0.w, sh.L1.Mp1.w);
}

SphericalHarmonicL1<float4> triple_product(SphericalHarmonicL1<float4> a,
                                           SphericalHarmonicL1<float4> b)
{

  constexpr float L0_M0_coef = 0.282094792f;
  SphericalHarmonicL1<float4> sh;
  sh.L0.M0 = a.L0.M0 * b.L0.M0;
  sh.L0.M0 += a.L1.Mn1 * b.L1.Mn1;
  sh.L0.M0 += a.L1.M0 * b.L1.M0;
  sh.L0.M0 += a.L1.Mp1 * b.L1.Mp1;
  sh.L0.M0 *= L0_M0_coef;

  sh.L1.Mn1 = L0_M0_coef * (a.L0.M0 * b.L1.Mn1 + b.L0.M0 * a.L1.Mn1);
  sh.L1.M0 = L0_M0_coef * (a.L0.M0 * b.L1.M0 + b.L0.M0 * a.L1.M0);
  sh.L1.Mp1 = L0_M0_coef * (a.L0.M0 * b.L1.Mp1 + b.L0.M0 * a.L1.Mp1);
  return sh;
}

SphericalHarmonicL1<float4> madd(SphericalHarmonicL1<float4> a,
                                 float b,
                                 SphericalHarmonicL1<float4> c)
{
  SphericalHarmonicL1<float4> result;
  result.L0 = BandL0<float4>::madd(a.L0, b, c.L0);
  result.L1 = BandL1<float4>::madd(a.L1, b, c.L1);
  return result;
}

SphericalHarmonicL1<float4> mul(SphericalHarmonicL1<float4> a, float b)
{
  SphericalHarmonicL1<float4> result;
  result.L0 = BandL0<float4>::mul_scalar(a.L0, b);
  result.L1 = BandL1<float4>::mul_scalar(a.L1, b);
  return result;
}

SphericalHarmonicL1<float4> mul(SphericalHarmonicL1<float4> a, float4 b)
{
  SphericalHarmonicL1<float4> result;
  result.L0 = BandL0<float4>::mul(a.L0, b);
  result.L1 = BandL1<float4>::mul(a.L1, b);
  return result;
}

SphericalHarmonicL1<float4> add(SphericalHarmonicL1<float4> a, SphericalHarmonicL1<float4> b)
{
  SphericalHarmonicL1<float4> result;
  result.L0 = BandL0<float4>::add(a.L0, b.L0);
  result.L1 = BandL1<float4>::add(a.L1, b.L1);
  return result;
}

SphericalHarmonicL1<float4> rotate(float3x3 rotation, SphericalHarmonicL1<float4> sh)
{

  float4x3 per_channel = transpose(float3x4(sh.L1.Mp1, sh.L1.Mn1, -sh.L1.M0));

  per_channel[0] = rotation * per_channel[0];
  per_channel[1] = rotation * per_channel[1];
  per_channel[2] = rotation * per_channel[2];
  per_channel[3] = rotation * per_channel[3];

  float3x4 per_coef = transpose(per_channel);
  sh.L1.Mn1 = per_coef[1];
  sh.L1.M0 = -per_coef[2];
  sh.L1.Mp1 = per_coef[0];

  return sh;
}

float4 dot(SphericalHarmonicL1<float4> a, SphericalHarmonicL1<float4> b)
{

  float4x4 a_mat = transpose(float4x4(a.L0.M0, a.L1.Mn1, a.L1.M0, a.L1.Mp1));
  float4x4 b_mat = transpose(float4x4(b.L0.M0, b.L1.Mn1, b.L1.M0, b.L1.Mp1));
  float4 result;
  result[0] = ::dot(a_mat[0], b_mat[0]);
  result[1] = ::dot(a_mat[1], b_mat[1]);
  result[2] = ::dot(a_mat[2], b_mat[2]);
  result[3] = ::dot(a_mat[3], b_mat[3]);
  return result;
}

SphericalHarmonicL1<float4> compress(SphericalHarmonicL1<float4> sh)
{
  SphericalHarmonicL1<float4> result;
  result.L0 = sh.L0;
  float4 fac = safe_rcp(sh.L0.M0 * M_SQRT3);
  result.L1.Mn1 = (sh.L1.Mn1 * fac) * 0.5f + 0.5f;
  result.L1.M0 = (sh.L1.M0 * fac) * 0.5f + 0.5f;
  result.L1.Mp1 = (sh.L1.Mp1 * fac) * 0.5f + 0.5f;
  return result;
}

SphericalHarmonicL1<float4> decompress(SphericalHarmonicL1<float4> sh)
{
  SphericalHarmonicL1<float4> result;
  result.L0 = sh.L0;
  float4 fac = sh.L0.M0 * M_SQRT3;
  result.L1.Mn1 = (sh.L1.Mn1 * 2.0f - 1.0f) * fac;
  result.L1.M0 = (sh.L1.M0 * 2.0f - 1.0f) * fac;
  result.L1.Mp1 = (sh.L1.Mp1 * 2.0f - 1.0f) * fac;
  return result;
}

SphericalHarmonicL1<float4> dering(SphericalHarmonicL1<float4> sh)
{
  float L0_weight = 0.282094792f;
  float L1_weight = 0.488602512f;

  L1_weight *= (2.0f / 3.0f);

  L1_weight += 0.05f;

  const float4x4 m = transpose(float4x4(max(abs(sh.L0.M0) * L0_weight, float4(1e-8f)),
                                        abs(sh.L1.Mn1),
                                        abs(sh.L1.M0),
                                        abs(sh.L1.Mp1)));

  float fac_r = m[0].x / max(1e-8f, length(m[0].yzw) * L1_weight);
  float fac_g = m[1].x / max(1e-8f, length(m[1].yzw) * L1_weight);
  float fac_b = m[2].x / max(1e-8f, length(m[2].yzw) * L1_weight);

  float fac = reduce_min(float3(fac_r, fac_g, fac_b));
  if (fac < 1.0f) {
    sh.L1 = BandL1<float4>::mul(sh.L1, float4(fac));
  }
  return sh;
}

SphericalHarmonicL1<float4> clamp_energy(SphericalHarmonicL1<float4> sh, float clamp_value)
{

  float4x4 per_channel = transpose(float4x4(sh.L0.M0, sh.L1.Mn1, sh.L1.M0, sh.L1.Mp1));

  float3 mag_L1;
  mag_L1.r = length(per_channel[0].yzw);
  mag_L1.g = length(per_channel[1].yzw);
  mag_L1.b = length(per_channel[2].yzw);

  float3 max_sh = abs(sh.L0.M0.rgb) * 0.282094792f + mag_L1 * 0.488602512f;

  float fac = clamp_value * safe_rcp(reduce_max(max_sh));
  if (fac < 1.0f) {
    sh = spherical_harmonics::mul(sh, fac);
  }
  return sh;
}

}
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_math_vector_reduce.bsl.hh",
    "gpu_shader_math_vector_safe.bsl.hh",
];
pub const NAMESPACES: &[&str] = &[
    "spherical_harmonics",
];
pub const STRUCTS: &[&str] = &[
    "BandL0",
    "BandL1",
    "BandL2",
    "BandL3",
    "SphericalHarmonicL1",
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
    FunctionDesc { name: "L0_M0_coef", return_type: "float", params: "float3", attributes: "" },
    FunctionDesc { name: "L1_Mn1_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "L1_M0_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "L1_Mp1_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "L2_Mn2_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "L2_Mn1_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "L2_M0_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "L2_Mp1_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "L2_Mp2_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "L3_Mn3_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "L3_Mn2_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "L3_Mn1_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "L3_M0_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "L3_Mp1_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "L3_Mp2_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "L3_Mp3_coef", return_type: "float", params: "float3 v", attributes: "" },
    FunctionDesc { name: "encode_signal_sample", return_type: "void", params: "float3 direction, T amplitude", attributes: "" },
    FunctionDesc { name: "evaluate", return_type: "T", params: "float3 direction", attributes: "" },
    FunctionDesc { name: "madd", return_type: "BandL0<T>", params: "BandL0<T> a, float b, BandL0<T> c", attributes: "" },
    FunctionDesc { name: "mul_scalar", return_type: "BandL0<T>", params: "BandL0<T> a, float b", attributes: "" },
    FunctionDesc { name: "mul", return_type: "BandL0<T>", params: "BandL0<T> a, T b", attributes: "" },
    FunctionDesc { name: "add", return_type: "BandL0<T>", params: "BandL0<T> a, BandL0<T> b", attributes: "" },
    FunctionDesc { name: "madd", return_type: "BandL1<T>", params: "BandL1<T> a, float b, BandL1<T> c", attributes: "" },
    FunctionDesc { name: "mul_scalar", return_type: "BandL1<T>", params: "BandL1<T> a, float b", attributes: "" },
    FunctionDesc { name: "mul", return_type: "BandL1<T>", params: "BandL1<T> a, T b", attributes: "" },
    FunctionDesc { name: "add", return_type: "BandL1<T>", params: "BandL1<T> a, BandL1<T> b", attributes: "" },
    FunctionDesc { name: "madd", return_type: "BandL2", params: "BandL2 a, float b, BandL2 c", attributes: "" },
    FunctionDesc { name: "mul", return_type: "BandL2", params: "BandL2 a, float b", attributes: "" },
    FunctionDesc { name: "add", return_type: "BandL2", params: "BandL2 a, BandL2 b", attributes: "" },
    FunctionDesc { name: "madd", return_type: "BandL3", params: "BandL3 a, float b, BandL3 c", attributes: "" },
    FunctionDesc { name: "mul", return_type: "BandL3", params: "BandL3 a, float b", attributes: "" },
    FunctionDesc { name: "add", return_type: "BandL3", params: "BandL3 a, BandL3 b", attributes: "" },
    FunctionDesc { name: "evaluate_lambert", return_type: "T", params: "float3 N", attributes: "" },
    FunctionDesc { name: "evaluate_lambert_non_linear", return_type: "float3", params: "float3 N", attributes: "" },
    FunctionDesc { name: "evaluate_non_linear", return_type: "float", params: "float3 N, float R0, float3 R1", attributes: "" },
    FunctionDesc { name: "unpack", return_type: "SphericalHarmonicL1<float4>", params: "float4 L0_L1_a, float4 L0_L1_b, float4 L0_L1_c, float4 L0_L1_vis", attributes: "" },
    FunctionDesc { name: "pack", return_type: "void", params: "SphericalHarmonicL1<float4> sh, float4 &L0_L1_a, float4 &L0_L1_b, float4 &L0_L1_c, float4 &L0_L1_vis", attributes: "" },
    FunctionDesc { name: "triple_product", return_type: "SphericalHarmonicL1<float4>", params: "SphericalHarmonicL1<float4> a, SphericalHarmonicL1<float4> b", attributes: "" },
    FunctionDesc { name: "madd", return_type: "SphericalHarmonicL1<float4>", params: "SphericalHarmonicL1<float4> a, float b, SphericalHarmonicL1<float4> c", attributes: "" },
    FunctionDesc { name: "mul", return_type: "SphericalHarmonicL1<float4>", params: "SphericalHarmonicL1<float4> a, float b", attributes: "" },
    FunctionDesc { name: "mul", return_type: "SphericalHarmonicL1<float4>", params: "SphericalHarmonicL1<float4> a, float4 b", attributes: "" },
    FunctionDesc { name: "add", return_type: "SphericalHarmonicL1<float4>", params: "SphericalHarmonicL1<float4> a, SphericalHarmonicL1<float4> b", attributes: "" },
    FunctionDesc { name: "rotate", return_type: "SphericalHarmonicL1<float4>", params: "float3x3 rotation, SphericalHarmonicL1<float4> sh", attributes: "" },
    FunctionDesc { name: "dot", return_type: "float4", params: "SphericalHarmonicL1<float4> a, SphericalHarmonicL1<float4> b", attributes: "" },
    FunctionDesc { name: "compress", return_type: "SphericalHarmonicL1<float4>", params: "SphericalHarmonicL1<float4> sh", attributes: "" },
    FunctionDesc { name: "decompress", return_type: "SphericalHarmonicL1<float4>", params: "SphericalHarmonicL1<float4> sh", attributes: "" },
    FunctionDesc { name: "dering", return_type: "SphericalHarmonicL1<float4>", params: "SphericalHarmonicL1<float4> sh", attributes: "" },
    FunctionDesc { name: "clamp_energy", return_type: "SphericalHarmonicL1<float4>", params: "SphericalHarmonicL1<float4> sh, float clamp_value", attributes: "" },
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

/// Real SH basis, bands 0 and 1, for a unit direction.
pub fn sh_basis_l0_l1(d: Vec3) -> [f32; 4] {
    [0.28209479, -0.48860251 * d[1], 0.48860251 * d[2], -0.48860251 * d[0]]
}
/// Band-2 basis terms (5 coefficients) for a unit direction.
pub fn sh_basis_l2(d: Vec3) -> [f32; 5] {
    let (x, y, z) = (d[0], d[1], d[2]);
    [1.09254843 * x * y, -1.09254843 * y * z,
     0.31539157 * (3.0 * z * z - 1.0), -1.09254843 * x * z,
     0.54627422 * (x * x - y * y)]
}
pub fn sh_evaluate_l0_l1(coeffs: [Vec3; 4], d: Vec3) -> Vec3 {
    let b = sh_basis_l0_l1(d);
    let mut r = [0.0; 3];
    for i in 0..4 { for c in 0..3 { r[c] += coeffs[i][c] * b[i]; } }
    r
}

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
