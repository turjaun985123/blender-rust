//! Compute shader `compositor_convert.glsl`: embedded source, descriptors and CPU reference.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_convert.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 800;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The shader source being ported, embedded verbatim as data.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_convert_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_convert_float2_to_color)

#include "gpu_shader_compositor_texture_utilities.glsl"
#include "gpu_shader_compositor_type_conversion.glsl"

/* --------------------------------------------------------------------
 * Float to other.
 */

void convert_float_to_int()
{
  auto &sampler_in = sampler_get(compositor_convert_float_to_int, input_tx);
  auto &image_out = image_get(compositor_convert_float_to_int, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float_to_int(value.x), int3(0)));
}

void convert_float_to_int2()
{
  auto &sampler_in = sampler_get(compositor_convert_float_to_int2, input_tx);
  auto &image_out = image_get(compositor_convert_float_to_int2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float_to_int2(value.x), int2(0)));
}

void convert_float_to_int3()
{
  auto &sampler_in = sampler_get(compositor_convert_float_to_int3, input_tx);
  auto &image_out = image_get(compositor_convert_float_to_int3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float_to_int3(value.x), 0));
}

void convert_float_to_float2()
{
  auto &sampler_in = sampler_get(compositor_convert_float_to_float2, input_tx);
  auto &image_out = image_get(compositor_convert_float_to_float2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float_to_float2(value.x), float2(0.0f)));
}

void convert_float_to_float3()
{
  auto &sampler_in = sampler_get(compositor_convert_float_to_float3, input_tx);
  auto &image_out = image_get(compositor_convert_float_to_float3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float_to_float3(value.x), 0.0f));
}

void convert_float_to_color()
{
  auto &sampler_in = sampler_get(compositor_convert_float_to_color, input_tx);
  auto &image_out = image_get(compositor_convert_float_to_color, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float_to_color(value.x)));
}

void convert_float_to_float4()
{
  auto &sampler_in = sampler_get(compositor_convert_float_to_float4, input_tx);
  auto &image_out = image_get(compositor_convert_float_to_float4, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float_to_float4(value.x)));
}

void convert_float_to_bool()
{
  auto &sampler_in = sampler_get(compositor_convert_float_to_bool, input_tx);
  auto &image_out = image_get(compositor_convert_float_to_bool, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float_to_bool(value.x)));
}

void convert_float_to_quaternion()
{
  auto &sampler_in = sampler_get(compositor_convert_float_to_quaternion, input_tx);
  auto &image_out = image_get(compositor_convert_float_to_quaternion, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float_to_quaternion(value.x));
}

/* --------------------------------------------------------------------
 * Float2 to other.
 */

void convert_float2_to_float()
{
  auto &sampler_in = sampler_get(compositor_convert_float2_to_float, input_tx);
  auto &image_out = image_get(compositor_convert_float2_to_float, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float2_to_float(value.xy), float3(0.0f)));
}

void convert_float2_to_int()
{
  auto &sampler_in = sampler_get(compositor_convert_float2_to_int, input_tx);
  auto &image_out = image_get(compositor_convert_float2_to_int, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float2_to_int(value.xy), int3(0)));
}

void convert_float2_to_int2()
{
  auto &sampler_in = sampler_get(compositor_convert_float2_to_int2, input_tx);
  auto &image_out = image_get(compositor_convert_float2_to_int2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float2_to_int2(value.xy), int2(0)));
}

void convert_float2_to_int3()
{
  auto &sampler_in = sampler_get(compositor_convert_float2_to_int3, input_tx);
  auto &image_out = image_get(compositor_convert_float2_to_int3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float2_to_int3(value.xy), 0));
}

void convert_float2_to_float3()
{
  auto &sampler_in = sampler_get(compositor_convert_float2_to_float3, input_tx);
  auto &image_out = image_get(compositor_convert_float2_to_float3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float2_to_float3(value.xy), 0.0f));
}

void convert_float2_to_color()
{
  auto &sampler_in = sampler_get(compositor_convert_float2_to_color, input_tx);
  auto &image_out = image_get(compositor_convert_float2_to_color, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float2_to_color(value.xy)));
}

