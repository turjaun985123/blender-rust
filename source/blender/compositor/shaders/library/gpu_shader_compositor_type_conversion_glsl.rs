//! Rust port of upstream Blender file `source/blender/compositor/shaders/library/gpu_shader_compositor_type_conversion.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/library/gpu_shader_compositor_type_conversion.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 464;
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
pub const INCLUDES: &[&str] = &["gpu_shader_math_matrix_construct.bsl.hh", "gpu_shader_math_rotation_conversion.bsl.hh"];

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
    FunctionSig { name: "float_to_int", return_type: "int", params: "float value", is_node: false },
    FunctionSig { name: "float_to_int2", return_type: "int2", params: "float value", is_node: false },
    FunctionSig { name: "float_to_int3", return_type: "int3", params: "float value", is_node: false },
    FunctionSig { name: "float_to_float2", return_type: "float2", params: "float value", is_node: false },
    FunctionSig { name: "float_to_float3", return_type: "float3", params: "float value", is_node: false },
    FunctionSig { name: "float_to_color", return_type: "float4", params: "float value", is_node: false },
    FunctionSig { name: "float_to_float4", return_type: "float4", params: "float value", is_node: false },
    FunctionSig { name: "float_to_bool", return_type: "bool", params: "float value", is_node: false },
    FunctionSig { name: "float_to_quaternion", return_type: "float4", params: "float value", is_node: false },
    FunctionSig { name: "int_to_float", return_type: "float", params: "int value", is_node: false },
    FunctionSig { name: "int_to_int2", return_type: "int2", params: "int value", is_node: false },
    FunctionSig { name: "int_to_int3", return_type: "int3", params: "int value", is_node: false },
    FunctionSig { name: "int_to_float2", return_type: "float2", params: "int value", is_node: false },
    FunctionSig { name: "int_to_float3", return_type: "float3", params: "int value", is_node: false },
    FunctionSig { name: "int_to_color", return_type: "float4", params: "int value", is_node: false },
    FunctionSig { name: "int_to_float4", return_type: "float4", params: "int value", is_node: false },
    FunctionSig { name: "int_to_bool", return_type: "bool", params: "int value", is_node: false },
    FunctionSig { name: "float2_to_float", return_type: "float", params: "float2 value", is_node: false },
    FunctionSig { name: "float2_to_int", return_type: "int", params: "float2 value", is_node: false },
    FunctionSig { name: "float2_to_int2", return_type: "int2", params: "float2 value", is_node: false },
    FunctionSig { name: "float2_to_int3", return_type: "int3", params: "float2 value", is_node: false },
    FunctionSig { name: "float2_to_float3", return_type: "float3", params: "float2 value", is_node: false },
    FunctionSig { name: "float2_to_color", return_type: "float4", params: "float2 value", is_node: false },
    FunctionSig { name: "float2_to_float4", return_type: "float4", params: "float2 value", is_node: false },
    FunctionSig { name: "float2_to_bool", return_type: "bool", params: "float2 value", is_node: false },
    FunctionSig { name: "float2_to_quaternion", return_type: "float4", params: "float2 value", is_node: false },
    FunctionSig { name: "float3_to_float", return_type: "float", params: "float3 value", is_node: false },
    FunctionSig { name: "float3_to_int", return_type: "int", params: "float3 value", is_node: false },
    FunctionSig { name: "float3_to_int2", return_type: "int2", params: "float3 value", is_node: false },
    FunctionSig { name: "float3_to_int3", return_type: "int3", params: "float3 value", is_node: false },
    FunctionSig { name: "float3_to_float2", return_type: "float2", params: "float3 value", is_node: false },
    FunctionSig { name: "float3_to_color", return_type: "float4", params: "float3 value", is_node: false },
    FunctionSig { name: "float3_to_float4", return_type: "float4", params: "float3 value", is_node: false },
    FunctionSig { name: "float3_to_bool", return_type: "bool", params: "float3 value", is_node: false },
    FunctionSig { name: "float3_to_quaternion", return_type: "float4", params: "float3 value", is_node: false },
    FunctionSig { name: "color_to_float", return_type: "float", params: "float4 value, float3 luminance_coefficients", is_node: false },
    FunctionSig { name: "color_to_int", return_type: "int", params: "float4 value, float3 luminance_coefficients", is_node: false },
    FunctionSig { name: "color_to_int2", return_type: "int2", params: "float4 value", is_node: false },
    FunctionSig { name: "color_to_int3", return_type: "int3", params: "float4 value", is_node: false },
    FunctionSig { name: "color_to_float2", return_type: "float2", params: "float4 value", is_node: false },
    FunctionSig { name: "color_to_float3", return_type: "float3", params: "float4 value", is_node: false },
    FunctionSig { name: "color_to_float4", return_type: "float4", params: "float4 value", is_node: false },
    FunctionSig { name: "color_to_bool", return_type: "bool", params: "float4 value, float3 luminance_coefficients", is_node: false },
    FunctionSig { name: "float4_to_float", return_type: "float", params: "float4 value", is_node: false },
    FunctionSig { name: "float4_to_int", return_type: "int", params: "float4 value", is_node: false },
    FunctionSig { name: "float4_to_int2", return_type: "int2", params: "float4 value", is_node: false },
    FunctionSig { name: "float4_to_int3", return_type: "int3", params: "float4 value", is_node: false },
    FunctionSig { name: "float4_to_float2", return_type: "float2", params: "float4 value", is_node: false },
    FunctionSig { name: "float4_to_float3", return_type: "float3", params: "float4 value", is_node: false },
    FunctionSig { name: "float4_to_color", return_type: "float4", params: "float4 value", is_node: false },
    FunctionSig { name: "float4_to_bool", return_type: "bool", params: "float4 value", is_node: false },
    FunctionSig { name: "float4_to_quaternion", return_type: "float4", params: "float4 value", is_node: false },
    FunctionSig { name: "int2_to_float", return_type: "float", params: "int2 value", is_node: false },
    FunctionSig { name: "int2_to_int", return_type: "int", params: "int2 value", is_node: false },
    FunctionSig { name: "int2_to_int3", return_type: "int3", params: "int2 value", is_node: false },
    FunctionSig { name: "int2_to_float2", return_type: "float2", params: "int2 value", is_node: false },
    FunctionSig { name: "int2_to_float3", return_type: "float3", params: "int2 value", is_node: false },
    FunctionSig { name: "int2_to_color", return_type: "float4", params: "int2 value", is_node: false },
    FunctionSig { name: "int2_to_float4", return_type: "float4", params: "int2 value", is_node: false },
    FunctionSig { name: "int2_to_bool", return_type: "bool", params: "int2 value", is_node: false },
    FunctionSig { name: "int3_to_float", return_type: "float", params: "int3 value", is_node: false },
    FunctionSig { name: "int3_to_int", return_type: "int", params: "int3 value", is_node: false },
    FunctionSig { name: "int3_to_int2", return_type: "int2", params: "int3 value", is_node: false },
    FunctionSig { name: "int3_to_float2", return_type: "float2", params: "int3 value", is_node: false },
    FunctionSig { name: "int3_to_float3", return_type: "float3", params: "int3 value", is_node: false },
    FunctionSig { name: "int3_to_color", return_type: "float4", params: "int3 value", is_node: false },
    FunctionSig { name: "int3_to_float4", return_type: "float4", params: "int3 value", is_node: false },
    FunctionSig { name: "int3_to_bool", return_type: "bool", params: "int3 value", is_node: false },
    FunctionSig { name: "bool_to_float", return_type: "float", params: "bool value", is_node: false },
    FunctionSig { name: "bool_to_int", return_type: "int", params: "bool value", is_node: false },
    FunctionSig { name: "bool_to_float2", return_type: "float2", params: "bool value", is_node: false },
    FunctionSig { name: "bool_to_float3", return_type: "float3", params: "bool value", is_node: false },
    FunctionSig { name: "bool_to_color", return_type: "float4", params: "bool value", is_node: false },
    FunctionSig { name: "bool_to_float4", return_type: "float4", params: "bool value", is_node: false },
    FunctionSig { name: "bool_to_int2", return_type: "int2", params: "bool value", is_node: false },
    FunctionSig { name: "bool_to_int3", return_type: "int3", params: "bool value", is_node: false },
    FunctionSig { name: "float4x4_to_quaternion", return_type: "float4", params: "float4x4 mat", is_node: false },
    FunctionSig { name: "quaternion_to_float2", return_type: "float2", params: "float4 value", is_node: false },
    FunctionSig { name: "quaternion_to_float3", return_type: "float3", params: "float4 value", is_node: false },
    FunctionSig { name: "quaternion_to_float4", return_type: "float4", params: "float4 value", is_node: false },
    FunctionSig { name: "quaternion_to_float4x4", return_type: "float4x4", params: "float4 value", is_node: false },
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

