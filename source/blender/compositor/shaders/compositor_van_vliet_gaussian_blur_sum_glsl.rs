//! Rust port of upstream Blender file `source/blender/compositor/shaders/compositor_van_vliet_gaussian_blur_sum.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_van_vliet_gaussian_blur_sum.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 25;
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
pub const CREATE_INFO_NAMES: &[&str] = &["compositor_van_vliet_gaussian_blur_sum"];

/// Files included by the shader, in source order.
pub const INCLUDES: &[&str] = &["infos/compositor_van_vliet_gaussian_blur_infos.hh", "gpu_shader_compositor_texture_utilities.glsl"];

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
pub const BINDING_IDENTIFIERS: &[&str] = &["first_causal_input_tx", "first_non_causal_input_tx", "second_causal_input_tx", "second_non_causal_input_tx", "output_img"];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &[];

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2024 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_van_vliet_gaussian_blur_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_van_vliet_gaussian_blur_sum)

#include "gpu_shader_compositor_texture_utilities.glsl"

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);

  /* The Van Vliet filter is a parallel interconnection filter, meaning its output is the sum of
   * all of its causal and non causal filters. */
  float4 filter_output = texture_load(first_causal_input_tx, texel) +
                         texture_load(first_non_causal_input_tx, texel) +
                         texture_load(second_causal_input_tx, texel) +
                         texture_load(second_non_causal_input_tx, texel);

  /* Write the color using the transposed texel. See the sum_causal_and_non_causal_results method
   * in the van_vliet_gaussian_blur.cc file for more information on the rational behind this. */
  imageStore(output_img, texel.yx, filter_output);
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
        assert_eq!(INCLUDES.len(), 2);
        assert_eq!(BINDING_IDENTIFIERS.len(), 5);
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
