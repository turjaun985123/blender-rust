//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_grid.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Viewport grid: multi-level axis-aligned lines generated in vertex shader, dashed/faded in fragment.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_grid.bsl.hh";
pub const ORIGINAL_LINES: u32 = 586;
pub const STATUS: &str = "written-partial";
pub const OMISSIONS: &str = "full BSL bodies re-expressed as GLSL skeleton + CPU mirror of core math; GPU execution, resource-table plumbing and clipping/select plumbing not mirrored";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage { Vertex, Fragment, Compute, Geometry, Library }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access { Read, Write, ReadWrite }
#[derive(Clone, Debug)]
pub struct Binding { pub slot: i32, pub kind: &'static str, pub name: &'static str, pub access: Access }
#[derive(Clone, Debug)]
pub struct PipelineDef { pub name: &'static str, pub kind: &'static str, pub stages: &'static str }
pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];

pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh", "gpu_shader_math_base.bsl.hh", "gpu_shader_math_vector_compare.bsl.hh", "gpu_shader_utildefines.bsl.hh", "draw_view.bsl.hh", "overlay_common.bsl.hh", "overlay_shader_shared.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert"), (ShaderStage::Fragment, "frag")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "uniform", name: "const float4", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int flags", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool is_major_axis_draw", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int grid_iter", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int num_lines", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float camera_level", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float3 camera_offset", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float3 clip_dist", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "overlay_grid", kind: "PipelineGraphic", stages: "overlay::grid::vert, overlay::grid::frag" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// uniform(0) vec4 steps[OVERLAY_GRID_STEPS_LEN]; push: flags, is_major_axis_draw,
// grid_iter, num_lines, camera_level, camera_offset, clip_dist.
// Vertex expands line instances per level/axis, clips to bbox, applies
// z offset interpolated -0.00020..0.00025 over iter*steps to avoid z-fight.
// Fragment: axis epsilon 2e-7 highlight, dash_length 4px, fade_start 0.1.
"#;

pub const Z_NEAR_OFFSET: f32 = -0.00020;
pub const Z_FAR_OFFSET: f32 = 0.00025;
pub const AXIS_EPSILON: f32 = 2e-7;
pub const DASH_LENGTH: f32 = 4.0;
pub const FADE_START: f32 = 0.1;
/// Depth bias for a grid iteration/level pair.
pub fn z_offset(iter: u32, level: u32, iter_len: u32, steps_draw: u32) -> f32 {
    let steps = (iter_len * steps_draw) as f32;
    let f = (iter * steps_draw + level) as f32 / steps;
    Z_NEAR_OFFSET + (Z_FAR_OFFSET - Z_NEAR_OFFSET) * f
}
/// Level clamped into the steps table, offset unless aligned/sim grid.
pub fn level_clamp(level: i32, aligned: bool, steps_len: i32) -> i32 {
    let off = if aligned { 0 } else { 1 };
    (level + off).clamp(0, steps_len - 1)
}
/// Step size grows by the per-axis factor each level (10x decade grid).
pub fn step_size(base: f32, level: i32) -> f32 { base * 10f32.powi(level) }
/// Dash pattern: 4px segments, alpha fades in above FADE_START.
pub fn dash_alpha(coord_px: f32, alpha: f32) -> f32 {
    if alpha <= FADE_START { return alpha; }
    if (coord_px / DASH_LENGTH).floor() as i64 % 2 == 0 { alpha } else { 0.0 }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn grid_math() {
        assert_eq!(z_offset(0,0,4,2), Z_NEAR_OFFSET);
        assert_eq!(level_clamp(9,false,8), 7);
        assert_eq!(level_clamp(0,true,8), 0);
        assert_eq!(step_size(0.1,2), 10.0);
        assert_eq!(dash_alpha(1.0,0.5), 0.5);
        assert_eq!(dash_alpha(5.0,0.5), 0.0);
        assert_eq!(dash_alpha(5.0,0.05), 0.05);
    }
}
