//! Rust port of upstream Blender file `source/blender/compositor/shaders/compositor_summed_area_table_compute_complete_blocks.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_summed_area_table_compute_complete_blocks.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 44;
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
pub const CREATE_INFO_NAMES: &[&str] = &["compositor_summed_area_table_compute_complete_blocks_identity"];

/// Files included by the shader, in source order.
pub const INCLUDES: &[&str] = &["infos/compositor_summed_area_table_infos.hh", "gpu_shader_compositor_texture_utilities.glsl"];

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
pub const BINDING_IDENTIFIERS: &[&str] = &["complete_x_prologues_tx", "input_tx", "complete_y_prologues_tx", "output_img"];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &["float4 block[gl_WorkGroupSize.x][gl_WorkGroupSize.y]"];

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_summed_area_table_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_summed_area_table_compute_complete_blocks_identity)

#include "gpu_shader_compositor_texture_utilities.glsl"

/* An intermediate shared memory where the result of X accumulation will be stored. */
shared float4 block[gl_WorkGroupSize.x][gl_WorkGroupSize.y];

void main()
{
  /* Accumulate the block along the horizontal direction starting from the X prologue value,
   * writing each accumulation step to the intermediate shared memory. */
  if (gl_LocalInvocationID.x == 0) {
    int2 x_prologue_texel = int2(gl_GlobalInvocationID.y, gl_WorkGroupID.x);
    float4 x_accumulated_color = texture_load(
        complete_x_prologues_tx, x_prologue_texel, float4(0.0f));
    for (uint i = 0; i < gl_WorkGroupSize.x; i++) {
      int2 texel = int2(gl_WorkGroupID.x * gl_WorkGroupSize.x + i, gl_GlobalInvocationID.y);
      x_accumulated_color += OPERATION(texture_load(input_tx, texel, float4(0.0f)));
      block[i][gl_LocalInvocationID.y] = x_accumulated_color;
    }
  }

  /* Make sure the result of X accumulation is completely done. */
  barrier();

  /* Accumulate the block along the vertical direction starting from the Y prologue value,
   * writing each accumulation step to the output image. */
  if (gl_LocalInvocationID.y == 0) {
    int2 y_prologue_texel = int2(gl_GlobalInvocationID.x, gl_WorkGroupID.y);
    float4 y_accumulated_color = texture_load(
        complete_y_prologues_tx, y_prologue_texel, float4(0.0f));
    for (uint i = 0; i < gl_WorkGroupSize.y; i++) {
      y_accumulated_color += block[gl_LocalInvocationID.x][i];
      int2 texel = int2(gl_GlobalInvocationID.x, gl_WorkGroupID.y * gl_WorkGroupSize.y + i);
      imageStore(output_img, texel, y_accumulated_color);
    }
  }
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
