//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_depth.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Depth merge into framebuffer + overlay in-front depth reset.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_depth.bsl.hh";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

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

pub const INCLUDES: &[&str] = &["gpu_shader_fullscreen.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert"), (ShaderStage::Fragment, "merge"), (ShaderStage::Fragment, "overlay")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "sampler", name: "sampler2DDepth depth_tx", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "workbench_merge_depth", kind: "PipelineGraphic", stages: "workbench::depth::vert, workbench::depth::merge" },
    PipelineDef { name: "workbench_overlay_depth", kind: "PipelineGraphic", stages: "workbench::depth::vert, workbench::depth::overlay" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// fullscreen vert; merge: sampler(0) depth, out_depth = texel at frag uv.
// overlay: out_depth = 0 (in-front stencil preparation).
"#;

pub fn merge_depth(sampled: f32) -> f32 { sampled }
pub fn overlay_depth() -> f32 { 0.0 }
pub fn screen_uv(frag_co: Float2, size: Float2) -> Float2 {
    [frag_co[0]/size[0], frag_co[1]/size[1]]
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn depth() {
        assert_eq!(merge_depth(0.25),0.25);
        assert_eq!(overlay_depth(),0.0);
        assert_eq!(screen_uv([50.0,25.0],[100.0,50.0]),[0.5,0.5]);
    }
}
