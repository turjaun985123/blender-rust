//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_particle.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Particle overlay: dots, hair strands, and shape wireframes (axis/cross/circle).
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_particle.bsl.hh";
pub const ORIGINAL_LINES: u32 = 345;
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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "gpu_shader_math_constants.bsl.hh", "gpu_shader_math_matrix_transform.bsl.hh", "overlay_common.bsl.hh", "select_lib.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Fragment, "frag_main"), (ShaderStage::Vertex, "vert_main"), (ShaderStage::Vertex, "vert_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 part_pos", access: Access::Read },
    Binding { slot: 1, kind: "attribute", name: "float4 part_rot", access: Access::Read },
    Binding { slot: 2, kind: "attribute", name: "float part_val", access: Access::Read },
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 1, kind: "attribute", name: "float3 nor", access: Access::Read },
    Binding { slot: 0, kind: "sampler", name: "sampler1D weight_tx", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float4 color", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int color_type", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool is_transform", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool use_coloring", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int shape_type", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "dot", kind: "PipelineGraphic", stages: "vert_main, frag_main, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "dot_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_main, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "dot_selectable", kind: "PipelineGraphic", stages: "vert_main, frag_main, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "dot_selectable_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_main, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "strand", kind: "PipelineGraphic", stages: "hair::vert_main, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "strand_clipped", kind: "PipelineGraphic", stages: "hair::vert_main, wire_frag, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "strand_selectable", kind: "PipelineGraphic", stages: "hair::vert_main, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "strand_selectable_clipped", kind: "PipelineGraphic", stages: "hair::vert_main, wire_frag, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "shape", kind: "PipelineGraphic", stages: "wire::vert_main, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "shape_clipped", kind: "PipelineGraphic", stages: "wire::vert_main, wire_frag, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "shape_selectable", kind: "PipelineGraphic", stages: "wire::vert_main, wire_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "shape_selectable_clipped", kind: "PipelineGraphic", stages: "wire::vert_main, wire_frag, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// Dot: attribute part_pos/rot/val, sampler(0) weight ramp, push color;
// point sprite disc shaded by value. Hair: pos/nor strands, color_type,
// is_transform, use_coloring. Shape: storage(0) ParticlePointData,
// push color + shape_type, generated axis/cross/circle wire per particle.
"#;

/// Circle wire vertex for particle shape display.
pub fn circle_position(angle: f32, radius: f32) -> Float2 {
    [angle.cos()*radius, angle.sin()*radius]
}
/// Rotate 2D offset by quaternion z/w pair (particle orientation).
pub fn rotate_xy(v: Float2, quat_zw: Float2) -> Float2 {
    let (s, c) = (quat_zw[0], quat_zw[1]);
    [v[0]*(c*c-s*s) - v[1]*2.0*s*c, v[0]*2.0*s*c + v[1]*(c*c-s*s)]
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn particle() {
        assert_eq!(circle_position(0.0,2.0), [2.0,0.0]);
        let r = rotate_xy([1.0,0.0],[0.0,1.0]);
        assert_eq!(r, [1.0,0.0]);
    }
}
