//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_image.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Image plane / camera background overlay with premultiply and alpha-blend handling.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_image.bsl.hh";
pub const ORIGINAL_LINES: u32 = 147;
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

pub const INCLUDES: &[&str] = &["draw_colormanagement.bsl.hh", "draw_model.bsl.hh", "draw_view.bsl.hh", "overlay_common.bsl.hh", "select_lib.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Fragment, "frag_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 0, kind: "sampler", name: "sampler2D img_tx", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool depth_set", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool is_camera_background", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool img_premultiplied", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool img_alpha_blend", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float4 color", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float4x4 winmat", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "image_plane", kind: "PipelineGraphic", stages: "image::vert_main,image::frag_main, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "image_plane_clipped", kind: "PipelineGraphic", stages: "image::vert_main,image::frag_main, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "image_plane_selectable", kind: "PipelineGraphic", stages: "image::vert_main,image::frag_main, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "image_plane_selectable_clipped", kind: "PipelineGraphic", stages: "image::vert_main,image::frag_main, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// attribute vec3 pos; sampler(0) img_tx; push: depth_set, is_camera_background,
// img_premultiplied, img_alpha_blend, color, winmat.
// Vertex: quad uv from pos, optional window-matrix placement + jitter.
// Fragment: sample, un/premultiply per flags, tint, depth write control.
"#;

pub fn quad_uv(pos: Float3) -> Float2 { [pos[0]*0.5+0.5, pos[1]*0.5+0.5] }
/// Fragment color handling: premultiplied source and/or blend target.
pub fn image_fragment(tex: Float4, tint: Float4, premultiplied: bool, alpha_blend: bool) -> Float4 {
    let mut c = tex;
    if premultiplied && c[3] > 0.0 { for i in 0..3 { c[i] /= c[3]; } }
    for i in 0..4 { c[i] *= tint[i]; }
    if alpha_blend { for i in 0..3 { c[i] *= c[3]; } }
    c
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn image() {
        assert_eq!(quad_uv([-1.0,1.0,0.0]), [0.0,1.0]);
        assert_eq!(image_fragment([0.5,0.25,0.0,0.5],[1.0;4],true,false), [1.0,0.5,0.0,0.5]);
        assert_eq!(image_fragment([1.0,0.0,0.0,0.5],[1.0;4],false,true), [0.5,0.0,0.0,0.5]);
    }
}
