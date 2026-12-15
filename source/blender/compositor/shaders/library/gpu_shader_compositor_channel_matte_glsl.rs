//! Rust port of upstream Blender file `source/blender/compositor/shaders/library/gpu_shader_compositor_channel_matte.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.
//! `CMP_NODE_*` values were checked against DNA_node_types.h.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/library/gpu_shader_compositor_channel_matte.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 126;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Pipeline stage this shader belongs to. `Library` shaders define
/// helper/node functions and have no entry point of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage {
    Compute,
    Library,
}

/// Stage of this shader.
pub const STAGE: ShaderStage = ShaderStage::Library;

/// Shader create-info name(s) declared in the source, if any.
pub const CREATE_INFO_NAMES: &[&str] = &[];

/// Files included by the shader, in source order.
pub const INCLUDES: &[&str] = &["gpu_shader_common_color_utils.bsl.hh"];

/// Preprocessor defines as `(name, value)`; the value is empty for
/// flag-style defines and function-like names keep their parameter list.
pub const DEFINES: &[(&str, &str)] = &[
    ("CMP_NODE_CHANNEL_MATTE_CS_RGB", "0"),
    ("CMP_NODE_CHANNEL_MATTE_CS_HSV", "1"),
    ("CMP_NODE_CHANNEL_MATTE_CS_YUV", "2"),
    ("CMP_NODE_CHANNEL_MATTE_CS_YCC", "3"),
    ("CMP_NODE_CHANNEL_MATTE_LIMIT_ALGORITHM_SINGLE", "0"),
    ("CMP_NODE_CHANNEL_MATTE_LIMIT_ALGORITHM_MAX", "1"),
];

/// One function defined by the shader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSig {
    pub name: &'static str,
    pub return_type: &'static str,
    /// Parameter list exactly as declared, whitespace-normalised.
    pub params: &'static str,
    /// True for `[[node]]` functions exposed to the node tree.
    pub is_node: bool,
}

/// Functions defined by the shader, in source order.
pub const FUNCTIONS: &[FunctionSig] = &[
    FunctionSig { name: "compute_channels", return_type: "float3", params: "const float4 color, const int color_space", is_node: false },
    FunctionSig { name: "get_channel_index", return_type: "int", params: "const int color_space, const int rgb_channel, const int hsv_channel, const int yuv_channel, const int ycc_channel", is_node: false },
    FunctionSig { name: "compute_limit_channels", return_type: "int2", params: "const int limit_method, const int matte_channel, const int limit_channel", is_node: false },
    FunctionSig { name: "node_composite_channel_matte", return_type: "void", params: "const float4 color, const float minimum, const float maximum, const int color_space, const int rgb_key_channel, const int hsv_key_channel, const int yuv_key_channel, const int ycc_key_channel, const int limit_method, const int rgb_limit_channel, const int hsv_limit_channel, const int yuv_limit_channel, const int ycc_limit_channel, float4 &output_color, float &matte", is_node: true },
    FunctionSig { name: "if", return_type: "else", params: "alpha < minimum", is_node: false },
];

/// Texture (`*_tx`) and image (`*_img`) identifiers the shader
/// references; their slots/formats live in the matching create-info.
pub const BINDING_IDENTIFIERS: &[&str] = &[];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &[];

/// Numeric constants mirrored for host-side use.
pub const CMP_NODE_CHANNEL_MATTE_CS_RGB: i64 = 0;
pub const CMP_NODE_CHANNEL_MATTE_CS_HSV: i64 = 1;
pub const CMP_NODE_CHANNEL_MATTE_CS_YUV: i64 = 2;
pub const CMP_NODE_CHANNEL_MATTE_CS_YCC: i64 = 3;
pub const CMP_NODE_CHANNEL_MATTE_LIMIT_ALGORITHM_SINGLE: i64 = 0;
pub const CMP_NODE_CHANNEL_MATTE_LIMIT_ALGORITHM_MAX: i64 = 1;

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "gpu_shader_common_color_utils.bsl.hh"

#define CMP_NODE_CHANNEL_MATTE_CS_RGB 0
#define CMP_NODE_CHANNEL_MATTE_CS_HSV 1
#define CMP_NODE_CHANNEL_MATTE_CS_YUV 2
#define CMP_NODE_CHANNEL_MATTE_CS_YCC 3

#define CMP_NODE_CHANNEL_MATTE_LIMIT_ALGORITHM_SINGLE 0
#define CMP_NODE_CHANNEL_MATTE_LIMIT_ALGORITHM_MAX 1

