//! Rust port of upstream Blender file `source/blender/compositor/shaders/library/gpu_shader_compositor_convert_alpha.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.
//! `CMP_NODE_*` values were checked against DNA_node_types.h.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/library/gpu_shader_compositor_convert_alpha.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 23;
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
pub const INCLUDES: &[&str] = &[];

/// Preprocessor defines as `(name, value)`; the value is empty for
/// flag-style defines and function-like names keep their parameter list.
pub const DEFINES: &[(&str, &str)] = &[
    ("CMP_NODE_ALPHA_CONVERT_PREMULTIPLY", "0"),
    ("CMP_NODE_ALPHA_CONVERT_UNPREMULTIPLY", "1"),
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
    FunctionSig { name: "node_composite_convert_alpha", return_type: "void", params: "const float4 color, const int type, float4 &result", is_node: true },
];

/// Texture (`*_tx`) and image (`*_img`) identifiers the shader
/// references; their slots/formats live in the matching create-info.
pub const BINDING_IDENTIFIERS: &[&str] = &[];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &[];

/// Numeric constants mirrored for host-side use.
pub const CMP_NODE_ALPHA_CONVERT_PREMULTIPLY: i64 = 0;
pub const CMP_NODE_ALPHA_CONVERT_UNPREMULTIPLY: i64 = 1;

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2025 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#define CMP_NODE_ALPHA_CONVERT_PREMULTIPLY 0
#define CMP_NODE_ALPHA_CONVERT_UNPREMULTIPLY 1

[[node]]
void node_composite_convert_alpha(const float4 color, const int type, float4 &result)
{
  result = color;
  switch (type) {
    case CMP_NODE_ALPHA_CONVERT_PREMULTIPLY:
      result = float4(color.xyz() * color.w, color.w);
      break;
    case CMP_NODE_ALPHA_CONVERT_UNPREMULTIPLY:
      result = color.w == 0.0f ? color : float4(color.xyz() / color.w, color.w);
      break;
  }
}

#undef CMP_NODE_ALPHA_CONVERT_PREMULTIPLY
#undef CMP_NODE_ALPHA_CONVERT_UNPREMULTIPLY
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
        assert_eq!(INCLUDES.len(), 0);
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
