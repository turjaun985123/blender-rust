//! Rust port of upstream Blender file `source/blender/compositor/shaders/compositor_symmetric_blur_variable_size.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_symmetric_blur_variable_size.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 74;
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
pub const STAGE: ShaderStage = ShaderStage::Compute;

/// Shader create-info name(s) declared in the source, if any.
pub const CREATE_INFO_NAMES: &[&str] = &["compositor_symmetric_blur_variable_size"];

/// Files included by the shader, in source order.
pub const INCLUDES: &[&str] = &["infos/compositor_symmetric_blur_variable_size_infos.hh", "gpu_shader_compositor_texture_utilities.glsl", "gpu_shader_math_vector.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh"];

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
    FunctionSig { name: "main", return_type: "void", params: "", is_node: false },
];

/// Texture (`*_tx`) and image (`*_img`) identifiers the shader
/// references; their slots/formats live in the matching create-info.
pub const BINDING_IDENTIFIERS: &[&str] = &["size_tx", "input_tx", "weights_tx", "output_img"];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &[];

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022-2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_symmetric_blur_variable_size_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_symmetric_blur_variable_size)

#include "gpu_shader_compositor_texture_utilities.glsl"
#include "gpu_shader_math_vector.bsl.hh"
#include "gpu_shader_math_vector_safe.bsl.hh"

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);

  float4 accumulated_color = float4(0.0f);
  float4 accumulated_weight = float4(0.0f);

  const float2 loaded_size = texture_load(size_tx, texel).xy;
  const float2 size = max(float2(0.0), loaded_size * pixel_size);
  int2 radius = int2(ceil(size));
  float2 coordinates_scale = float2(1.0f) / (size + float2(1));

  /* First, compute the contribution of the center pixel. */
  float4 center_color = texture_load(input_tx, texel);
  float center_weight = texture_load(weights_tx, int2(0)).x;
  accumulated_color += center_color * center_weight;
  accumulated_weight += center_weight;

  /* Then, compute the contributions of the pixels along the x axis of the filter, noting that the
   * weights texture only stores the weights for the positive half, but since the filter is
   * symmetric, the same weight is used for the negative half and we add both of their
   * contributions. */
  for (int x = 1; x <= radius.x; x++) {
    float weight_coordinates = (x + 0.5f) * coordinates_scale.x;
    float weight = texture(weights_tx, float2(weight_coordinates, 0.0f)).x;
    accumulated_color += texture_load(input_tx, texel + int2(x, 0)) * weight;
    accumulated_color += texture_load(input_tx, texel + int2(-x, 0)) * weight;
    accumulated_weight += weight * 2.0f;
  }

  /* Then, compute the contributions of the pixels along the y axis of the filter, noting that the
   * weights texture only stores the weights for the positive half, but since the filter is
   * symmetric, the same weight is used for the negative half and we add both of their
   * contributions. */
  for (int y = 1; y <= radius.y; y++) {
    float weight_coordinates = (y + 0.5f) * coordinates_scale.y;
    float weight = texture(weights_tx, float2(0.0f, weight_coordinates)).x;
    accumulated_color += texture_load(input_tx, texel + int2(0, y)) * weight;
    accumulated_color += texture_load(input_tx, texel + int2(0, -y)) * weight;
    accumulated_weight += weight * 2.0f;
  }

  /* Finally, compute the contributions of the pixels in the four quadrants of the filter, noting
   * that the weights texture only stores the weights for the upper right quadrant, but since the
   * filter is symmetric, the same weight is used for the rest of the quadrants and we add all four
   * of their contributions. */
  for (int y = 1; y <= radius.y; y++) {
    for (int x = 1; x <= radius.x; x++) {
      float2 weight_coordinates = (float2(x, y) + float2(0.5f)) * coordinates_scale;
      float weight = texture(weights_tx, weight_coordinates).x;
      accumulated_color += texture_load(input_tx, texel + int2(x, y)) * weight;
      accumulated_color += texture_load(input_tx, texel + int2(-x, y)) * weight;
      accumulated_color += texture_load(input_tx, texel + int2(x, -y)) * weight;
      accumulated_color += texture_load(input_tx, texel + int2(-x, -y)) * weight;
      accumulated_weight += weight * 4.0f;
    }
  }

  accumulated_color = safe_divide(accumulated_color, accumulated_weight);

  imageStore(output_img, texel, accumulated_color);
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
        assert_eq!(FUNCTIONS.len(), 1);
        assert_eq!(INCLUDES.len(), 4);
        assert_eq!(BINDING_IDENTIFIERS.len(), 4);
        for f in FUNCTIONS {
            assert!(SHADER_SOURCE.contains(f.name), "missing {}", f.name);
        }
        for b in BINDING_IDENTIFIERS {
            assert!(SHADER_SOURCE.contains(b), "missing {b}");
        }
        assert_eq!(has_entry_point(), true);
        assert_eq!(STAGE, ShaderStage::Compute);
    }
}
