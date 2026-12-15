//! Rust port of upstream Blender file `source/blender/compositor/shaders/library/gpu_shader_compositor_hue_correct.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/library/gpu_shader_compositor_hue_correct.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 51;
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
    FunctionSig { name: "compute_hue_curve_map_coordinates", return_type: "float3", params: "float3 parameters", is_node: false },
    FunctionSig { name: "node_composite_hue_correct", return_type: "void", params: "float4 color, float factor, sampler1DArray curve_map, const float layer, float3 minimums, float3 range_dividers, float4 &result", is_node: true },
];

/// Texture (`*_tx`) and image (`*_img`) identifiers the shader
/// references; their slots/formats live in the matching create-info.
pub const BINDING_IDENTIFIERS: &[&str] = &[];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &[];

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022-2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "gpu_shader_common_color_utils.bsl.hh"

/* Curve maps are stored in texture samplers, so ensure that the parameters evaluate the sampler at
 * the center of the pixels, because samplers are evaluated using linear interpolation. Given the
 * parameter in the [0, 1] range. */
float3 compute_hue_curve_map_coordinates(float3 parameters)
{
  constexpr float sampler_resolution = 257.0f;
  float sampler_offset = 0.5f / sampler_resolution;
  float sampler_scale = 1.0f - (1.0f / sampler_resolution);
  return parameters * sampler_scale + sampler_offset;
}

[[node]]
void node_composite_hue_correct(float4 color,
                                float factor,
                                sampler1DArray curve_map,
                                const float layer,
                                float3 minimums,
                                float3 range_dividers,
                                float4 &result)
{
  float4 hsv;
  rgb_to_hsv(color, hsv);

  /* First, normalize the hue value into the [0, 1] range for each of the curve maps and compute
   * the proper sampler coordinates for interpolation, then adjust each of the Hue, Saturation, and
   * Values accordingly to the following rules. A curve map value of 0.5 means no change in hue,
   * so adjust the value to get an identity at 0.5. Since the identity of addition is 0, we
   * subtract 0.5 (0.5 - 0.5 = 0). A curve map value of 0.5 means no change in saturation or
   * value, so adjust the value to get an identity at 0.5. Since the identity of multiplication is
   * 1, we multiply by 2 (0.5 * 2 = 1). */
  float3 parameters = (hsv.xxx - minimums) * range_dividers;
  float3 coordinates = compute_hue_curve_map_coordinates(parameters);
  hsv.x += texture(curve_map, float2(coordinates.x, layer)).x - 0.5f;
  hsv.y *= texture(curve_map, float2(coordinates.y, layer)).y * 2.0f;
  hsv.z *= texture(curve_map, float2(coordinates.z, layer)).z * 2.0f;

  /* Sanitize the new hue and saturation values. */
  hsv.x = fract(hsv.x);
  hsv.y = clamp(hsv.y, 0.0f, 1.0f);

  hsv_to_rgb(hsv, result);
  result.rgb = max(result.rgb, float3(0.0f));

  result = mix(color, result, factor);
}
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
        assert_eq!(FUNCTIONS.len(), 2);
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
