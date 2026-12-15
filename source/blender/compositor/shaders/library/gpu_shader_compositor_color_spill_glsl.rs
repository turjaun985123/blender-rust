//! Rust port of upstream Blender file `source/blender/compositor/shaders/library/gpu_shader_compositor_color_spill.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.
//! `CMP_NODE_*` values were checked against DNA_node_types.h.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/library/gpu_shader_compositor_color_spill.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 61;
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
pub const INCLUDES: &[&str] = &[];

/// Preprocessor defines as `(name, value)`; the value is empty for
/// flag-style defines and function-like names keep their parameter list.
pub const DEFINES: &[(&str, &str)] = &[
    ("CMP_NODE_COLOR_SPILL_LIMIT_ALGORITHM_SINGLE", "0"),
    ("CMP_NODE_COLOR_SPILL_LIMIT_ALGORITHM_AVERAGE", "1"),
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
    FunctionSig { name: "compute_spill_limit_channels", return_type: "int2", params: "const int limit_method, const int spill_channel, const int limit_channel", is_node: false },
    FunctionSig { name: "compute_spill_scale", return_type: "float3", params: "const bool use_spill_strength, const float4 spill_strength, const int spill_channel", is_node: false },
    FunctionSig { name: "node_composite_color_spill", return_type: "void", params: "float4 color, float factor, int spill_channel, int limit_method, int limit_channel, float limit_strength, bool use_spill_strength, float4 spill_strength, float4 &result", is_node: true },
];

/// Texture (`*_tx`) and image (`*_img`) identifiers the shader
/// references; their slots/formats live in the matching create-info.
pub const BINDING_IDENTIFIERS: &[&str] = &[];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &[];

/// Numeric constants mirrored for host-side use.
pub const CMP_NODE_COLOR_SPILL_LIMIT_ALGORITHM_SINGLE: i64 = 0;
pub const CMP_NODE_COLOR_SPILL_LIMIT_ALGORITHM_AVERAGE: i64 = 1;

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#define CMP_NODE_COLOR_SPILL_LIMIT_ALGORITHM_SINGLE 0
#define CMP_NODE_COLOR_SPILL_LIMIT_ALGORITHM_AVERAGE 1

/* Compute the indices of the channels used to compute the limit value. We always assume the limit
 * algorithm is Average, if it is a single limit channel, store it in both limit channels, because
 * the average of two identical values is the same value. */
int2 compute_spill_limit_channels(const int limit_method,
                                  const int spill_channel,
                                  const int limit_channel)
{
  /* If the algorithm is Average, store the indices of the other two channels other than the spill
   * channel. */
  if (limit_method == CMP_NODE_COLOR_SPILL_LIMIT_ALGORITHM_AVERAGE) {
    return int2((spill_channel + 1) % 3, (spill_channel + 2) % 3);
  }

  /* If the algorithm is Single, store the index of the limit channel in both channels. */
  return int2(limit_channel);
}

float3 compute_spill_scale(const bool use_spill_strength,
                           const float4 spill_strength,
                           const int spill_channel)
{
  if (use_spill_strength) {
    float3 scale = spill_strength.xyz();
    scale[spill_channel] *= -1.0f;
    return scale;
  }

  float3 scale = float3(0.0f);
  scale[spill_channel] = -1.0f;
  return scale;
}

[[node]]
void node_composite_color_spill(float4 color,
                                float factor,
                                int spill_channel,
                                int limit_method,
                                int limit_channel,
                                float limit_strength,
                                bool use_spill_strength,
                                float4 spill_strength,
                                float4 &result)
{
  const int2 limit_channels = compute_spill_limit_channels(
      limit_method, spill_channel, limit_channel);
  const float average_limit = (color[limit_channels.x] + color[limit_channels.y]) / 2.0f;
  const float map = factor * color[spill_channel] - limit_strength * average_limit;
  const float3 spill_scale = compute_spill_scale(
      use_spill_strength, spill_strength, spill_channel);
  result = float4(map > 0.0f ? color.rgb + spill_scale * map : color.rgb, color.a);
}

#undef CMP_NODE_COLOR_SPILL_LIMIT_ALGORITHM_SINGLE
#undef CMP_NODE_COLOR_SPILL_LIMIT_ALGORITHM_AVERAGE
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
        assert_eq!(FUNCTIONS.len(), 3);
        assert_eq!(INCLUDES.len(), 0);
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
