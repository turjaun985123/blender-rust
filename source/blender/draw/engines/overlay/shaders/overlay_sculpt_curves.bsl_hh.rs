//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_sculpt_curves.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Sculpt curves selection overlay and cage wireframe.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_sculpt_curves.bsl.hh";
pub const ORIGINAL_LINES: u32 = 158;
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

pub const INCLUDES: &[&str] = &["draw_curves.bsl.hh", "draw_model.bsl.hh", "draw_view.bsl.hh", "overlay_common.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Fragment, "frag_main"), (ShaderStage::Vertex, "vert_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 1, kind: "attribute", name: "float selection", access: Access::Read },
    Binding { slot: 2, kind: "sampler", name: "samplerBuffer selection_tx", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool is_point_domain", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float selection_opacity", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float opacity", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "sculpt_curves_selection", kind: "PipelineGraphic", stages: "sculpt_curves::selection::vert_main, sculpt_curves::selection::frag_main, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "sculpt_curves_selection_clipped", kind: "PipelineGraphic", stages: "sculpt_curves::selection::vert_main, sculpt_curves::selection::frag_main, ClippingConstant{.use_clipping = true}" },
    PipelineDef { name: "sculpt_curves_cage", kind: "PipelineGraphic", stages: "sculpt_curves::cage::vert_main, wire_frag_smooth, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "sculpt_curves_cage_clipped", kind: "PipelineGraphic", stages: "sculpt_curves::cage::vert_main, wire_frag_smooth, ClippingConstant{.use_clipping = true}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// Selection: sampler(2) selection buffer, push is_point_domain,
// selection_opacity; per-point/curve selection fetched by vertex id,
// colored selected vs unselected. Cage: attribute pos+selection,
// push opacity, wire color by selection.
"#;

pub fn selection_color(selected: bool, opacity: f32, sel: Float4, unsel: Float4) -> Float4 {
    let mut c = if selected { sel } else { unsel };
    c[3] *= opacity;
    c
}
/// Buffer index: point domain uses vertex id, curve domain uses curve id.
pub fn selection_index(vertex_id: u32, curve_id: u32, point_domain: bool) -> u32 {
    if point_domain { vertex_id } else { curve_id }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn sculpt_curves() {
        assert_eq!(selection_color(true,0.5,[1.0,0.0,0.0,1.0],[0.0;4])[3], 0.5);
        assert_eq!(selection_index(7,3,false), 3);
        assert_eq!(selection_index(7,3,true), 7);
    }
}