#include "gpu_shader_math_matrix_construct.bsl.hh"
#include "gpu_shader_math_rotation_conversion.bsl.hh"

/* --------------------------------------------------------------------
 * Float to other.
 */

int float_to_int(float value)
{
  return int(value);
}

int2 float_to_int2(float value)
{
  return int2(float_to_int(value));
}

int3 float_to_int3(float value)
{
  return int3(float_to_int(value));
}

float2 float_to_float2(float value)
{
  return float2(value);
}

float3 float_to_float3(float value)
{
  return float3(value);
}

float4 float_to_color(float value)
{
  return float4(float3(value), 1.0f);
}

float4 float_to_float4(float value)
{
  return float4(value);
}

bool float_to_bool(float value)
{
  return value > 0.0f;
}

float4 float_to_quaternion(float value)
{
  return to_quaternion(EulerXYZ::from_float3(float3(value))).as_float4();
}

/* --------------------------------------------------------------------
 * Int to other.
 */

float int_to_float(int value)
{
  return float(value);
}

int2 int_to_int2(int value)
{
  return int2(value);
}

int3 int_to_int3(int value)
{
  return int3(value);
}

float2 int_to_float2(int value)
{
  return float_to_float2(int_to_float(value));
}

float3 int_to_float3(int value)
{
  return float_to_float3(int_to_float(value));
}