void convert_float2_to_float4()
{
  auto &sampler_in = sampler_get(compositor_convert_float2_to_float4, input_tx);
  auto &image_out = image_get(compositor_convert_float2_to_float4, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float2_to_float4(value.xy)));
}

void convert_float2_to_bool()
{
  auto &sampler_in = sampler_get(compositor_convert_float2_to_bool, input_tx);
  auto &image_out = image_get(compositor_convert_float2_to_bool, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float2_to_bool(value.xy)));
}

void convert_float2_to_quaternion()
{
  auto &sampler_in = sampler_get(compositor_convert_float2_to_quaternion, input_tx);
  auto &image_out = image_get(compositor_convert_float2_to_quaternion, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float2_to_quaternion(value.xy));
}

/* --------------------------------------------------------------------
 * Float3 to other.
 */

void convert_float3_to_float()
{
  auto &sampler_in = sampler_get(compositor_convert_float3_to_float, input_tx);
  auto &image_out = image_get(compositor_convert_float3_to_float, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float3_to_float(value.xyz), float3(0.0f)));
}

void convert_float3_to_int()
{
  auto &sampler_in = sampler_get(compositor_convert_float3_to_int, input_tx);
  auto &image_out = image_get(compositor_convert_float3_to_int, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float3_to_int(value.xyz), int3(0)));
}

void convert_float3_to_int2()
{
  auto &sampler_in = sampler_get(compositor_convert_float3_to_int2, input_tx);
  auto &image_out = image_get(compositor_convert_float3_to_int2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float3_to_int2(value.xyz), int2(0)));
}

void convert_float3_to_int3()
{
  auto &sampler_in = sampler_get(compositor_convert_float3_to_int3, input_tx);
  auto &image_out = image_get(compositor_convert_float3_to_int3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float3_to_int3(value.xyz), 0));
}

void convert_float3_to_float2()
{
  auto &sampler_in = sampler_get(compositor_convert_float3_to_float2, input_tx);
  auto &image_out = image_get(compositor_convert_float3_to_float2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float3_to_float2(value.xyz), float2(0.0f)));
}

void convert_float3_to_color()
{
  auto &sampler_in = sampler_get(compositor_convert_float3_to_color, input_tx);
  auto &image_out = image_get(compositor_convert_float3_to_color, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float3_to_color(value.xyz)));
}

void convert_float3_to_float4()
{
  auto &sampler_in = sampler_get(compositor_convert_float3_to_float4, input_tx);
  auto &image_out = image_get(compositor_convert_float3_to_float4, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float3_to_float4(value.xyz)));
}

void convert_float3_to_bool()
{
  auto &sampler_in = sampler_get(compositor_convert_float3_to_bool, input_tx);
  auto &image_out = image_get(compositor_convert_float3_to_bool, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float3_to_bool(value.xyz)));
}

void convert_float3_to_quaternion()
{
  auto &sampler_in = sampler_get(compositor_convert_float3_to_quaternion, input_tx);
  auto &image_out = image_get(compositor_convert_float3_to_quaternion, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float3_to_quaternion(value.xyz));
}

/* --------------------------------------------------------------------
 * Float4 to other.
 */

void convert_float4_to_float()
{
  auto &sampler_in = sampler_get(compositor_convert_float4_to_float, input_tx);
  auto &image_out = image_get(compositor_convert_float4_to_float, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float4_to_float(value), float3(0.0f)));
}

void convert_float4_to_int()
{
  auto &sampler_in = sampler_get(compositor_convert_float4_to_int, input_tx);
  auto &image_out = image_get(compositor_convert_float4_to_int, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float4_to_int(value), int3(0)));
}

void convert_float4_to_int2()
{
  auto &sampler_in = sampler_get(compositor_convert_float4_to_int2, input_tx);
  auto &image_out = image_get(compositor_convert_float4_to_int2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float4_to_int2(value), int2(0)));
}

void convert_float4_to_int3()
{
  auto &sampler_in = sampler_get(compositor_convert_float4_to_int3, input_tx);
  auto &image_out = image_get(compositor_convert_float4_to_int3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float4_to_int3(value), 0));
}

