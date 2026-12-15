//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_fx_dof.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Workbench depth of field: prepare/downsample/blur1/blur2/resolve (49-sample gather).
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_fx_dof.bsl.hh";
pub const ORIGINAL_LINES: u32 = 408;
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

pub const INCLUDES: &[&str] = &["draw_view.bsl.hh", "gpu_shader_fullscreen.bsl.hh", "gpu_shader_math_safe.bsl.hh", "gpu_shader_math_vector_reduce.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert"), (ShaderStage::Fragment, "prepare"), (ShaderStage::Fragment, "downsample"), (ShaderStage::Fragment, "blur1"), (ShaderStage::Fragment, "blur2"), (ShaderStage::Fragment, "resolve")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "sampler", name: "sampler2D input_coc_tx", access: Access::Read },
    Binding { slot: 1, kind: "sampler", name: "sampler2D scene_color_tx", access: Access::Read },
    Binding { slot: 2, kind: "sampler", name: "sampler2D scene_depth_tx", access: Access::Read },
    Binding { slot: 3, kind: "sampler", name: "sampler2D half_res_color_tx", access: Access::Read },
    Binding { slot: 4, kind: "sampler", name: "sampler2D blur_tx", access: Access::Read },
    Binding { slot: 5, kind: "sampler", name: "sampler2D noise_tx", access: Access::Read },
    Binding { slot: 1, kind: "uniform", name: "float4 samples", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float2 inverted_viewport_size", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float2 near_far", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float3 dof_params", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float noise_offset", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "workbench_effect_dof_prepare", kind: "PipelineGraphic", stages: "workbench::dof::vert, workbench::dof::prepare" },
    PipelineDef { name: "workbench_effect_dof_downsample", kind: "PipelineGraphic", stages: "workbench::dof::vert, workbench::dof::downsample" },
    PipelineDef { name: "workbench_effect_dof_blur1", kind: "PipelineGraphic", stages: "workbench::dof::vert, workbench::dof::blur1" },
    PipelineDef { name: "workbench_effect_dof_blur2", kind: "PipelineGraphic", stages: "workbench::dof::vert, workbench::dof::blur2" },
    PipelineDef { name: "workbench_effect_dof_resolve", kind: "PipelineGraphic", stages: "workbench::dof::vert, workbench::dof::resolve" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// push inverted_viewport_size, near_far, dof_params, noise_offset.
// MAX_COC_SIZE 100, dof_sample_count 49, uniform(1) samples[49].
// Prepare: coc from depth; downsample half-res; blur1 gather with
// min/max coc weighting; blur2; resolve composite by signed coc.
"#;

pub const MAX_COC_SIZE: f32 = 100.0;
pub const DOF_SAMPLE_COUNT: usize = 49;
/// Signed circle-of-confusion encode into [0,1] (sign = fore/background).
pub fn dof_encode_coc(coc: f32) -> f32 {
    (coc / MAX_COC_SIZE).clamp(-1.0,1.0) * 0.5 + 0.5
}
pub fn dof_decode_signed_coc(encoded: f32) -> f32 {
    (encoded * 2.0 - 1.0) * MAX_COC_SIZE
}
pub fn sum_weighted(samples: &[(Float3, f32)]) -> Float3 {
    let mut acc = [0.0;3]; let mut wsum = 0.0;
    for (c,w) in samples { for i in 0..3 { acc[i] += c[i]*w; } wsum += w; }
    if wsum > 0.0 { for i in 0..3 { acc[i] /= wsum; } }
    acc
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn dof() {
        assert_eq!(dof_encode_coc(0.0),0.5);
        assert_eq!(dof_decode_signed_coc(1.0),MAX_COC_SIZE);
        assert_eq!(sum_weighted(&[([1.0,0.0,0.0],1.0),([0.0,1.0,0.0],1.0)]),[0.5,0.5,0.0]);
    }
}
