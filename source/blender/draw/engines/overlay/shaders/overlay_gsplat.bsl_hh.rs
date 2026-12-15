//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_gsplat.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Gaussian splat overlay variants: viewer attribute, edit points, depth-only, outline prepass.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_gsplat.bsl.hh";
pub const ORIGINAL_LINES: u32 = 407;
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

pub const INCLUDES: &[&str] = &["draw_view_infos.hh", "gpu_shader_math_base.bsl.hh", "gpu_shader_math_constants.bsl.hh", "gpu_shader_math_vector.bsl.hh", "gpu_shader_utildefines.bsl.hh", "draw_gsplat_lib.bsl.hh", "draw_model.bsl.hh", "draw_pointcloud.bsl.hh", "draw_view.bsl.hh", "select_lib.bsl.hh", "overlay_common.bsl.hh", "overlay_shader_shared.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert"), (ShaderStage::Fragment, "frag"), (ShaderStage::Vertex, "vert"), (ShaderStage::Fragment, "frag"), (ShaderStage::Vertex, "vert"), (ShaderStage::Fragment, "frag"), (ShaderStage::Vertex, "vert"), (ShaderStage::Fragment, "frag")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: -3, kind: "uniform", name: "UniformData uniform_buf (slot OVERLAY_GLOBALS_SLOT)", access: Access::Read },
    Binding { slot: 3, kind: "sampler", name: "samplerBuffer attribute_tx", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float opacity", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool is_transform", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool selectable", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "viewer_attribute_gsplat", kind: "PipelineGraphic", stages: "viewer_attribute::gsplat::vert, viewer_attribute::gsplat::frag, ClippingConstant{.use_clipping = false}, PipelineResources{.selectable = false}" },
    PipelineDef { name: "viewer_attribute_gsplat_clipped", kind: "PipelineGraphic", stages: "viewer_attribute::gsplat::vert, viewer_attribute::gsplat::frag, ClippingConstant{.use_clipping = true}, PipelineResources{.selectable = false}" },
    PipelineDef { name: "edit_gsplat", kind: "PipelineGraphic", stages: "edit_vert::vert, edit_vert::frag, ClippingConstant{.use_clipping = false}, PipelineResources{.selectable = false}" },
    PipelineDef { name: "edit_gsplat_clipped", kind: "PipelineGraphic", stages: "edit_vert::vert, edit_vert::frag, ClippingConstant{.use_clipping = true}, PipelineResources{.selectable = false}" },
    PipelineDef { name: "depth_gsplat", kind: "PipelineGraphic", stages: "depth_only::vert, depth_only::frag, ClippingConstant{.use_clipping = false}, PipelineResources{.selectable = false}" },
    PipelineDef { name: "depth_gsplat_selectable", kind: "PipelineGraphic", stages: "depth_only::vert, depth_only::frag, ClippingConstant{.use_clipping = false}, PipelineResources{.selectable = true}" },
    PipelineDef { name: "depth_gsplat_clipped", kind: "PipelineGraphic", stages: "depth_only::vert, depth_only::frag, ClippingConstant{.use_clipping = true}, PipelineResources{.selectable = false}" },
    PipelineDef { name: "depth_gsplat_selectable_clipped", kind: "PipelineGraphic", stages: "depth_only::vert, depth_only::frag, ClippingConstant{.use_clipping = true}, PipelineResources{.selectable = true}" },
    PipelineDef { name: "outline_prepass_gsplat", kind: "PipelineGraphic", stages: "outline_prepass::vert, outline_prepass::frag, ClippingConstant{.use_clipping = false}, PipelineResources{.selectable = false}" },
    PipelineDef { name: "outline_prepass_gsplat_selectable", kind: "PipelineGraphic", stages: "outline_prepass::vert, outline_prepass::frag, ClippingConstant{.use_clipping = false}, PipelineResources{.selectable = true}" },
    PipelineDef { name: "outline_prepass_gsplat_clipped", kind: "PipelineGraphic", stages: "outline_prepass::vert, outline_prepass::frag, ClippingConstant{.use_clipping = true}, PipelineResources{.selectable = false}" },
    PipelineDef { name: "outline_prepass_gsplat_selectable_clipped", kind: "PipelineGraphic", stages: "outline_prepass::vert, outline_prepass::frag, ClippingConstant{.use_clipping = true}, PipelineResources{.selectable = true}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// Four namespaces share splat quad expansion: corner offset rotated by
// covariance axes, gaussian falloff in fragment; edit variant discards
// beyond dist_threshold 0.25 (point-coord radius); depth variant writes
// depth + select id; outline variant writes outline color id.
// sampler(3) attribute buffer (viewer), uniform globals, push opacity.
"#;

pub const DIST_THRESHOLD: f32 = 0.25;
/// Edit-mode splat fragment keep test on point coordinates.
pub fn edit_keep(point_coord: Float2) -> bool {
    let d = [point_coord[0]-0.5, point_coord[1]-0.5];
    d[0]*d[0] + d[1]*d[1] <= DIST_THRESHOLD
}
/// Gaussian alpha falloff over normalized splat uv.
pub fn gaussian_alpha(uv: Float2, alpha: f32) -> f32 {
    alpha * (-(uv[0]*uv[0] + uv[1]*uv[1])).exp()
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn splat() {
        assert!(edit_keep([0.5,0.5])); assert!(!edit_keep([0.0,0.0]));
        assert_eq!(gaussian_alpha([0.0,0.0],0.8), 0.8);
        assert!(gaussian_alpha([1.0,0.0],1.0) < 0.37);
    }
}
