//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_composite.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Workbench opaque composite: lighting mode + cavity/curvature/shadow modulation (24 variants).
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_composite.bsl.hh";
pub const ORIGINAL_LINES: u32 = 141;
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

pub const INCLUDES: &[&str] = &["gpu_shader_fullscreen.bsl.hh", "workbench_cavity.bsl.hh", "workbench_common.bsl.hh", "workbench_curvature.bsl.hh", "workbench_defines.hh", "workbench_matcap.bsl.hh", "workbench_world_light.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert"), (ShaderStage::Fragment, "frag")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 3, kind: "sampler", name: "sampler2DDepth depth_tx", access: Access::Read },
    Binding { slot: 4, kind: "sampler", name: "sampler2D normal_tx", access: Access::Read },
    Binding { slot: 5, kind: "sampler", name: "sampler2D material_tx", access: Access::Read },
    Binding { slot: 6, kind: "sampler", name: "usampler2D object_id_tx", access: Access::Read },
    Binding { slot: 8, kind: "sampler", name: "usampler2D stencil_tx", access: Access::Read },
    Binding { slot: -3, kind: "sampler", name: "sampler2DArray matcap_tx (slot WB_MATCAP_SLOT)", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "int lighting_mode", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool use_cavity", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool use_curvature", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool use_shadow", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "opaque_studio_cavity_curvature_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_STUDIO, .use_cavity = true, .use_curvature = true, .use_shadow = true }" },
    PipelineDef { name: "opaque_studio_cavity_curvature_no_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_STUDIO, .use_cavity = true, .use_curvature = true, .use_shadow = false}" },
    PipelineDef { name: "opaque_studio_cavity_no_curvature_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_STUDIO, .use_cavity = true, .use_curvature = false, .use_shadow = true }" },
    PipelineDef { name: "opaque_studio_cavity_no_curvature_no_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_STUDIO, .use_cavity = true, .use_curvature = false, .use_shadow = false}" },
    PipelineDef { name: "opaque_studio_no_cavity_curvature_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_STUDIO, .use_cavity = false, .use_curvature = true, .use_shadow = true }" },
    PipelineDef { name: "opaque_studio_no_cavity_curvature_no_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_STUDIO, .use_cavity = false, .use_curvature = true, .use_shadow = false}" },
    PipelineDef { name: "opaque_studio_no_cavity_no_curvature_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_STUDIO, .use_cavity = false, .use_curvature = false, .use_shadow = true }" },
    PipelineDef { name: "opaque_studio_no_cavity_no_curvature_no_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_STUDIO, .use_cavity = false, .use_curvature = false, .use_shadow = false}" },
    PipelineDef { name: "opaque_matcap_cavity_curvature_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_MATCAP, .use_cavity = true, .use_curvature = true, .use_shadow = true }" },
    PipelineDef { name: "opaque_matcap_cavity_curvature_no_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_MATCAP, .use_cavity = true, .use_curvature = true, .use_shadow = false}" },
    PipelineDef { name: "opaque_matcap_cavity_no_curvature_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_MATCAP, .use_cavity = true, .use_curvature = false, .use_shadow = true }" },
    PipelineDef { name: "opaque_matcap_cavity_no_curvature_no_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_MATCAP, .use_cavity = true, .use_curvature = false, .use_shadow = false}" },
    PipelineDef { name: "opaque_matcap_no_cavity_curvature_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_MATCAP, .use_cavity = false, .use_curvature = true, .use_shadow = true }" },
    PipelineDef { name: "opaque_matcap_no_cavity_curvature_no_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_MATCAP, .use_cavity = false, .use_curvature = true, .use_shadow = false}" },
    PipelineDef { name: "opaque_matcap_no_cavity_no_curvature_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_MATCAP, .use_cavity = false, .use_curvature = false, .use_shadow = true }" },
    PipelineDef { name: "opaque_matcap_no_cavity_no_curvature_no_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_MATCAP, .use_cavity = false, .use_curvature = false, .use_shadow = false}" },
    PipelineDef { name: "opaque_flat_cavity_curvature_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_FLAT, .use_cavity = true, .use_curvature = true, .use_shadow = true }" },
    PipelineDef { name: "opaque_flat_cavity_curvature_no_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_FLAT, .use_cavity = true, .use_curvature = true, .use_shadow = false}" },
    PipelineDef { name: "opaque_flat_cavity_no_curvature_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_FLAT, .use_cavity = true, .use_curvature = false, .use_shadow = true }" },
    PipelineDef { name: "opaque_flat_cavity_no_curvature_no_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_FLAT, .use_cavity = true, .use_curvature = false, .use_shadow = false}" },
    PipelineDef { name: "opaque_flat_no_cavity_curvature_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_FLAT, .use_cavity = false, .use_curvature = true, .use_shadow = true }" },
    PipelineDef { name: "opaque_flat_no_cavity_curvature_no_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_FLAT, .use_cavity = false, .use_curvature = true, .use_shadow = false}" },
    PipelineDef { name: "opaque_flat_no_cavity_no_curvature_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_FLAT, .use_cavity = false, .use_curvature = false, .use_shadow = true }" },
    PipelineDef { name: "opaque_flat_no_cavity_no_curvature_no_shadow", kind: "PipelineGraphic", stages: "vert, frag, Constants{.lighting_mode = WORKBENCH_LIGHTING_FLAT, .use_cavity = false, .use_curvature = false, .use_shadow = false}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// Constants lighting_mode/use_cavity/use_curvature/use_shadow.
// sampler 3 depth, 4 normal, 5 material, 6 object id, 8 stencil, matcap array.
// Discard depth==1. Studio: pair-decode roughness/metallic, world lighting.
// Matcap: flip N when material alpha==0. Flat: base color.
// color *= clamp((1-cavity)(1+edges)(1+curvature), 0, 4); shadow factor.
"#;

pub const LIGHTING_STUDIO: i32 = 0;
pub const LIGHTING_MATCAP: i32 = 1;
pub const LIGHTING_FLAT: i32 = 2;
pub fn modulate(color: Float3, cavity: f32, edges: f32, curvature: f32) -> Float3 {
    let f = ((1.0-cavity)*(1.0+edges)*(1.0+curvature)).clamp(0.0,4.0);
    [color[0]*f, color[1]*f, color[2]*f]
}
pub fn matcap_normal(n: Float3, material_alpha: f32) -> Float3 {
    if material_alpha > 0.0 { n } else { [-n[0],-n[1],-n[2]] }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn composite() {
        assert_eq!(modulate([1.0,0.5,0.0],0.0,0.0,0.0),[1.0,0.5,0.0]);
        assert_eq!(modulate([1.0;3],0.5,0.0,0.0),[0.5;3]);
        assert_eq!(matcap_normal([0.0,0.0,1.0],0.0),[0.0,0.0,-1.0]);
    }
}