float4 int_to_color(int value)
{
  return float_to_color(int_to_float(value));
}

float4 int_to_float4(int value)
{
  return float_to_float4(int_to_float(value));
}

bool int_to_bool(int value)
{
  return value > 0;
}

/* --------------------------------------------------------------------
 * Float2 to other.
 */

float float2_to_float(float2 value)
{
  return dot(value, float2(1.0f)) / 2.0f;
}

int float2_to_int(float2 value)
{
  return float_to_int(float2_to_float(value));
}

int2 float2_to_int2(float2 value)
{
  return int2(value);
}

int3 float2_to_int3(float2 value)
{
  return int3(int2(value), 0);
}

float3 float2_to_float3(float2 value)
{
  return float3(value, 0.0f);
}

float4 float2_to_color(float2 value)
{
  return float4(value, 0.0f, 1.0f);
}

float4 float2_to_float4(float2 value)
{
  return float4(value, 0.0f, 0.0f);
}

bool float2_to_bool(float2 value)
{
  return !all(equal(value, float2(0.0f)));
}

float4 float2_to_quaternion(float2 value)
{
  return to_quaternion(EulerXYZ::from_float3(float3(value, 0.0f))).as_float4();
}

/* --------------------------------------------------------------------
 * Float3 to other.
 */

float float3_to_float(float3 value)
{
  return dot(value, float3(1.0f)) / 3.0f;
}

int float3_to_int(float3 value)
{
  return float_to_int(float3_to_float(value));
}

int2 float3_to_int2(float3 value)
{
  return float_to_int2(float3_to_float(value));
}

int3 float3_to_int3(float3 value)
{
  return int3(value);
}

float2 float3_to_float2(float3 value)
{
  return value.xy;
}

float4 float3_to_color(float3 value)
{
  return float4(value, 1.0f);
}

float4 float3_to_float4(float3 value)
{
  return float4(value, 0.0f);
}

bool float3_to_bool(float3 value)
{
  return !all(equal(value, float3(0.0f)));
}

float4 float3_to_quaternion(float3 value)
{
  return to_quaternion(EulerXYZ::from_float3(value)).as_float4();
}

/* --------------------------------------------------------------------
 * Color to other.
 */

float color_to_float(float4 value, float3 luminance_coefficients)
{
  return dot(value.rgb, luminance_coefficients);
}

int color_to_int(float4 value, float3 luminance_coefficients)
{
  return float_to_int(color_to_float(value, luminance_coefficients));
}

int2 color_to_int2(float4 value)
{
  return int2(value.rg);
}

int3 color_to_int3(float4 value)
{
  return int3(value.rgb);
}

float2 color_to_float2(float4 value)
{
  return value.rg;
}

float3 color_to_float3(float4 value)
{
  return value.rgb;
}

float4 color_to_float4(float4 value)
{
  return value;
}

bool color_to_bool(float4 value, float3 luminance_coefficients)
{
  return color_to_float(value, luminance_coefficients) > 0.0f;
}

