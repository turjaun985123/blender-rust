//! Rust port of upstream Blender file `source/blender/compositor/shaders/library/gpu_shader_compositor_separate_combine.glsl`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! Shader module: the GLSL source is embedded verbatim in
//! `SHADER_SOURCE` (the form a GPU backend consumes), together with
//! its stage, create-info name(s), includes, preprocessor defines,
//! function signatures, texture/image identifiers it references,
//! shared-memory declarations and numeric host-side constants.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/library/gpu_shader_compositor_separate_combine.glsl";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 149;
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
pub const INCLUDES: &[&str] = &["gpu_shader_common_color_utils.bsl.hh"];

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
    FunctionSig { name: "node_composite_combine_xyz", return_type: "void", params: "float x, float y, float z, float3 &vector", is_node: true },
    FunctionSig { name: "node_composite_separate_xyz", return_type: "void", params: "float3 vector, float &x, float &y, float &z", is_node: true },
    FunctionSig { name: "node_composite_combine_rgba", return_type: "void", params: "float r, float g, float b, float a, float4 &color", is_node: true },
    FunctionSig { name: "node_composite_separate_rgba", return_type: "void", params: "float4 color, float &r, float &g, float &b, float &a", is_node: true },
    FunctionSig { name: "node_composite_combine_hsva", return_type: "void", params: "float h, float s, float v, float a, float4 &color", is_node: true },
    FunctionSig { name: "node_composite_separate_hsva", return_type: "void", params: "float4 color, float &h, float &s, float &v, float &a", is_node: true },
    FunctionSig { name: "node_composite_combine_hsla", return_type: "void", params: "float h, float s, float l, float a, float4 &color", is_node: true },
    FunctionSig { name: "node_composite_separate_hsla", return_type: "void", params: "float4 color, float &h, float &s, float &l, float &a", is_node: true },
    FunctionSig { name: "node_composite_combine_ycca_itu_601", return_type: "void", params: "float y, float cb, float cr, float a, float4 &color", is_node: true },
    FunctionSig { name: "node_composite_combine_ycca_itu_709", return_type: "void", params: "float y, float cb, float cr, float a, float4 &color", is_node: true },
    FunctionSig { name: "node_composite_combine_ycca_jpeg", return_type: "void", params: "float y, float cb, float cr, float a, float4 &color", is_node: true },
    FunctionSig { name: "node_composite_separate_ycca_itu_601", return_type: "void", params: "float4 color, float &y, float &cb, float &cr, float &a", is_node: true },
    FunctionSig { name: "node_composite_separate_ycca_itu_709", return_type: "void", params: "float4 color, float &y, float &cb, float &cr, float &a", is_node: true },
    FunctionSig { name: "node_composite_separate_ycca_jpeg", return_type: "void", params: "float4 color, float &y, float &cb, float &cr, float &a", is_node: true },
    FunctionSig { name: "node_composite_combine_yuva_itu_709", return_type: "void", params: "float y, float u, float v, float a, float4 &color", is_node: true },
    FunctionSig { name: "node_composite_separate_yuva_itu_709", return_type: "void", params: "float4 color, float &y, float &u, float &v, float &a", is_node: true },
];

/// Texture (`*_tx`) and image (`*_img`) identifiers the shader
/// references; their slots/formats live in the matching create-info.
pub const BINDING_IDENTIFIERS: &[&str] = &[];

/// `shared` (workgroup) variable declarations, without the keyword.
pub const SHARED_VARIABLES: &[&str] = &[];

/// The GLSL source, embedded verbatim for the GPU backend.
pub const SHADER_SOURCE: &str = r#"/* SPDX-FileCopyrightText: 2022-2023 Blender Authors
 *
 * SPDX-License-Identifier: GPL-2.0-or-later */

#include "gpu_shader_common_color_utils.bsl.hh"

/* ** Combine/Separate XYZ ** */