void convert_float4_to_float2()
{
  auto &sampler_in = sampler_get(compositor_convert_float4_to_float2, input_tx);
  auto &image_out = image_get(compositor_convert_float4_to_float2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float4_to_float2(value), float2(0.0f)));
}

void convert_float4_to_float3()
{
  auto &sampler_in = sampler_get(compositor_convert_float4_to_float3, input_tx);
  auto &image_out = image_get(compositor_convert_float4_to_float3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float4_to_float3(value), 0.0f));
}

void convert_float4_to_color()
{
  auto &sampler_in = sampler_get(compositor_convert_float4_to_color, input_tx);
  auto &image_out = image_get(compositor_convert_float4_to_color, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(float4_to_color(value)));
}

void convert_float4_to_bool()
{
  auto &sampler_in = sampler_get(compositor_convert_float4_to_bool, input_tx);
  auto &image_out = image_get(compositor_convert_float4_to_bool, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(float4_to_bool(value)));
}

void convert_float4_to_quaternion()
{
  auto &sampler_in = sampler_get(compositor_convert_float4_to_quaternion, input_tx);
  auto &image_out = image_get(compositor_convert_float4_to_quaternion, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4_to_quaternion(value));
}

/* --------------------------------------------------------------------
 * Color to other.
 */

void convert_color_to_float()
{
  auto &sampler_in = sampler_get(compositor_convert_color_to_float, input_tx);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  auto &image_out = image_get(compositor_convert_color_to_float, output_img);
  auto &luma_coefs = push_constant_get(compositor_convert_color_to_float,
                                       luminance_coefficients_u);
  imageStore(image_out, texel, float4(color_to_float(value, luma_coefs)));
}

void convert_color_to_int()
{
  auto &sampler_in = sampler_get(compositor_convert_color_to_int, input_tx);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  auto &image_out = image_get(compositor_convert_color_to_int, output_img);
  auto &luma_coefs = push_constant_get(compositor_convert_color_to_int, luminance_coefficients_u);
  imageStore(image_out, texel, int4(color_to_int(value, luma_coefs)));
}

void convert_color_to_int2()
{
  auto &sampler_in = sampler_get(compositor_convert_color_to_int2, input_tx);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  auto &image_out = image_get(compositor_convert_color_to_int2, output_img);
  imageStore(image_out, texel, int4(color_to_int2(value), int2(0)));
}

void convert_color_to_int3()
{
  auto &sampler_in = sampler_get(compositor_convert_color_to_int3, input_tx);
  auto &image_out = image_get(compositor_convert_color_to_int3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(color_to_int3(value), 0));
}

void convert_color_to_float2()
{
  auto &sampler_in = sampler_get(compositor_convert_color_to_float2, input_tx);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  auto &image_out = image_get(compositor_convert_color_to_float2, output_img);
  imageStore(image_out, texel, float4(color_to_float2(value), float2(0.0f)));
}

void convert_color_to_float3()
{
  auto &sampler_in = sampler_get(compositor_convert_color_to_float3, input_tx);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  auto &image_out = image_get(compositor_convert_color_to_float3, output_img);
  imageStore(image_out, texel, float4(color_to_float3(value), 0.0f));
}

void convert_color_to_float4()
{
  auto &sampler_in = sampler_get(compositor_convert_color_to_float4, input_tx);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  auto &image_out = image_get(compositor_convert_color_to_float4, output_img);
  imageStore(image_out, texel, float4(color_to_float4(value)));
}

void convert_color_to_bool()
{
  auto &sampler_in = sampler_get(compositor_convert_color_to_bool, input_tx);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  auto &image_out = image_get(compositor_convert_color_to_bool, output_img);
  auto &luma_coefs = push_constant_get(compositor_convert_color_to_bool, luminance_coefficients_u);
  imageStore(image_out, texel, int4(color_to_bool(value, luma_coefs)));
}

void convert_color_to_alpha()
{
  auto &sampler_in = sampler_get(compositor_convert_color_to_alpha, input_tx);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  auto &image_out = image_get(compositor_convert_color_to_alpha, output_img);
  imageStore(image_out, texel, float4(value.a));
}

