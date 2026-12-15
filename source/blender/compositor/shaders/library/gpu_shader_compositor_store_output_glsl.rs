//! Rust port of upstream Blender file `source/blender/compositor/shaders/library/gpu_shader_compositor_store_output.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/library/gpu_shader_compositor_store_output.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 105;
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
pub const INCLUDES: &[&str] = &["gpu_shader_compositor_store.glsl"];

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
    FunctionSig { name: "node_compositor_store_output_float", return_type: "void", params: "const float id, float value, float &out_value", is_node: true },
    FunctionSig { name: "node_compositor_store_output_float2", return_type: "void", params: "const float id, float2 value, float2 &out_value", is_node: true },
    FunctionSig { name: "node_compositor_store_output_float3", return_type: "void", params: "const float id, float3 value, float3 &out_value", is_node: true },
    FunctionSig { name: "node_compositor_store_output_float4", return_type: "void", params: "const float id, float4 value, float4 &out_value", is_node: true },
    FunctionSig { name: "node_compositor_store_output_color", return_type: "void", params: "const float id, float4 value, float4 &out_value", is_node: true },
    FunctionSig { name: "node_compositor_store_output_int", return_type: "void", params: "const float id, int value, int &out_value", is_node: true },
    FunctionSig { name: "node_compositor_store_output_int2", return_type: "void", params: "const float id, int2 value, int2 &out_value", is_node: true },
    FunctionSig { name: "node_compositor_store_output_int3", return_type: "void", params: "const float id, int3 value, int3 &out_value", is_node: true },
    FunctionSig { name: "node_compositor_store_output_int4", return_type: "void", params: "const float id, int4 value, int4 &out_value", is_node: true },
    FunctionSig { name: "node_compositor_store_output_bool", return_type: "void", params: "const float id, bool value, bool &out_value", is_node: true },
    FunctionSig { name: "node_compositor_store_output_float4x4", return_type: "void", params: "const float id, float4x4 value, float4x4 &out_value", is_node: true },
    FunctionSig { name: "node_compositor_store_output_menu", return_type: "void", params: "const float id, int value, int &out_value", is_node: true },
    FunctionSig { name: "node_compositor_store_output_quaternion", return_type: "void", params: "const float id, float4 value, float4 &out_value", is_node: true },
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

/* The following functions are called to store the given value in the output identified by the
 * given ID. The ID is an unsigned integer that is encoded in a float, so floatBitsToUint is called
 * to get the actual identifier. The functions have an output value as their last argument that is
 * used to establish an output link that is then used to track the nodes that contribute to the
 * output of the compositor node tree.
 *
 * The store_[type] functions are dynamically generated in
 * ShaderOperation::generate_code_for_outputs. */

#include "gpu_shader_compositor_store.glsl"

[[node]]
void node_compositor_store_output_float(const float id, float value, float &out_value)
{
  store_float(floatBitsToUint(id), value);
  out_value = value;
}

[[node]]
void node_compositor_store_output_float2(const float id, float2 value, float2 &out_value)
{
  store_float2(floatBitsToUint(id), value);
  out_value = value;
}

[[node]]
void node_compositor_store_output_float3(const float id, float3 value, float3 &out_value)
{
  store_float3(floatBitsToUint(id), value);
  out_value = value;
}

[[node]]
void node_compositor_store_output_float4(const float id, float4 value, float4 &out_value)
{
  store_float4(floatBitsToUint(id), value);
  out_value = value;
}

[[node]]
void node_compositor_store_output_color(const float id, float4 value, float4 &out_value)
{
  store_color(floatBitsToUint(id), value);
  out_value = value;
}

[[node]]
void node_compositor_store_output_int(const float id, int value, int &out_value)
{
  store_int(floatBitsToUint(id), value);
  out_value = value;
}

[[node]]
void node_compositor_store_output_int2(const float id, int2 value, int2 &out_value)
{
  store_int2(floatBitsToUint(id), value);
  out_value = value;
}

[[node]]
void node_compositor_store_output_int3(const float id, int3 value, int3 &out_value)
{
  store_int3(floatBitsToUint(id), value);
  out_value = value;
}

[[node]]
void node_compositor_store_output_int4(const float id, int4 value, int4 &out_value)
{
  store_int4(floatBitsToUint(id), value);
  out_value = value;
}

[[node]]
void node_compositor_store_output_bool(const float id, bool value, bool &out_value)
{
  store_bool(floatBitsToUint(id), value);
  out_value = value;
}

[[node]]
void node_compositor_store_output_float4x4(const float id, float4x4 value, float4x4 &out_value)
{
  store_float4x4(floatBitsToUint(id), value);
  out_value = value;
}

[[node]]
void node_compositor_store_output_menu(const float id, int value, int &out_value)
{
  store_menu(floatBitsToUint(id), value);
  out_value = value;
}

[[node]]
void node_compositor_store_output_quaternion(const float id, float4 value, float4 &out_value)
{
  store_quaternion(floatBitsToUint(id), value);
  out_value = value;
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
        assert_eq!(FUNCTIONS.len(), 13);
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