[[node]]
void node_composite_combine_xyz(float x, float y, float z, float3 &vector)
{
  vector = float3(x, y, z);
}

[[node]]
void node_composite_separate_xyz(float3 vector, float &x, float &y, float &z)
{
  x = vector.x;
  y = vector.y;
  z = vector.z;
}

/* ** Combine/Separate RGBA ** */

[[node]]
void node_composite_combine_rgba(float r, float g, float b, float a, float4 &color)
{
  color = float4(r, g, b, a);
}

[[node]]
void node_composite_separate_rgba(float4 color, float &r, float &g, float &b, float &a)
{
  r = color.r;
  g = color.g;
  b = color.b;
  a = color.a;
}

/* ** Combine/Separate HSVA ** */

[[node]]
void node_composite_combine_hsva(float h, float s, float v, float a, float4 &color)
{
  hsv_to_rgb(float4(h, s, v, a), color);
}

[[node]]
void node_composite_separate_hsva(float4 color, float &h, float &s, float &v, float &a)
{
  float4 hsva;
  rgb_to_hsv(color, hsva);
  h = hsva.x;
  s = hsva.y;
  v = hsva.z;
  a = hsva.a;
}

/* ** Combine/Separate HSLA ** */

[[node]]
void node_composite_combine_hsla(float h, float s, float l, float a, float4 &color)
{
  hsl_to_rgb(float4(h, s, l, a), color);
  color.rgb = max(color.rgb, float3(0.0f));
}

[[node]]
void node_composite_separate_hsla(float4 color, float &h, float &s, float &l, float &a)
{
  float4 hsla;
  rgb_to_hsl(color, hsla);
  h = hsla.x;
  s = hsla.y;
  l = hsla.z;
  a = hsla.a;
}

/* ** Combine/Separate YCCA ** */

[[node]]
void node_composite_combine_ycca_itu_601(float y, float cb, float cr, float a, float4 &color)
{
  ycca_to_rgba_itu_601(float4(y, cb, cr, a), color);
}

[[node]]
void node_composite_combine_ycca_itu_709(float y, float cb, float cr, float a, float4 &color)
{
  ycca_to_rgba_itu_709(float4(y, cb, cr, a), color);
}

[[node]]
void node_composite_combine_ycca_jpeg(float y, float cb, float cr, float a, float4 &color)
{
  ycca_to_rgba_jpeg(float4(y, cb, cr, a), color);
}

[[node]]
void node_composite_separate_ycca_itu_601(float4 color, float &y, float &cb, float &cr, float &a)
{
  float4 ycca;
  rgba_to_ycca_itu_601(color, ycca);
  y = ycca.x;
  cb = ycca.y;
  cr = ycca.z;
  a = ycca.a;
}

[[node]]
void node_composite_separate_ycca_itu_709(float4 color, float &y, float &cb, float &cr, float &a)
{
  float4 ycca;
  rgba_to_ycca_itu_709(color, ycca);
  y = ycca.x;
  cb = ycca.y;
  cr = ycca.z;
  a = ycca.a;
}

[[node]]
void node_composite_separate_ycca_jpeg(float4 color, float &y, float &cb, float &cr, float &a)
{
  float4 ycca;
  rgba_to_ycca_jpeg(color, ycca);
  y = ycca.x;
  cb = ycca.y;
  cr = ycca.z;
  a = ycca.a;
}

/* ** Combine/Separate YUVA ** */

[[node]]
void node_composite_combine_yuva_itu_709(float y, float u, float v, float a, float4 &color)
{
  yuva_to_rgba_itu_709(float4(y, u, v, a), color);
}

[[node]]
void node_composite_separate_yuva_itu_709(float4 color, float &y, float &u, float &v, float &a)
{
  float4 yuva;
  rgba_to_yuva_itu_709(color, yuva);
  y = yuva.x;
  u = yuva.y;
  v = yuva.z;
  a = yuva.a;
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
        assert_eq!(FUNCTIONS.len(), 16);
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