/* --------------------------------------------------------------------
 * Float4 to other.
 */

float float4_to_float(float4 value)
{
  return dot(value, float4(1.0f)) / 4.0f;
}

int float4_to_int(float4 value)
{
  return float_to_int(float4_to_float(value));
}

int2 float4_to_int2(float4 value)
{
  return int2(value.xy);
}

int3 float4_to_int3(float4 value)
{
  return int3(value.xyz);
}

float2 float4_to_float2(float4 value)
{
  return value.xy;
}

float3 float4_to_float3(float4 value)
{
  return value.xyz;
}

float4 float4_to_color(float4 value)
{
  return value;
}

bool float4_to_bool(float4 value)
{
  return !all(equal(value, float4(0.0f)));
}

float4 float4_to_quaternion(float4 value)
{
  return value;
}

/* --------------------------------------------------------------------
 * Int2 to other.
 */

float int2_to_float(int2 value)
{
  return float2_to_float(float2(value));
}

int int2_to_int(int2 value)
{
  return midpoint(value.x, value.y);
}

int3 int2_to_int3(int2 value)
{
  return int3(value, 0);
}

float2 int2_to_float2(int2 value)
{
  return float2(value);
}

float3 int2_to_float3(int2 value)
{
  return float3(float2(value), 0.0f);
}

float4 int2_to_color(int2 value)
{
  return float4(float2(value), 0.0f, 1.0f);
}

float4 int2_to_float4(int2 value)
{
  return float4(float2(value), 0.0f, 0.0f);
}

bool int2_to_bool(int2 value)
{
  return !all(equal(value, int2(0)));
}

/* --------------------------------------------------------------------
 * Int3 to other.
 */

float int3_to_float(int3 value)
{
  return float3_to_float(float3(value));
}

int int3_to_int(int3 value)
{
  return int(int3_to_float(value));
}

int2 int3_to_int2(int3 value)
{
  return value.xy;
}

float2 int3_to_float2(int3 value)
{
  return float2(value.xy);
}

float3 int3_to_float3(int3 value)
{
  return float3(value);
}

float4 int3_to_color(int3 value)
{
  return float4(float3(value), 1.0f);
}

float4 int3_to_float4(int3 value)
{
  return float4(float3(value), 0.0f);
}

bool int3_to_bool(int3 value)
{
  return !all(equal(value, int3(0)));
}

/* --------------------------------------------------------------------
 * Bool to other.
 */

float bool_to_float(bool value)
{
  return float(value);
}

int bool_to_int(bool value)
{
  return int(value);
}

float2 bool_to_float2(bool value)
{
  return float2(value);
}

float3 bool_to_float3(bool value)
{
  return float3(value);
}

float4 bool_to_color(bool value)
{
  return value ? float4(1.0f) : float4(0.0f, 0.0f, 0.0f, 1.0f);
}

float4 bool_to_float4(bool value)
{
  return float4(value);
}

int2 bool_to_int2(bool value)
{
  return int2(value);
}

int3 bool_to_int3(bool value)
{
  return int3(value);
}

/* --------------------------------------------------------------------
 * Float4x4 to other.
 */

float4 float4x4_to_quaternion(float4x4 mat)
{
  float3 unused_size;
  float3x3 mat_3x3 = normalize_and_get_size(to_float3x3(mat), unused_size);
  return to_quaternion(to_euler(mat_3x3)).as_float4();
}

/* --------------------------------------------------------------------
 * Quaternion to other.
 */

float2 quaternion_to_float2(float4 value)
{
  Quaternion quat = Quaternion::from_float4(value);
  return to_euler(from_rotation(quat)).as_float3().xy();
}

float3 quaternion_to_float3(float4 value)
{
  Quaternion quat = Quaternion::from_float4(value);
  return to_euler(from_rotation(quat)).as_float3();
}

float4 quaternion_to_float4(float4 value)
{
  return value;
}

float4x4 quaternion_to_float4x4(float4 value)
{
  Quaternion quat = Quaternion::from_float4(value);
  float3x3 mat_3x3 = from_rotation(quat);
  return float4x4(float4(mat_3x3[0], 0.0f),
                  float4(mat_3x3[1], 0.0f),
                  float4(mat_3x3[2], 0.0f),
                  float4(0.0f, 0.0f, 0.0f, 1.0f));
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
        assert_eq!(FUNCTIONS.len(), 81);
        assert_eq!(INCLUDES.len(), 2);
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
