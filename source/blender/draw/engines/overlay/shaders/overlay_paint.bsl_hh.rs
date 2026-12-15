//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_paint.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Paint mode wire/face/vertex overlay with selection flag coloring.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_paint.bsl.hh";
pub const ORIGINAL_LINES: u32 = 235;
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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "overlay_common.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Vertex, "vert_main"), (ShaderStage::Vertex, "vert_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 1, kind: "attribute", name: "int paint_overlay_flag", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool use_select", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float4 color", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "paint_wire", kind: "PipelineGraphic", stages: "paint::wire::vert_main, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "paint_wire_clipped", kind: "PipelineGraphic", stages: "paint::wire::vert_main, wire_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "paint_face", kind: "PipelineGraphic", stages: "paint::face::vert_main, wire_frag_no_aa, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "paint_face_clipped", kind: "PipelineGraphic", stages: "paint::face::vert_main, wire_frag_no_aa, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "paint_point", kind: "PipelineGraphic", stages: "paint::vert::vert_main, point_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "paint_point_clipped", kind: "PipelineGraphic", stages: "paint::vert::vert_main, point_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// attribute pos(0), paint_overlay_flag(1); wire: push use_select, color by
// select/hidden flag sign; face: push color flat; vert: theme point colors
// sized by vertex size. All clip-plane aware.
"#;

/// Flag sign convention: >0 selected, <0 hidden (when use_select).
pub fn paint_flag_state(flag: i32, use_select: bool) -> (bool, bool) {
    if !use_select { return (false, false); }
    (flag > 0, flag < 0)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn flags() {
        assert_eq!(paint_flag_state(1,true), (true,false));
        assert_eq!(paint_flag_state(-1,true), (false,true));
        assert_eq!(paint_flag_state(1,false), (false,false));
    }
}
