//! Rust port of upstream Blender file `source/blender/compositor/shaders/library/gpu_shader_compositor_map_value.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/library/gpu_shader_compositor_map_value.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 62;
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
    ("BLENDER_ZMAX", "10000.0f"),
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
    FunctionSig { name: "node_composite_map_range", return_type: "void", params: "float value, float from_min, float from_max, float to_min, float to_max, const float should_clamp, float &result", is_node: true },
    FunctionSig { name: "if", return_type: "else", params: "value > BLENDER_ZMAX", is_node: false },
    FunctionSig { name: "node_composite_map_value", return_type: "void", params: "float value, float offset, float size, const float use_min, float min, const float use_max, float max, float &result", is_node: true },
];

/// Texture (`*_tx`) and image (`*_img`) identifiers the shader
/// references; their slots/formats live in the matching create-info.
pub const BINDING_IDENTIFIERS: &[&str] = &[];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &[];

/// Numeric constants mirrored for host-side use.
pub const BLENDER_ZMAX: f32 = 10000.0;

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

/* An arbitrary value determined by Blender. */
#define BLENDER_ZMAX 10000.0f

[[node]]
void node_composite_map_range(float value,
                              float from_min,
                              float from_max,
                              float to_min,
                              float to_max,
                              const float should_clamp,
                              float &result)
{
  if (abs(from_max - from_min) < 1e-6f) {
    result = 0.0f;
  }
  else {
    if (value >= -BLENDER_ZMAX && value <= BLENDER_ZMAX) {
      result = (value - from_min) / (from_max - from_min);
      result = to_min + result * (to_max - to_min);
    }
    else if (value > BLENDER_ZMAX) {
      result = to_max;
    }
    else {
      result = to_min;
    }

    if (should_clamp != 0.0f) {
      if (to_max > to_min) {
        result = clamp(result, to_min, to_max);
      }
      else {
        result = clamp(result, to_max, to_min);
      }
    }
  }
}

[[node]]
void node_composite_map_value(float value,
                              float offset,
                              float size,
                              const float use_min,
                              float min,
                              const float use_max,
                              float max,
                              float &result)
{
  result = (value + offset) * size;

  if (use_min != 0.0f && result < min) {
    result = min;
  }

  if (use_max != 0.0f && result > max) {
    result = max;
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
        assert_eq!(FUNCTIONS.len(), 3);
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
