//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_cavity.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Alchemy SSAO cavity/edge computation for workbench composite.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_cavity.bsl.hh";
pub const ORIGINAL_LINES: u32 = 112;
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

pub const INCLUDES: &[&str] = &["draw_view.bsl.hh", "workbench_common.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 7, kind: "sampler", name: "sampler2D jitter_tx", access: Access::Read },
    Binding { slot: 5, kind: "uniform", name: "const float4", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// sampler(7) jitter, uniform(5) vec4 cavity_samples[512].
// Early-out depth 0/1. Screen-space offset from winmat*cavity_distance.
// Per sample: jitter-rotate disk dir, fetch depth (background trick:
// s_depth=depth, z-=distance), dir/len, bias 0.05*len+0.0001,
// attenuation 1/(len*(1+len^2*attenuation)); accumulate cavity/edge,
// scale by sample_count_inv, clamp cavity*valley to [0,1], edges*ridge.
"#;

pub const CAVITY_SAMPLES_MAX: usize = 512;
pub const JITTER_SLOT: i32 = 7;
pub const SAMPLES_SLOT: i32 = 5;
pub fn cavity_early_out(depth: f32) -> bool { depth == 1.0 || depth == 0.0 }
pub fn sample_bias(len: f32) -> f32 { 0.05 * len + 0.0001 }
pub fn attenuation(len: f32, cavity_attenuation: f32) -> f32 {
    1.0 / (len * (1.0 + len*len*cavity_attenuation))
}
/// Accumulate one sample; returns (cavity_add, edge_add).
pub fn accumulate(f_cavities: f32, len: f32, cavity_attenuation: f32) -> (f32, f32) {
    let bias = sample_bias(len);
    let att = attenuation(len, cavity_attenuation);
    let cav = if f_cavities > -bias { f_cavities * att } else { 0.0 };
    let edge = if -f_cavities > bias { -f_cavities * att } else { 0.0 };
    (cav, edge)
}
pub fn finalize(cavities: f32, edges: f32, count_inv: f32,
                valley: f32, ridge: f32) -> (f32, f32) {
    ((cavities*count_inv*valley).clamp(0.0,1.0), edges*count_inv*ridge)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn cavity() {
        assert!(cavity_early_out(1.0)); assert!(!cavity_early_out(0.5));
        assert_eq!(attenuation(1.0,0.0), 1.0);
        let (c,e) = accumulate(0.5,1.0,0.0);
        assert_eq!((c,e),(0.5,0.0));
        assert_eq!(finalize(2.0,1.0,0.5,1.0,2.0),(1.0,1.0));
    }
}
