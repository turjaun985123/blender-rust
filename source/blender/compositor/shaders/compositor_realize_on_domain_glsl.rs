//! Rust port of upstream Blender file `source/blender/compositor/shaders/compositor_realize_on_domain.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/compositor_realize_on_domain.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;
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
pub const CREATE_INFO_NAMES: &[&str] = &["compositor_realize_on_domain_bicubic_float"];

/// Files included by the shader, in source order.
pub const INCLUDES: &[&str] = &["infos/compositor_realize_on_domain_infos.hh", "gpu_shader_bicubic_sampler.bsl.hh", "gpu_shader_compositor_texture_utilities.glsl", "gpu_shader_math_matrix_transform.bsl.hh"];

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
    FunctionSig { name: "realize_on_domain", return_type: "void", params: "", is_node: false },
    FunctionSig { name: "realize_on_domain_float4x4", return_type: "void", params: "", is_node: false },
    FunctionSig { name: "realize_on_domain_bicubic", return_type: "void", params: "", is_node: false },
    FunctionSig { name: "realize_on_domain_anisotropic", return_type: "void", params: "", is_node: false },
];

/// Texture (`*_tx`) and image (`*_img`) identifiers the shader
/// references; their slots/formats live in the matching create-info.
pub const BINDING_IDENTIFIERS: &[&str] = &["domain_img", "input_tx"];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &[];

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022-2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "infos/compositor_realize_on_domain_infos.hh"

COMPUTE_SHADER_CREATE_INFO(compositor_realize_on_domain_bicubic_float)

#include "gpu_shader_bicubic_sampler.bsl.hh"
#include "gpu_shader_compositor_texture_utilities.glsl"
#include "gpu_shader_math_matrix_transform.bsl.hh"

#if defined(ENTRY_POINT_realize_on_domain) || defined(GLSL_CPP_STUBS)
void realize_on_domain()
{
  const int2 texel = int2(gl_GlobalInvocationID.xy);
  const float2 coordinates = transform_point(to_float3x3(transformation), float2(texel));
  imageStore(domain_img, texel, texture(input_tx, coordinates));
}
#endif

#if defined(ENTRY_POINT_realize_on_domain_float4x4) || defined(GLSL_CPP_STUBS)
void realize_on_domain_float4x4()
{
  const int2 texel = int2(gl_GlobalInvocationID.xy);
  const float2 coordinates = transform_point(to_float3x3(transformation), float2(texel));
  /* Each column of the matrix is stored in one layer of the texture. */
  for (int i = 0; i < 4; i++) {
    imageStore(domain_img, int3(texel, i), texture(input_tx, float3(coordinates, float(i))));
  }
}
#endif

#if defined(ENTRY_POINT_realize_on_domain_bicubic) || defined(GLSL_CPP_STUBS)
void realize_on_domain_bicubic()
{
  const int2 texel = int2(gl_GlobalInvocationID.xy);
  const float2 coordinates = transform_point(to_float3x3(transformation), float2(texel));
  imageStore(domain_img, texel, texture_bicubic(input_tx, coordinates));
}
#endif

#if defined(ENTRY_POINT_realize_on_domain_anisotropic) || defined(GLSL_CPP_STUBS)
void realize_on_domain_anisotropic()
{
  const int2 texel = int2(gl_GlobalInvocationID.xy);
  const float2 coordinates = transform_point(to_float3x3(transformation), float2(texel));
  imageStore(domain_img,
             texel,
             textureGrad(input_tx, coordinates, transformation[0].xy, transformation[1].xy));
}
#endif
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
        assert_eq!(INCLUDES.len(), 4);
        assert_eq!(BINDING_IDENTIFIERS.len(), 2);
        for f in FUNCTIONS {
            assert!(SHADER_SOURCE.contains(f.name), "missing {}", f.name);
        }
        for b in BINDING_IDENTIFIERS {
            assert!(SHADER_SOURCE.contains(b), "missing {b}");
        }
        assert_eq!(has_entry_point(), false);
        assert_eq!(STAGE, ShaderStage::Compute);
    }
}
