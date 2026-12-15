//! Rust port of upstream Blender file `source/blender/compositor/shaders/compositor_mask_to_sdf_compute_boundary.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_mask_to_sdf_compute_boundary.glsl";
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
pub const STAGE: ShaderStage = ShaderStage::Compute;

/// Shader create-info name(s) declared in the source, if any.
pub const CREATE_INFO_NAMES: &[&str] = &["compositor_mask_to_sdf_compute_boundary"];

/// Files included by the shader, in source order.
pub const INCLUDES: &[&str] = &["infos/compositor_mask_to_sdf_infos.hh", "gpu_shader_compositor_jump_flooding_lib.glsl", "gpu_shader_compositor_texture_utilities.glsl"];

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
pub const BINDING_IDENTIFIERS: &[&str] = &["mask_tx", "boundary_img"];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &[];

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2025 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

/* The mask to SDF operation uses a jump flood algorithm to flood the region to be distance
 * transformed with the pixels at its boundary. The algorithms expects an input image whose values
 * are those returned by the initialize_jump_flooding_value function, given the texel location and
 * a boolean specifying if the pixel is a boundary one.
 *
 * Technically, we needn't restrict the output to just the boundary pixels, since the algorithm can
 * still operate if the interior of the region was also included. However, the algorithm operates
 * more accurately when the number of pixels to be flooded is minimum. */

#include "infos/compositor_mask_to_sdf_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_mask_to_sdf_compute_boundary)

#include "gpu_shader_compositor_jump_flooding_lib.glsl"
#include "gpu_shader_compositor_texture_utilities.glsl"

void main()
{
  const int2 texel = int2(gl_GlobalInvocationID.xy);

  /* Identify if any of the 8 neighbors around the center pixel are unmasked. */
  bool has_unmasked_neighbors = false;
  for (int j = -1; j <= 1; j++) {
    for (int i = -1; i <= 1; i++) {
      const int2 offset = int2(i, j);

      /* Exempt the center pixel. */
      if (all(equal(offset, int2(0)))) {
        continue;
      }

      if (!bool(texture_load(mask_tx, texel + offset).x)) {
        has_unmasked_neighbors = true;
        break;
      }
    }
  }

  /* The pixels at the boundary are those that are masked and have unmasked neighbors. */
  const bool is_masked = bool(texture_load(mask_tx, texel).x);
  const bool is_boundary_pixel = is_masked && has_unmasked_neighbors;

  /* Encode the boundary information in the format expected by the jump flooding algorithm. */
  const int2 jump_flooding_value = initialize_jump_flooding_value(texel, is_boundary_pixel);

  imageStore(boundary_img, texel, int4(jump_flooding_value, int2(0)));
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
        assert_eq!(BINDING_IDENTIFIERS.len(), 2);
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