/* --------------------------------------------------------------------
 * Int to other.
 */

void convert_int_to_int2()
{
  auto &sampler_in = sampler_get(compositor_convert_int_to_int2, input_tx);
  auto &image_out = image_get(compositor_convert_int_to_int2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(int_to_int2(value.x), int2(0)));
}

void convert_int_to_int3()
{
  auto &sampler_in = sampler_get(compositor_convert_int_to_int3, input_tx);
  auto &image_out = image_get(compositor_convert_int_to_int3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(int_to_int3(value.x), 0));
}

void convert_int_to_float()
{
  auto &sampler_in = sampler_get(compositor_convert_int_to_float, input_tx);
  auto &image_out = image_get(compositor_convert_int_to_float, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int_to_float(value.x), float3(0.0f)));
}

void convert_int_to_float2()
{
  auto &sampler_in = sampler_get(compositor_convert_int_to_float2, input_tx);
  auto &image_out = image_get(compositor_convert_int_to_float2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int_to_float2(value.x), float2(0.0f)));
}

void convert_int_to_float3()
{
  auto &sampler_in = sampler_get(compositor_convert_int_to_float3, input_tx);
  auto &image_out = image_get(compositor_convert_int_to_float3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int_to_float3(value.x), 0.0f));
}

void convert_int_to_color()
{
  auto &sampler_in = sampler_get(compositor_convert_int_to_color, input_tx);
  auto &image_out = image_get(compositor_convert_int_to_color, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int_to_color(value.x)));
}

void convert_int_to_float4()
{
  auto &sampler_in = sampler_get(compositor_convert_int_to_float4, input_tx);
  auto &image_out = image_get(compositor_convert_int_to_float4, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int_to_float4(value.x)));
}

void convert_int_to_bool()
{
  auto &sampler_in = sampler_get(compositor_convert_int_to_bool, input_tx);
  auto &image_out = image_get(compositor_convert_int_to_bool, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(int_to_bool(value.x)));
}

/* --------------------------------------------------------------------
 * Int2 to other.
 */

void convert_int2_to_int()
{
  auto &sampler_in = sampler_get(compositor_convert_int2_to_int, input_tx);
  auto &image_out = image_get(compositor_convert_int2_to_int, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(int2_to_int(value.xy), int3(0)));
}

void convert_int2_to_int3()
{
  auto &sampler_in = sampler_get(compositor_convert_int2_to_int3, input_tx);
  auto &image_out = image_get(compositor_convert_int2_to_int3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(int2_to_int3(value.xy), 0));
}

void convert_int2_to_float()
{
  auto &sampler_in = sampler_get(compositor_convert_int2_to_float, input_tx);
  auto &image_out = image_get(compositor_convert_int2_to_float, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int2_to_float(value.xy), float3(0.0f)));
}

void convert_int2_to_float2()
{
  auto &sampler_in = sampler_get(compositor_convert_int2_to_float2, input_tx);
  auto &image_out = image_get(compositor_convert_int2_to_float2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int2_to_float2(value.xy), float2(0.0f)));
}

void convert_int2_to_float3()
{
  auto &sampler_in = sampler_get(compositor_convert_int2_to_float3, input_tx);
  auto &image_out = image_get(compositor_convert_int2_to_float3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int2_to_float3(value.xy), 0.0f));
}

void convert_int2_to_color()
{
  auto &sampler_in = sampler_get(compositor_convert_int2_to_color, input_tx);
  auto &image_out = image_get(compositor_convert_int2_to_color, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int2_to_color(value.xy)));
}

void convert_int2_to_float4()
{
  auto &sampler_in = sampler_get(compositor_convert_int2_to_float4, input_tx);
  auto &image_out = image_get(compositor_convert_int2_to_float4, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int2_to_float4(value.xy)));
}

void convert_int2_to_bool()
{
  auto &sampler_in = sampler_get(compositor_convert_int2_to_bool, input_tx);
  auto &image_out = image_get(compositor_convert_int2_to_bool, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(int2_to_bool(value.xy)));
}

