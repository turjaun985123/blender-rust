//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_transparent_resolve.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Weighted blended OIT resolve for workbench transparency.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_transparent_resolve.bsl.hh";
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
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert"), (ShaderStage::Fragment, "resolve_weight_blended_order_independant_transparency")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "sampler", name: "sampler2D transparent_accum", access: Access::Read },
    Binding { slot: 1, kind: "sampler", name: "sampler2D transparent_revealage", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "workbench_transparent_resolve", kind: "PipelineGraphic", stages: "workbench::transparency::vert, workbench::transparency::resolve_weight_blended_order_independant_transparency" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// sampler(0) accum, sampler(1) revealage.
// rgb = accum.rgb / clamp(weight, 1e-4, 5e4); a = 1 - accum.a (revealage).
"#;

/// Revealage rides in accum alpha; weight clamped [1e-4, 5e4] (Listing 4).
pub fn resolve_oit(accum: Float4, weight: f32) -> Float4 {
    let denom = weight.clamp(1e-4, 5e4);
    [accum[0]/denom, accum[1]/denom, accum[2]/denom, 1.0 - accum[3]]
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn resolve() {
        assert_eq!(resolve_oit([1.0,0.5,0.0,0.25],2.0),[0.5,0.25,0.0,0.75]);
        assert_eq!(resolve_oit([0.0,0.0,0.0,1.0],1.0)[3],0.0);
    }
}
