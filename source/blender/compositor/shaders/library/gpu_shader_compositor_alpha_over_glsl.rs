//! Rust port of upstream Blender file `source/blender/compositor/shaders/library/gpu_shader_compositor_alpha_over.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.
//! `CMP_NODE_*` values were checked against DNA_node_types.h.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/library/gpu_shader_compositor_alpha_over.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 103;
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
pub const INCLUDES: &[&str] = &["gpu_shader_math_base.bsl.hh", "gpu_shader_math_vector.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh"];

/// Preprocessor defines as `(name, value)`; the value is empty for
/// flag-style defines and function-like names keep their parameter list.
pub const DEFINES: &[(&str, &str)] = &[
    ("CMP_NODE_ALPHA_OVER_OPERATION_TYPE_OVER", "0"),
    ("CMP_NODE_ALPHA_OVER_OPERATION_TYPE_DISJOINT_OVER", "1"),
    ("CMP_NODE_ALPHA_OVER_OPERATION_TYPE_CONJOINT_OVER", "2"),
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
    FunctionSig { name: "preprocess_foreground", return_type: "float4", params: "float4 foreground, bool straight_alpha", is_node: false },
    FunctionSig { name: "alpha_over", return_type: "float4", params: "float4 background, float4 foreground, float factor, bool straight_alpha", is_node: false },
    FunctionSig { name: "alpha_over_disjoint", return_type: "float4", params: "float4 background, float4 foreground, float factor, bool straight_alpha", is_node: false },
    FunctionSig { name: "alpha_over_conjoint", return_type: "float4", params: "float4 background, float4 foreground, float factor, bool straight_alpha", is_node: false },
    FunctionSig { name: "node_composite_alpha_over", return_type: "void", params: "float4 background, float4 foreground, float factor, int type, bool straight_alpha, float4 &result", is_node: true },
];

/// Texture (`*_tx`) and image (`*_img`) identifiers the shader
/// references; their slots/formats live in the matching create-info.
pub const BINDING_IDENTIFIERS: &[&str] = &[];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &[];

/// Numeric constants mirrored for host-side use.
pub const CMP_NODE_ALPHA_OVER_OPERATION_TYPE_OVER: i64 = 0;
pub const CMP_NODE_ALPHA_OVER_OPERATION_TYPE_DISJOINT_OVER: i64 = 1;
pub const CMP_NODE_ALPHA_OVER_OPERATION_TYPE_CONJOINT_OVER: i64 = 2;

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "gpu_shader_math_base.bsl.hh"
#include "gpu_shader_math_vector.bsl.hh"
#include "gpu_shader_math_vector_safe.bsl.hh"

#define CMP_NODE_ALPHA_OVER_OPERATION_TYPE_OVER 0
#define CMP_NODE_ALPHA_OVER_OPERATION_TYPE_DISJOINT_OVER 1
#define CMP_NODE_ALPHA_OVER_OPERATION_TYPE_CONJOINT_OVER 2

/* If straight_alpha is true, then the foreground is in straight alpha form and would need to be
 * premultiplied. */
float4 preprocess_foreground(float4 foreground, bool straight_alpha)
{
  const float alpha = clamp(foreground.w, 0.0f, 1.0f);
  const float4 premultiplied_foreground = float4(foreground.xyz * alpha, alpha);
  return straight_alpha ? premultiplied_foreground : foreground;
}

/* Computes the Porter and Duff Over compositing operation. */
float4 alpha_over(float4 background, float4 foreground, float factor, bool straight_alpha)
{
  const float4 foreground_color = preprocess_foreground(foreground, straight_alpha);

  const float foreground_alpha = clamp(foreground.w, 0.0f, 1.0f);
  const float4 mix_result = foreground_color + background * (1.0f - foreground_alpha);

  return mix(background, mix_result, factor);
}

/* Computes the Porter and Duff Over compositing operation while assuming the background is being
 * held out by the foreground. See for reference:
 *
 *   https://benmcewan.com/blog/disjoint-over-and-conjoint-over-explained */
float4 alpha_over_disjoint(float4 background, float4 foreground, float factor, bool straight_alpha)
{
  const float4 foreground_color = preprocess_foreground(foreground, straight_alpha);

  const float foreground_alpha = clamp(foreground.w, 0.0f, 1.0f);
  const float background_alpha = clamp(background.w, 0.0f, 1.0f);

  if (foreground_alpha + background_alpha < 1.0f) {
    const float4 mix_result = foreground_color + background;
    return mix(background, mix_result, factor);
  }

  const float4 straight_background = safe_divide(background, background_alpha);
  const float4 mix_result = foreground_color + straight_background * (1.0f - foreground_alpha);

  return mix(background, mix_result, factor);
}

/* Computes the Porter and Duff Over compositing operation but the foreground completely covers the
 * background if it is more opaque but not necessary completely opaque. See for reference:
 *
 *   https://benmcewan.com/blog/disjoint-over-and-conjoint-over-explained
 *
 * However, the equation is wrong and should actually be A+B(1-a/b), A if a>b. */
float4 alpha_over_conjoint(float4 background, float4 foreground, float factor, bool straight_alpha)
{
  const float4 foreground_color = preprocess_foreground(foreground, straight_alpha);

  const float foreground_alpha = clamp(foreground.w, 0.0f, 1.0f);
  const float background_alpha = clamp(background.w, 0.0f, 1.0f);

  if (foreground_alpha > background_alpha) {
    const float4 mix_result = foreground_color;
    return mix(background, mix_result, factor);
  }

  const float alpha_ratio = safe_divide(foreground_alpha, background_alpha);
  const float4 mix_result = foreground_color + background * (1.0f - alpha_ratio);

  return mix(background, mix_result, factor);
}

[[node]]
void node_composite_alpha_over(float4 background,
                               float4 foreground,
                               float factor,
                               int type,
                               bool straight_alpha,
                               float4 &result)
{
  result = background;
  switch (type) {
    case CMP_NODE_ALPHA_OVER_OPERATION_TYPE_OVER:
      result = alpha_over(background, foreground, factor, straight_alpha);
      break;
    case CMP_NODE_ALPHA_OVER_OPERATION_TYPE_DISJOINT_OVER:
      result = alpha_over_disjoint(background, foreground, factor, straight_alpha);
      break;
    case CMP_NODE_ALPHA_OVER_OPERATION_TYPE_CONJOINT_OVER:
      result = alpha_over_conjoint(background, foreground, factor, straight_alpha);
      break;
  }
}

#undef CMP_NODE_ALPHA_OVER_OPERATION_TYPE_OVER
#undef CMP_NODE_ALPHA_OVER_OPERATION_TYPE_DISJOINT_OVER
#undef CMP_NODE_ALPHA_OVER_OPERATION_TYPE_CONJOINT_OVER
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
        assert_eq!(FUNCTIONS.len(), 5);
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