/* --------------------------------------------------------------------
 * Int3 to other.
 */

void convert_int3_to_int()
{
  auto &sampler_in = sampler_get(compositor_convert_int3_to_int, input_tx);
  auto &image_out = image_get(compositor_convert_int3_to_int, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(int3_to_int(value.xyz), int3(0)));
}

void convert_int3_to_int2()
{
  auto &sampler_in = sampler_get(compositor_convert_int3_to_int2, input_tx);
  auto &image_out = image_get(compositor_convert_int3_to_int2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(int3_to_int2(value.xyz), int2(0)));
}

void convert_int3_to_float()
{
  auto &sampler_in = sampler_get(compositor_convert_int3_to_float, input_tx);
  auto &image_out = image_get(compositor_convert_int3_to_float, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int3_to_float(value.xyz), float3(0.0f)));
}

void convert_int3_to_float2()
{
  auto &sampler_in = sampler_get(compositor_convert_int3_to_float2, input_tx);
  auto &image_out = image_get(compositor_convert_int3_to_float2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int3_to_float2(value.xyz), float2(0.0f)));
}

void convert_int3_to_float3()
{
  auto &sampler_in = sampler_get(compositor_convert_int3_to_float3, input_tx);
  auto &image_out = image_get(compositor_convert_int3_to_float3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int3_to_float3(value.xyz), 0.0f));
}

void convert_int3_to_color()
{
  auto &sampler_in = sampler_get(compositor_convert_int3_to_color, input_tx);
  auto &image_out = image_get(compositor_convert_int3_to_color, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int3_to_color(value.xyz)));
}

void convert_int3_to_float4()
{
  auto &sampler_in = sampler_get(compositor_convert_int3_to_float4, input_tx);
  auto &image_out = image_get(compositor_convert_int3_to_float4, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(int3_to_float4(value.xyz)));
}

void convert_int3_to_bool()
{
  auto &sampler_in = sampler_get(compositor_convert_int3_to_bool, input_tx);
  auto &image_out = image_get(compositor_convert_int3_to_bool, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(int3_to_bool(value.xyz)));
}

/* --------------------------------------------------------------------
 * Bool to other.
 */

void convert_bool_to_float()
{
  auto &sampler_in = sampler_get(compositor_convert_bool_to_float, input_tx);
  auto &image_out = image_get(compositor_convert_bool_to_float, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(bool_to_float(bool(value.x)), float3(0.0f)));
}

void convert_bool_to_int()
{
  auto &sampler_in = sampler_get(compositor_convert_bool_to_int, input_tx);
  auto &image_out = image_get(compositor_convert_bool_to_int, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(bool_to_int(bool(value.x)), int3(0)));
}

void convert_bool_to_int2()
{
  auto &sampler_in = sampler_get(compositor_convert_bool_to_int2, input_tx);
  auto &image_out = image_get(compositor_convert_bool_to_int2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(bool_to_int2(bool(value.x)), int2(0)));
}

void convert_bool_to_int3()
{
  auto &sampler_in = sampler_get(compositor_convert_bool_to_int3, input_tx);
  auto &image_out = image_get(compositor_convert_bool_to_int3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, int4(bool_to_int3(bool(value.x)), 0));
}

void convert_bool_to_float2()
{
  auto &sampler_in = sampler_get(compositor_convert_bool_to_float2, input_tx);
  auto &image_out = image_get(compositor_convert_bool_to_float2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(bool_to_float2(bool(value.x)), float2(0.0f)));
}

void convert_bool_to_float3()
{
  auto &sampler_in = sampler_get(compositor_convert_bool_to_float3, input_tx);
  auto &image_out = image_get(compositor_convert_bool_to_float3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(bool_to_float3(bool(value.x)), 0.0f));
}

void convert_bool_to_color()
{
  auto &sampler_in = sampler_get(compositor_convert_bool_to_color, input_tx);
  auto &image_out = image_get(compositor_convert_bool_to_color, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(bool_to_color(bool(value.x))));
}