float3 compute_channels(const float4 color, const int color_space)
{
  switch (color_space) {
    case CMP_NODE_CHANNEL_MATTE_CS_RGB: {
      return color.xyz();
    }
    case CMP_NODE_CHANNEL_MATTE_CS_HSV: {
      float4 hsv;
      rgb_to_hsv(color, hsv);
      return hsv.xyz();
    }
    case CMP_NODE_CHANNEL_MATTE_CS_YUV: {
      float4 yuv;
      rgba_to_yuva_itu_709(color, yuv);
      return yuv.xyz();
    }
    case CMP_NODE_CHANNEL_MATTE_CS_YCC: {
      float4 ycc;
      rgba_to_ycca_itu_709(color, ycc);
      return ycc.xyz();
    }
  }

  return color.xyz();
}

int get_channel_index(const int color_space,
                      const int rgb_channel,
                      const int hsv_channel,
                      const int yuv_channel,
                      const int ycc_channel)
{
  switch (color_space) {
    case CMP_NODE_CHANNEL_MATTE_CS_RGB:
      return rgb_channel;
    case CMP_NODE_CHANNEL_MATTE_CS_HSV:
      return hsv_channel;
    case CMP_NODE_CHANNEL_MATTE_CS_YUV:
      return yuv_channel;
    case CMP_NODE_CHANNEL_MATTE_CS_YCC:
      return ycc_channel;
  }

  return 0;
}

/* Compute the indices of the channels used to compute the limit value. We always assume the limit
 * algorithm is Max, if it is a single limit channel, store it in both limit channels, because
 * the maximum of two identical values is the same value. */
int2 compute_limit_channels(const int limit_method,
                            const int matte_channel,
                            const int limit_channel)
{
  /* If the algorithm is Max, store the indices of the other two channels other than the matte
   * channel. */
  if (limit_method == CMP_NODE_CHANNEL_MATTE_LIMIT_ALGORITHM_MAX) {
    return int2((matte_channel + 1) % 3, (matte_channel + 2) % 3);
  }

  /* If the algorithm is Single, store the index of the limit channel in both channels. */
  return int2(limit_channel);
}

[[node]]
void node_composite_channel_matte(const float4 color,
                                  const float minimum,
                                  const float maximum,
                                  const int color_space,
                                  const int rgb_key_channel,
                                  const int hsv_key_channel,
                                  const int yuv_key_channel,
                                  const int ycc_key_channel,
                                  const int limit_method,
                                  const int rgb_limit_channel,
                                  const int hsv_limit_channel,
                                  const int yuv_limit_channel,
                                  const int ycc_limit_channel,
                                  float4 &output_color,
                                  float &matte)
{
  const float3 channels = compute_channels(color, color_space);
  const int matte_channel = get_channel_index(
      color_space, rgb_key_channel, hsv_key_channel, yuv_key_channel, ycc_key_channel);
  const int limit_channel = get_channel_index(
      color_space, rgb_limit_channel, hsv_limit_channel, yuv_limit_channel, ycc_limit_channel);
  const int2 limit_channels = compute_limit_channels(limit_method, matte_channel, limit_channel);

  float matte_value = channels[matte_channel];
  float limit_value = max(channels[limit_channels.x], channels[limit_channels.y]);

  float alpha = 1.0f - (matte_value - limit_value);
  if (alpha > maximum) {
    alpha = color.a;
  }
  else if (alpha < minimum) {
    alpha = 0.0f;
  }
  else {
    alpha = (alpha - minimum) / (maximum - minimum);
  }

  matte = min(alpha, color.a);
  output_color = color * matte;
}

#undef CMP_NODE_CHANNEL_MATTE_CS_RGB
#undef CMP_NODE_CHANNEL_MATTE_CS_HSV
#undef CMP_NODE_CHANNEL_MATTE_CS_YUV
#undef CMP_NODE_CHANNEL_MATTE_CS_YCC

#undef CMP_NODE_CHANNEL_MATTE_LIMIT_ALGORITHM_SINGL
#undef CMP_NODE_CHANNEL_MATTE_LIMIT_ALGORITHM_MAX
"#;

/// Look up a function signature by name.
pub fn function_named(name: &str) -> Option<&'static FunctionSig> {
    FUNCTIONS.iter().find(|f| f.name == name)
}

/// Whether the shader defines its own `main` entry point.
pub fn has_entry_point() -> bool {
    function_named("main").is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_and_inventory_agree() {
        assert!(!SHADER_SOURCE.is_empty());
        assert_eq!(FUNCTIONS.len(), 5);
        assert_eq!(INCLUDES.len(), 1);
        assert_eq!(BINDING_IDENTIFIERS.len(), 0);
        for f in FUNCTIONS {
            assert!(SHADER_SOURCE.contains(f.name), "missing {}", f.name);
        }
        for b in BINDING_IDENTIFIERS {
            assert!(SHADER_SOURCE.contains(b), "missing {b}");
        }
        assert_eq!(has_entry_point(), false);
        assert_eq!(STAGE, ShaderStage::Library);
    }
}
