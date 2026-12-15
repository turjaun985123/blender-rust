//! Rust port of upstream Blender file `source/blender/compositor/shaders/library/gpu_shader_compositor_texture_utilities.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/library/gpu_shader_compositor_texture_utilities.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 89;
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
pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh"];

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
    FunctionSig { name: "texture_size", return_type: "int", params: "sampler1D sampler_1d", is_node: false },
    FunctionSig { name: "texture_load", return_type: "float4", params: "sampler1D sampler_1d, int x", is_node: false },
    FunctionSig { name: "texture_size", return_type: "int2", params: "sampler2D sampler_2d", is_node: false },
    FunctionSig { name: "texture_size", return_type: "int2", params: "sampler2DArray sampler_2d_array", is_node: false },
    FunctionSig { name: "texture_load", return_type: "float4", params: "sampler2D sampler_2d, int2 texel", is_node: false },
    FunctionSig { name: "texture_load_float4x4", return_type: "float4x4", params: "sampler2DArray sampler_2d_array, int2 texel", is_node: false },
    FunctionSig { name: "texture_load_unbound", return_type: "float4", params: "sampler2D sampler_2d, int2 texel", is_node: false },
    FunctionSig { name: "texture_load", return_type: "float4", params: "sampler2D sampler_2d, int2 texel, float4 fallback", is_node: false },
    FunctionSig { name: "texture_size", return_type: "int2", params: "isampler2D sampler_2d", is_node: false },
    FunctionSig { name: "texture_load", return_type: "int4", params: "isampler2D sampler_2d, int2 texel", is_node: false },
    FunctionSig { name: "texture_load", return_type: "int4", params: "isampler2D sampler_2d, int2 texel, int4 fallback", is_node: false },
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

#pragma once
#include "gpu_shader_compat.hh"

/* A shorthand for 1D textureSize with a zero LOD. */
int texture_size(sampler1D sampler_1d)
{
  return textureSize(sampler_1d, 0);
}

/* A shorthand for 1D texelFetch with zero LOD and bounded access clamped to border. */
float4 texture_load(sampler1D sampler_1d, int x)
{
  const int texture_bound = texture_size(sampler_1d) - 1;
  return texelFetch(sampler_1d, clamp(x, 0, texture_bound), 0);
}

/* A shorthand for 2D textureSize with a zero LOD. */
int2 texture_size(sampler2D sampler_2d)
{
  return textureSize(sampler_2d, 0);
}

/* A shorthand for 2D Array textureSize with a zero LOD. */
int2 texture_size(sampler2DArray sampler_2d_array)
{
  return textureSize(sampler_2d_array, 0).xy;
}

/* A shorthand for 2D texelFetch with zero LOD and bounded access clamped to border. */
float4 texture_load(sampler2D sampler_2d, int2 texel)
{
  const int2 texture_bounds = texture_size(sampler_2d) - int2(1);
  return texelFetch(sampler_2d, clamp(texel, int2(0), texture_bounds), 0);
}

/* Loads a float4x4 from a 2D array texture of 4 layers, each layer stores a column of the matrix.
 * The pixel is loaded with bounded access clamped to border. */
float4x4 texture_load_float4x4(sampler2DArray sampler_2d_array, int2 texel)
{
  const int2 texture_bounds = texture_size(sampler_2d_array) - int2(1);
  const int2 clamped_texel = clamp(texel, int2(0), texture_bounds);
  return float4x4(texelFetch(sampler_2d_array, int3(clamped_texel, 0), 0),
                  texelFetch(sampler_2d_array, int3(clamped_texel, 1), 0),
                  texelFetch(sampler_2d_array, int3(clamped_texel, 2), 0),
                  texelFetch(sampler_2d_array, int3(clamped_texel, 3), 0));
}

/* A shorthand for 2D texelFetch with zero LOD. */
float4 texture_load_unbound(sampler2D sampler_2d, int2 texel)
{
  return texelFetch(sampler_2d, texel, 0);
}

/* A shorthand for 2D texelFetch with zero LOD and a fallback value for out-of-bound access. */
float4 texture_load(sampler2D sampler_2d, int2 texel, float4 fallback)
{
  const int2 texture_bounds = texture_size(sampler_2d) - int2(1);
  if (any(lessThan(texel, int2(0))) || any(greaterThan(texel, texture_bounds))) {
    return fallback;
  }
  return texelFetch(sampler_2d, texel, 0);
}

/* A shorthand for 2D textureSize with a zero LOD. */
int2 texture_size(isampler2D sampler_2d)
{
  return textureSize(sampler_2d, 0);
}

/* A shorthand for 2D texelFetch with zero LOD and bounded access clamped to border. */
int4 texture_load(isampler2D sampler_2d, int2 texel)
{
  const int2 texture_bounds = texture_size(sampler_2d) - int2(1);
  return texelFetch(sampler_2d, clamp(texel, int2(0), texture_bounds), 0);
}

/* A shorthand for 2D texelFetch with zero LOD and a fallback value for out-of-bound access. */
int4 texture_load(isampler2D sampler_2d, int2 texel, int4 fallback)
{
  const int2 texture_bounds = texture_size(sampler_2d) - int2(1);
  if (any(lessThan(texel, int2(0))) || any(greaterThan(texel, texture_bounds))) {
    return fallback;
  }
  return texelFetch(sampler_2d, texel, 0);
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
        assert_eq!(FUNCTIONS.len(), 11);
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
