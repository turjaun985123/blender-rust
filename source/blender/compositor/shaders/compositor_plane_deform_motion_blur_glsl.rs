//! Rust port of upstream Blender file `source/blender/compositor/shaders/compositor_plane_deform_motion_blur.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_plane_deform_motion_blur.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 48;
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
pub const CREATE_INFO_NAMES: &[&str] = &["compositor_plane_deform_motion_blur"];

/// Files included by the shader, in source order.
pub const INCLUDES: &[&str] = &["infos/compositor_plane_deform_infos.hh", "gpu_shader_compositor_texture_utilities.glsl", "gpu_shader_math_base.bsl.hh"];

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
pub const BINDING_IDENTIFIERS: &[&str] = &["output_img", "input_tx", "mask_tx"];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &[];

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_plane_deform_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_plane_deform_motion_blur)

#include "gpu_shader_compositor_texture_utilities.glsl"
#include "gpu_shader_math_base.bsl.hh"

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);
  float2 output_size = float2(imageSize(output_img));

  float2 coordinates = (float2(texel) + float2(0.5f)) / output_size;

  float4 accumulated_color = float4(0.0f);
  for (int i = 0; i < number_of_motion_blur_samples; i++) {
    float3x3 homography_matrix = to_float3x3(homography_matrices[i]);

    float3 transformed_coordinates = homography_matrix * float3(coordinates, 1.0f);
    /* Point is at infinity and will be zero when sampled, so early exit. */
    if (transformed_coordinates.z == 0.0f) {
      continue;
    }
    float2 projected_coordinates = transformed_coordinates.xy / transformed_coordinates.z;

    /* Derivative of transformed_coordinates.xy / transformed_coordinates.z vs texel */
    float2 x_gradient = (homography_matrix[0].xy * transformed_coordinates.z -
                         transformed_coordinates.xy * homography_matrix[0].z) /
                        (square(transformed_coordinates.z) * output_size.x);
    float2 y_gradient = (homography_matrix[1].xy * transformed_coordinates.z -
                         transformed_coordinates.xy * homography_matrix[1].z) /
                        (square(transformed_coordinates.z) * output_size.y);

    float4 sampled_color = textureGrad(input_tx, projected_coordinates, x_gradient, y_gradient);
    accumulated_color += sampled_color;
  }

  accumulated_color /= number_of_motion_blur_samples;

  /* Premultiply the mask value as an alpha. */
  float4 plane_color = accumulated_color * texture_load(mask_tx, texel).x;

  imageStore(output_img, texel, plane_color);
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
        assert_eq!(INCLUDES.len(), 3);
        assert_eq!(BINDING_IDENTIFIERS.len(), 3);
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
