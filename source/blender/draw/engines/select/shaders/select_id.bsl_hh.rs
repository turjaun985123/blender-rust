//! Rust equivalent of upstream `source/blender/draw/engines/select/shaders/select_id.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Edit-mesh select id shader (flat/uniform) + debug fullscreen colorizer.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/select/shaders/select_id.bsl.hh";
pub const ORIGINAL_LINES: u32 = 155;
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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "gpu_shader_fullscreen.bsl.hh", "overlay_common.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Fragment, "frag_main"), (ShaderStage::Vertex, "fullscreen_vert"), (ShaderStage::Fragment, "frag_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 1, kind: "attribute", name: "int index", access: Access::Read },
    Binding { slot: 0, kind: "sampler", name: "usampler2D image", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float vertex_size", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int select_id", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int offset", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float retopology_offset", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool uniform_id", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "select_id_flat", kind: "PipelineGraphic", stages: "select::edit_mesh::vert_main, select::edit_mesh::frag_main, select::edit_mesh::Constants{.uniform_id = false}, overlay::ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "select_id_flat_clipped", kind: "PipelineGraphic", stages: "select::edit_mesh::vert_main, select::edit_mesh::frag_main, select::edit_mesh::Constants{.uniform_id = false}, overlay::ClippingConstant{.use_clipping = true}" },
    PipelineDef { name: "select_id_uniform", kind: "PipelineGraphic", stages: "select::edit_mesh::vert_main, select::edit_mesh::frag_main, select::edit_mesh::Constants{.uniform_id = true}, overlay::ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "select_id_uniform_clipped", kind: "PipelineGraphic", stages: "select::edit_mesh::vert_main, select::edit_mesh::frag_main, select::edit_mesh::Constants{.uniform_id = true}, overlay::ClippingConstant{.use_clipping = true}" },
    PipelineDef { name: "select_debug_fullscreen", kind: "PipelineGraphic", stages: "select::edit_mesh::debug::fullscreen_vert, select::edit_mesh::debug::frag_main" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// Constants uniform_id; push vertex_size, select_id|offset, retopology_offset.
// select_id = uniform ? select_id : offset + attribute index(1).
// Point size = vertex_size; z += homogenous offset for retopology occlusion.
// Frag writes uint id bits. Debug: sampler(0) usampler2D, id&0x3F split
// into 2-bit rgb channels, alpha 1 when nonzero.
"#;

pub fn vertex_select_id(uniform_id: bool, select_id: i32, offset: i32, index: i32) -> i32 {
    if uniform_id { select_id } else { offset + index }
}
pub fn debug_color(px: u32) -> Float4 {
    if px == 0 { return [1.0,1.0,1.0,0.0]; }
    let px = px & 0x3F;
    [((px>>0)&0x3) as f32/3.0, ((px>>2)&0x3) as f32/3.0,
     ((px>>4)&0x3) as f32/3.0, 1.0]
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn select_id() {
        assert_eq!(vertex_select_id(false,0,100,5), 105);
        assert_eq!(vertex_select_id(true,7,100,5), 7);
        assert_eq!(debug_color(0), [1.0,1.0,1.0,0.0]);
        assert_eq!(debug_color(0x3F), [1.0,1.0,1.0,1.0]);
        assert_eq!(debug_color(1), [1.0/3.0,0.0,0.0,1.0]);
    }
}
