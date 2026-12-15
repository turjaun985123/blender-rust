//! Rust port of upstream Blender file `source/blender/compositor/shaders/compositor_map_uv_anisotropic.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_map_uv_anisotropic.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 66;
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
pub const CREATE_INFO_NAMES: &[&str] = &["compositor_map_uv_anisotropic"];

/// Files included by the shader, in source order.
pub const INCLUDES: &[&str] = &["infos/compositor_map_uv_infos.hh", "gpu_shader_compositor_texture_utilities.glsl"];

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
pub const BINDING_IDENTIFIERS: &[&str] = &["uv_tx", "input_tx", "output_img"];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &["float2 uv_coordinates_table[gl_WorkGroupSize.x][gl_WorkGroupSize.y]"];

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_map_uv_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_map_uv_anisotropic)

#include "gpu_shader_compositor_texture_utilities.glsl"

/* A shared table that stores the UV coordinates of all pixels in the work group. This is necessary
 * to avoid recomputing UV coordinates when computing the gradients necessary for anisotropic
 * filtering, see the implementation for more information. */
shared float2 uv_coordinates_table[gl_WorkGroupSize.x][gl_WorkGroupSize.y];

void main()
{
  int2 texel = int2(gl_GlobalInvocationID.xy);

  float2 uv_coordinates = texture_load(uv_tx, texel).xy;
  float2 uv_size = float2(texture_size(uv_tx));

  /* Store the UV coordinates into the shared table and issue a barrier to later compute the
   * gradients from the table. */
  int2 table_index = int2(gl_LocalInvocationID.xy);
  uv_coordinates_table[table_index.x][table_index.y] = uv_coordinates;
  barrier();

  /* Compute the partial derivative of the UV coordinates along the x direction using a finite
   * difference approximation. Odd invocations use a forward finite difference equation while even
   * invocations use a backward finite difference equation. This is done such that invocations at
   * the edges of the work group wouldn't need access to pixels that are outside of the work group.
   *
   * The x_step value is 1 for even invocations and when added to the x table index and multiplied
   * by the result yields a standard forward finite difference equation. The x_step value is -1 for
   * odd invocations and when added to the x table index and multiplied by the result yields a
   * standard backward finite difference equation, because multiplication by -1 flips the order of
   * subtraction.
   *
   * Divide by the input size since textureGrad assumes derivatives with respect to texel
   * coordinates. */
  int x_step = (table_index.x % 2) * -2 + 1;
  float2 x_neighbor = uv_coordinates_table[table_index.x + x_step][table_index.y];
  float2 x_gradient = (x_neighbor - uv_coordinates) * x_step / uv_size.x;

  /* Compute the partial derivative of the UV coordinates along the y direction using a
   * finite difference approximation. See the previous code section for more information. */
  int y_step = (table_index.y % 2) * -2 + 1;
  float2 y_neighbor = uv_coordinates_table[table_index.x][table_index.y + y_step];
  float2 y_gradient = (y_neighbor - uv_coordinates) * y_step / uv_size.y;

  /* Sample the input using the UV coordinates passing in the computed gradients in order to
   * utilize the anisotropic filtering capabilities of the sampler. */
  float4 sampled_color = textureGrad(input_tx, uv_coordinates, x_gradient, y_gradient);

  /* The UV texture is assumed to contain an alpha channel as its third channel, since the UV
   * coordinates might be defined in only a subset area of the UV texture as mentioned. In that
   * case, the alpha is typically opaque at the subset area and transparent everywhere else, and
   * alpha pre-multiplication is then performed. This format of having an alpha channel in the UV
   * coordinates is the format used by UV passes in render engines, hence the mentioned logic. */
  float alpha = texture_load(uv_tx, texel).z;

  float4 result = sampled_color * alpha;

  imageStore(output_img, texel, result);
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
