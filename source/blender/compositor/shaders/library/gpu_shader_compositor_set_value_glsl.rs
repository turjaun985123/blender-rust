//! Rust port of upstream Blender file `source/blender/compositor/shaders/library/gpu_shader_compositor_set_value.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/library/gpu_shader_compositor_set_value.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 71;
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
pub const INCLUDES: &[&str] = &["gpu_shader_math_matrix_construct.bsl.hh"];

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
    FunctionSig { name: "set_float", return_type: "void", params: "float input_value, float &output_value", is_node: true },
    FunctionSig { name: "set_float2", return_type: "void", params: "float2 input_value, float2 &output_value", is_node: true },
    FunctionSig { name: "set_float3", return_type: "void", params: "float3 input_value, float3 &output_value", is_node: true },
    FunctionSig { name: "set_float4", return_type: "void", params: "float4 input_value, float4 &output_value", is_node: true },
    FunctionSig { name: "set_int2", return_type: "void", params: "int2 input_value, int2 &output_value", is_node: true },
    FunctionSig { name: "set_int3", return_type: "void", params: "int3 input_value, int3 &output_value", is_node: true },
    FunctionSig { name: "set_int4", return_type: "void", params: "int4 input_value, int4 &output_value", is_node: true },
    FunctionSig { name: "set_quaternion", return_type: "void", params: "float4 input_value, float4 &output_value", is_node: true },
    FunctionSig { name: "set_color", return_type: "void", params: "float4 input_value, float4 &output_value", is_node: true },
    FunctionSig { name: "set_float4x4", return_type: "void", params: "float4x4 input_value, float4x4 &output_value", is_node: true },
    FunctionSig { name: "set_float4x4_default", return_type: "void", params: "float4x4 &output_value", is_node: true },
];

/// Texture (`*_tx`) and image (`*_img`) identifiers the shader
/// references; their slots/formats live in the matching create-info.
pub const BINDING_IDENTIFIERS: &[&str] = &[];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &[];

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2025 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "gpu_shader_math_matrix_construct.bsl.hh"

[[node]]
void set_float(float input_value, float &output_value)
{
  output_value = input_value;
}

[[node]]
void set_float2(float2 input_value, float2 &output_value)
{
  output_value = input_value;
}

[[node]]
void set_float3(float3 input_value, float3 &output_value)
{
  output_value = input_value;
}

[[node]]
void set_float4(float4 input_value, float4 &output_value)
{
  output_value = input_value;
}

[[node]]
void set_int2(int2 input_value, int2 &output_value)
{
  output_value = input_value;
}

[[node]]
void set_int3(int3 input_value, int3 &output_value)
{
  output_value = input_value;
}

[[node]]
void set_int4(int4 input_value, int4 &output_value)
{
  output_value = input_value;
}

[[node]]
void set_quaternion(float4 input_value, float4 &output_value)
{
  output_value = input_value;
}

[[node]]
void set_color(float4 input_value, float4 &output_value)
{
  output_value = input_value;
}

[[node]]
void set_float4x4(float4x4 input_value, float4x4 &output_value)
{
  output_value = input_value;
}

[[node]]
void set_float4x4_default(float4x4 &output_value)
{
  output_value = mat4x4_identity();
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
