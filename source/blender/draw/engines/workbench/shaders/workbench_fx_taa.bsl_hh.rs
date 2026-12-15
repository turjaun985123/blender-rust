//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_fx_taa.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Temporal AA resolve: 3x3 weighted log-space accumulation.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_fx_taa.bsl.hh";
pub const ORIGINAL_LINES: u32 = 53;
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
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert"), (ShaderStage::Fragment, "frag")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "sampler", name: "sampler2D color_buffer", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float samplesWeights", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "workbench_taa", kind: "PipelineGraphic", stages: "workbench::taa::vert, workbench::taa::frag" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// push samplesWeights[9]; sampler(0) color_buffer.
// 3x3 taps clamped to [0,1e10], rgb -> log2(rgb+1), weighted sum.
"#;

pub fn taa_resolve(taps: [Float4;9], weights: [f32;9]) -> Float4 {
    let mut acc = [0.0;4];
    for (c,w) in taps.iter().zip(weights.iter()) {
        for i in 0..4 {
            let v = c[i].clamp(0.0,1e10);
            let v = if i < 3 { (v+1.0).log2() } else { v };
            acc[i] += v * w;
        }
    }
    acc
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn taa() {
        let mut w = [0.0;9]; w[4] = 1.0;
        let out = taa_resolve([[1.0,3.0,0.0,0.5];9], w);
        assert_eq!(out,[1.0,2.0,0.0,0.5]);
    }
}