void convert_bool_to_float4()
{
  auto &sampler_in = sampler_get(compositor_convert_bool_to_float4, input_tx);
  auto &image_out = image_get(compositor_convert_bool_to_float4, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  int4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(bool_to_float4(bool(value.x))));
}

/* --------------------------------------------------------------------
 * Float4x4 to other.
 */

void convert_float4x4_to_quaternion()
{
  auto &sampler_in = sampler_get(compositor_convert_float4x4_to_quaternion, input_tx);
  auto &image_out = image_get(compositor_convert_float4x4_to_quaternion, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4x4 mat = texture_load_float4x4(sampler_in, texel);
  imageStore(image_out, texel, float4x4_to_quaternion(mat));
}

/* --------------------------------------------------------------------
 * Quaternion to other.
 */

void convert_quaternion_to_float2()
{
  auto &sampler_in = sampler_get(compositor_convert_quaternion_to_float2, input_tx);
  auto &image_out = image_get(compositor_convert_quaternion_to_float2, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(quaternion_to_float2(value), 0.0f, 0.0f));
}

void convert_quaternion_to_float3()
{
  auto &sampler_in = sampler_get(compositor_convert_quaternion_to_float3, input_tx);
  auto &image_out = image_get(compositor_convert_quaternion_to_float3, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(quaternion_to_float3(value), 0.0f));
}

void convert_quaternion_to_float4()
{
  auto &sampler_in = sampler_get(compositor_convert_quaternion_to_float4, input_tx);
  auto &image_out = image_get(compositor_convert_quaternion_to_float4, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  imageStore(image_out, texel, float4(quaternion_to_float4(value)));
}

void convert_quaternion_to_float4x4()
{
  auto &sampler_in = sampler_get(compositor_convert_quaternion_to_float4x4, input_tx);
  auto &image_out = image_get(compositor_convert_quaternion_to_float4x4, output_img);
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float4 value = texture_load(sampler_in, texel);
  float4x4 mat = quaternion_to_float4x4(value);
  imageStore(image_out, int3(texel, 0), mat[0]);
  imageStore(image_out, int3(texel, 1), mat[1]);
  imageStore(image_out, int3(texel, 2), mat[2]);
  imageStore(image_out, int3(texel, 3), mat[3]);
}
"#;

/// Shader stage of this program.
pub const STAGE: &str = "compute";
/// Workgroup local size (from the source where declared, else the compositor default).
pub const LOCAL_SIZE: [u32; 2] = [16, 16];
pub const CREATE_INFOS: &[&str] = &[
    "compositor_convert_float2_to_color",
];
pub const INCLUDES: &[&str] = &[
    "infos/compositor_convert_infos.hh",
    "gpu_shader_compositor_texture_utilities.glsl",
    "gpu_shader_compositor_type_conversion.glsl",
];
pub const FUNCTIONS: &[&str] = &[
    "convert_float_to_int",
    "convert_float_to_int2",
    "convert_float_to_int3",
    "convert_float_to_float2",
    "convert_float_to_float3",
    "convert_float_to_color",
    "convert_float_to_float4",
    "convert_float_to_bool",
    "convert_float_to_quaternion",
    "convert_float2_to_float",
    "convert_float2_to_int",
    "convert_float2_to_int2",
    "convert_float2_to_int3",
    "convert_float2_to_float3",
    "convert_float2_to_color",
    "convert_float2_to_float4",
    "convert_float2_to_bool",
    "convert_float2_to_quaternion",
    "convert_float3_to_float",
    "convert_float3_to_int",
    "convert_float3_to_int2",
    "convert_float3_to_int3",
    "convert_float3_to_float2",
    "convert_float3_to_color",
    "convert_float3_to_float4",
    "convert_float3_to_bool",
    "convert_float3_to_quaternion",
    "convert_float4_to_float",
    "convert_float4_to_int",
    "convert_float4_to_int2",
    "convert_float4_to_int3",
    "convert_float4_to_float2",
    "convert_float4_to_float3",
    "convert_float4_to_color",
    "convert_float4_to_bool",
    "convert_float4_to_quaternion",
    "convert_color_to_float",
    "convert_color_to_int",
    "convert_color_to_int2",
    "convert_color_to_int3",
    "convert_color_to_float2",
    "convert_color_to_float3",
    "convert_color_to_float4",
    "convert_color_to_bool",
    "convert_color_to_alpha",
    "convert_int_to_int2",
    "convert_int_to_int3",
    "convert_int_to_float",
    "convert_int_to_float2",
    "convert_int_to_float3",
    "convert_int_to_color",
    "convert_int_to_float4",
    "convert_int_to_bool",
    "convert_int2_to_int",
    "convert_int2_to_int3",
    "convert_int2_to_float",
    "convert_int2_to_float2",
    "convert_int2_to_float3",
    "convert_int2_to_color",
    "convert_int2_to_float4",
    "convert_int2_to_bool",
    "convert_int3_to_int",
    "convert_int3_to_int2",
    "convert_int3_to_float",
    "convert_int3_to_float2",
    "convert_int3_to_float3",
    "convert_int3_to_color",
    "convert_int3_to_float4",
    "convert_int3_to_bool",
    "convert_bool_to_float",
    "convert_bool_to_int",
    "convert_bool_to_int2",
    "convert_bool_to_int3",
    "convert_bool_to_float2",
    "convert_bool_to_float3",
    "convert_bool_to_color",
    "convert_bool_to_float4",
    "convert_float4x4_to_quaternion",
    "convert_quaternion_to_float2",
    "convert_quaternion_to_float3",
    "convert_quaternion_to_float4",
    "convert_quaternion_to_float4x4",
];
pub const TEXTURE_BINDINGS: &[&str] = &[
    "input_tx",
];
pub const IMAGE_BINDINGS: &[&str] = &[
    "output_img",
];
pub const PUSH_CONSTANTS: &[&str] = &[];

/// Minimal CPU image used by the reference implementation: RGBA float texels,
/// row-major, with clamp-to-edge loads like the GPU samplers used upstream.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageBuffer {
    pub width: u32,
    pub height: u32,
    pub texels: Vec<[f32; 4]>,
}

impl ImageBuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height, texels: vec![[0.0; 4]; (width * height) as usize] }
    }
    pub fn load(&self, x: i32, y: i32) -> [f32; 4] {
        if self.width == 0 || self.height == 0 { return [0.0; 4]; }
        let cx = x.clamp(0, self.width as i32 - 1) as u32;
        let cy = y.clamp(0, self.height as i32 - 1) as u32;
        self.texels[(cy * self.width + cx) as usize]
    }
    pub fn store(&mut self, x: i32, y: i32, color: [f32; 4]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 { return; }
        self.texels[(y as u32 * self.width + x as u32) as usize] = color;
    }
}

