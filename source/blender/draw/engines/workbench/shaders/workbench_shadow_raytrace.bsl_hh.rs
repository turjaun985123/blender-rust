// Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_shadow_raytrace.bsl.hh` (write-only conversion, commit 7d892b4e).
// Ray-traced workbench shadow visibility fullscreen pass.
// Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_shadow_raytrace.bsl.hh";
pub const ORIGINAL_LINES: u32 = 81;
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

pub const INCLUDES: &[&str] = &["draw_view.bsl.hh", "gpu_shader_fullscreen.bsl.hh", "workbench_common.bsl.hh", "workbench_shader_shared.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert"), (ShaderStage::Fragment, "frag")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 1, kind: "uniform", name: "ShadowPassData pass_data", access: Access::Read },
    Binding { slot: 2, kind: "sampler", name: "sampler2DDepth depth_tx", access: Access::Read },
    Binding { slot: 3, kind: "sampler", name: "sampler2D normal_tx", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "raytrace", kind: "PipelineGraphic", stages: "vert, frag" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// uniform(1) ShadowPassData, sampler(2) depth, sampler(3) normal.
// Reconstruct position, tMin = pixel_size / max(dot(N,-light_dir),0.1),
// ray query toward light; occluded when committed intersection exists.
"#;

pub fn ray_t_min(pixel_size: f32, normal: Float3, light_direction_ws: Float3,
                 perspective_scale: f32) -> f32 {
    let ps = pixel_size * perspective_scale;
    let d = -(normal[0]*light_direction_ws[0] + normal[1]*light_direction_ws[1]
              + normal[2]*light_direction_ws[2]);
    ps / d.max(0.1)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn raytrace() {
        assert_eq!(ray_t_min(0.01,[0.0,0.0,1.0],[0.0,0.0,-1.0],1.0),0.01);
        // Upstream: tMin = pixel_size / max(dot(N, -light_direction_ws), 0.1f).
        // Here the 0.1f clamp applies, and exact f32 division 0.01f32 / 0.1f32
        // is 0.099999994 (bits 0x3dcccccc), not the f32 nearest 0.1 (0x3dcccccd).
        assert_eq!(ray_t_min(0.01,[0.0,0.0,1.0],[0.0,0.0,1.0],1.0),0.099999994);
    }
}
