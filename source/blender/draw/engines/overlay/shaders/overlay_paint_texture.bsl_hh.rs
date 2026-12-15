//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_paint_texture.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Texture paint mask overlay (stencil image tinted by mask color).
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_paint_texture.bsl.hh";
pub const ORIGINAL_LINES: u32 = 96;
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

pub const INCLUDES: &[&str] = &["draw_colormanagement.bsl.hh", "draw_model.bsl.hh", "draw_view.bsl.hh", "overlay_common.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Fragment, "frag_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 1, kind: "attribute", name: "float2 mu", access: Access::Read },
    Binding { slot: 0, kind: "sampler", name: "sampler2D mask_image", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float3 mask_color", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float opacity", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool mask_invert_stencil", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool mask_image_premultiplied", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "paint_texture", kind: "PipelineGraphic", stages: "paint::tex::vert_main, paint::tex::frag_main, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "paint_texture_clipped", kind: "PipelineGraphic", stages: "paint::tex::vert_main, paint::tex::frag_main, ClippingConstant{.use_clipping = true}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// attribute pos(0), mu mask uv(1); sampler(0) mask_image; push mask_color,
// opacity, mask_invert_stencil, mask_image_premultiplied.
// Frag: alpha from mask (optionally inverted), color = mask_color.
"#;

pub fn mask_fragment(mask: Float4, mask_color: Float3, opacity: f32,
                     invert: bool, premultiplied: bool) -> Float4 {
    let mut a = mask[3];
    if premultiplied && a > 0.0 { a = mask[0].max(mask[1]).max(mask[2]) / a; }
    if invert { a = 1.0 - a; }
    [mask_color[0], mask_color[1], mask_color[2], a * opacity]
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn mask() {
        assert_eq!(mask_fragment([0.0,0.0,0.0,0.5],[1.0,0.0,0.0],0.8,false,false),
                   [1.0,0.0,0.0,0.4]);
        assert_eq!(mask_fragment([0.0;4],[0.0;3],1.0,true,false)[3], 1.0);
    }
}