/// Workgroup counts needed to cover an image of the given size.
pub fn dispatch_plan(width: u32, height: u32) -> [u32; 2] {
    let [lx, ly] = LOCAL_SIZE;
    [width.div_ceil(lx.max(1)), height.div_ceil(ly.max(1))]
}

/// CPU reference: execute a per-texel kernel over the whole image, mirroring
/// the compute dispatch where each invocation handles one texel.
pub fn cpu_dispatch<F: Fn(&ImageBuffer, i32, i32) -> [f32; 4]>(input: &ImageBuffer, kernel: F) -> ImageBuffer {
    let mut out = ImageBuffer::new(input.width, input.height);
    for y in 0..input.height as i32 {
        for x in 0..input.width as i32 {
            out.store(x, y, kernel(input, x, y));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_and_descriptors_present() {
        assert!(!SHADER_SOURCE.is_empty());
        assert_eq!(STAGE, "compute");
        assert!(LOCAL_SIZE[0] > 0 && LOCAL_SIZE[1] > 0);
    }

    #[test]
    fn dispatch_covers_image() {
        let plan = dispatch_plan(LOCAL_SIZE[0] + 1, LOCAL_SIZE[1]);
        assert_eq!(plan, [2, 1]);
        let mut img = ImageBuffer::new(2, 2);
        img.store(1, 1, [1.0, 0.5, 0.25, 1.0]);
        assert_eq!(img.load(99, 99), [1.0, 0.5, 0.25, 1.0]);
    }
}
