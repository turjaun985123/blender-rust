// Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_paint_weight.bsl.hh` (write-only conversion, commit 7d892b4e).
// Weight paint overlay: color ramp, alert color, contour grid lines.
// Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_paint_weight.bsl.hh";
pub const ORIGINAL_LINES: u32 = 198;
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
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Fragment, "frag_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 1, kind: "attribute", name: "float3 nor", access: Access::Read },
    Binding { slot: 2, kind: "attribute", name: "float weight", access: Access::Read },
    Binding { slot: 0, kind: "sampler", name: "sampler1D color_ramp", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float opacity", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool draw_contours", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool shadeless", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "paint_weight", kind: "PipelineGraphic", stages: "paint::weight::vert_main, paint::weight::frag_main, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "paint_weight_clipped", kind: "PipelineGraphic", stages: "paint::weight::vert_main, paint::weight::frag_main, ClippingConstant{.use_clipping = true}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// attribute pos(0) nor(1) weight(2, negative = alert); sampler(0) color_ramp;
// push opacity, draw_contours, shadeless.
// Vertex splits weight/alert, color_fac = |dot(N,L)|*0.9+0.1 unless shadeless.
// Frag: ramp lookup, missing-data alert color, contour grids at 10/100/1000
// steps (widths 5/3.5/2.5px, weights 1/0.6/0.25), min width 1.3 fade 2.3 hi_bias 2.
"#;

pub const MIN_WIDTH_PX: f32 = 1.3;
pub const FADE_WIDTH_PX: f32 = 2.3;
pub const HI_BIAS: f32 = 2.0;
pub fn split_weight(weight: f32) -> (f32, f32) { (weight.max(0.0), (-weight).max(0.0)) }
pub fn color_fac(dot_nl: f32, shadeless: bool) -> f32 {
    if shadeless { 1.0 } else { dot_nl.abs() * 0.9 + 0.1 }
}
pub fn apply_color_fac(color: Float4, fac: f32) -> Float4 {
    [color[0].max(0.005)*fac, color[1].max(0.005)*fac, color[2].max(0.005)*fac, color[3]]
}
/// Contour grid layer weights for 10/100/1000 step grids.
pub const CONTOUR_LAYERS: [(f32, f32, f32); 3] =
    [(10.0, 5.0, 1.0), (100.0, 3.5, 0.6), (1000.0, 2.5, 0.25)];
#[cfg(test)]
mod tests { use super::*;
    #[test] fn weight() {
        assert_eq!(split_weight(-0.3), (0.0, 0.3));
        assert_eq!(color_fac(0.0,false), 0.1);
        assert_eq!(color_fac(0.0,true), 1.0);
        // Upstream: max(float3(0.005f), color.rgb) * color_fac, so the
        // 0.005 floor applies to every channel, blue included.
        assert_eq!(apply_color_fac([0.0,1.0,0.0,1.0],0.5), [0.0025,0.5,0.0025,1.0]);
    }
}
