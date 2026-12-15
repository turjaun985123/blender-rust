//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_fx_smaa.bsl.hh` (write-only conversion, commit 7d892b4e).
//! SMAA three-stage antialiasing wrapper (edge, blend weights, neighborhood).
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_fx_smaa.bsl.hh";
pub const ORIGINAL_LINES: u32 = 151;
pub const STATUS: &str = "written-partial";
pub const OMISSIONS: &str = "SMAA library internals (area/search texture algorithms) not mirrored; stage plumbing + fullscreen vertex mirrored";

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

pub const INCLUDES: &[&str] = &["gpu_shader_smaa_lib.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Fragment, "frag_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "sampler", name: "sampler2D color_tx", access: Access::Read },
    Binding { slot: 1, kind: "sampler", name: "sampler2D reveal_tx", access: Access::Read },
    Binding { slot: 0, kind: "sampler", name: "sampler2D edges_tx", access: Access::Read },
    Binding { slot: 1, kind: "sampler", name: "sampler2D area_tx", access: Access::Read },
    Binding { slot: 2, kind: "sampler", name: "sampler2D search_tx", access: Access::Read },
    Binding { slot: 1, kind: "sampler", name: "sampler2D blend_tx", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float mix_factor", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float taa_accumulated_weight", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "int stage", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "workbench_smaa_stage_0", kind: "PipelineGraphic", stages: "workbench::smaa::vert_main, workbench::smaa::frag_main, workbench::smaa::Constant{.stage = 0}" },
    PipelineDef { name: "workbench_smaa_stage_1", kind: "PipelineGraphic", stages: "workbench::smaa::vert_main, workbench::smaa::frag_main, workbench::smaa::Constant{.stage = 1}" },
    PipelineDef { name: "workbench_smaa_stage_2", kind: "PipelineGraphic", stages: "workbench::smaa::vert_main, workbench::smaa::frag_main, workbench::smaa::Constant{.stage = 2}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// Constant stage 0/1/2. Stage0 sampler color+reveal -> edges.
// Stage1 sampler edges+area+search -> blend weights.
// Stage2 sampler color+blend, push mix_factor, taa_accumulated_weight.
// Fullscreen triangle from vertex id % 3.
"#;

pub fn fullscreen_vertex(vert_id: i32) -> (Float2, Float2) {
    let v = vert_id % 3;
    let x = -1.0 + ((v & 1) << 2) as f32;
    let y = -1.0 + ((v & 2) << 1) as f32;
    ([x,y], [(x+1.0)*0.5, (y+1.0)*0.5])
}
pub const STAGE_SAMPLERS: [&[&str]; 3] = [
    &["color_tx","reveal_tx"], &["edges_tx","area_tx","search_tx"],
    &["color_tx","blend_tx"]];
#[cfg(test)]
mod tests { use super::*;
    #[test] fn smaa() {
        assert_eq!(fullscreen_vertex(0).0,[-1.0,-1.0]);
        assert_eq!(fullscreen_vertex(1).0,[3.0,-1.0]);
        assert_eq!(fullscreen_vertex(2).0,[-1.0,3.0]);
        assert_eq!(STAGE_SAMPLERS[1].len(),3);
    }
}
