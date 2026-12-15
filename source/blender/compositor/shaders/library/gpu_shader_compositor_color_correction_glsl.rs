//! Rust port of upstream Blender file `source/blender/compositor/shaders/library/gpu_shader_compositor_color_correction.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/library/gpu_shader_compositor_color_correction.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 100;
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
pub const INCLUDES: &[&str] = &["gpu_shader_common_color_utils.bsl.hh", "gpu_shader_math_vector.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh"];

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
    FunctionSig { name: "node_composite_color_correction", return_type: "void", params: "float4 color, float mask, float master_saturation, float master_contrast, float master_gamma, float master_gain, float master_offset, float highlights_saturation, float highlights_contrast, float highlights_gamma, float highlights_gain, float highlights_offset, float midtones_saturation, float midtones_contrast, float midtones_gamma, float midtones_gain, float midtones_offset, float shadows_saturation, float shadows_contrast, float shadows_gamma, float shadows_gain, float shadows_offset, float start_midtones, float end_midtones, bool apply_on_red, bool apply_on_green, bool apply_on_blue, const float3 luminance_coefficients, float4 &result", is_node: true },
    FunctionSig { name: "if", return_type: "else", params: "level < (start_midtones + margin)", is_node: false },
    FunctionSig { name: "if", return_type: "else", params: "level < (end_midtones - margin)", is_node: false },
    FunctionSig { name: "if", return_type: "else", params: "level < (end_midtones + margin)", is_node: false },
];

/// Texture (`*_tx`) and image (`*_img`) identifiers the shader
/// references; their slots/formats live in the matching create-info.
pub const BINDING_IDENTIFIERS: &[&str] = &[];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &[];

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "gpu_shader_common_color_utils.bsl.hh"
#include "gpu_shader_math_vector.bsl.hh"
#include "gpu_shader_math_vector_safe.bsl.hh"

[[node]]
void node_composite_color_correction(float4 color,
                                     float mask,
                                     float master_saturation,
                                     float master_contrast,
                                     float master_gamma,
                                     float master_gain,
                                     float master_offset,
                                     float highlights_saturation,
                                     float highlights_contrast,
                                     float highlights_gamma,
                                     float highlights_gain,
                                     float highlights_offset,
                                     float midtones_saturation,
                                     float midtones_contrast,
                                     float midtones_gamma,
                                     float midtones_gain,
                                     float midtones_offset,
                                     float shadows_saturation,
                                     float shadows_contrast,
                                     float shadows_gamma,
                                     float shadows_gain,
                                     float shadows_offset,
                                     float start_midtones,
                                     float end_midtones,
                                     bool apply_on_red,
                                     bool apply_on_green,
                                     bool apply_on_blue,
                                     const float3 luminance_coefficients,
                                     float4 &result)
{
  constexpr float margin = 0.10f;
  constexpr float margin_divider = 0.5f / margin;
  float level = (color.r + color.g + color.b) / 3.0f;
  float level_shadows = 0.0f;
  float level_midtones = 0.0f;
  float level_highlights = 0.0f;
  if (level < (start_midtones - margin)) {
    level_shadows = 1.0f;
  }
  else if (level < (start_midtones + margin)) {
    level_midtones = ((level - start_midtones) * margin_divider) + 0.5f;
    level_shadows = 1.0f - level_midtones;
  }
  else if (level < (end_midtones - margin)) {
    level_midtones = 1.0f;
  }
  else if (level < (end_midtones + margin)) {
    level_highlights = ((level - end_midtones) * margin_divider) + 0.5f;
    level_midtones = 1.0f - level_highlights;
  }
  else {
    level_highlights = 1.0f;
  }

  float contrast = level_shadows * shadows_contrast;
  contrast += level_midtones * midtones_contrast;
  contrast += level_highlights * highlights_contrast;
  contrast *= master_contrast;
  float saturation = level_shadows * shadows_saturation;
  saturation += level_midtones * midtones_saturation;
  saturation += level_highlights * highlights_saturation;
  saturation *= master_saturation;
  float gamma = level_shadows * shadows_gamma;
  gamma += level_midtones * midtones_gamma;
  gamma += level_highlights * highlights_gamma;
  gamma *= master_gamma;
  float gain = level_shadows * shadows_gain;
  gain += level_midtones * midtones_gain;
  gain += level_highlights * highlights_gain;
  gain *= master_gain;
  float offset = level_shadows * shadows_offset;
  offset += level_midtones * midtones_offset;
  offset += level_highlights * highlights_offset;
  offset += master_offset;

  float inverse_gamma = 1.0f / gamma;
  float luma = get_luminance(color.rgb, luminance_coefficients);

  float3 corrected = luma + saturation * (color.rgb - luma);
  corrected = 0.5f + (corrected - 0.5f) * contrast;
  corrected = corrected * gain + offset;

  /* Don't allow colors to go negative (or more negative than before) to keep them in gamut. */
  corrected = max(min(color.xyz(), float3(0.0f)), corrected);

  corrected = fallback_pow(corrected, inverse_gamma, corrected);
  corrected = mix(color.rgb, corrected, min(mask, 1.0f));

  result.rgb = mix(color.rgb, corrected, bool3(apply_on_red, apply_on_green, apply_on_blue));
  result.a = color.a;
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
        assert_eq!(FUNCTIONS.len(), 4);
        assert_eq!(INCLUDES.len(), 3);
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
