//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_wireframe.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Wireframe overlay for mesh/curves/points/gsplats with sharpness stepping and manual depth test.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_wireframe.bsl.hh";
pub const ORIGINAL_LINES: u32 = 342;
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

pub const INCLUDES: &[&str] = &["draw_gsplat_lib.bsl.hh", "draw_model.bsl.hh", "draw_shader_shared.hh", "draw_view.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh", "gpu_shader_utildefines.bsl.hh", "overlay_common.bsl.hh", "select_lib.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Fragment, "frag_mesh"), (ShaderStage::Fragment, "frag_curves"), (ShaderStage::Fragment, "frag_point")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 1, kind: "attribute", name: "float3 nor", access: Access::Read },
    Binding { slot: 2, kind: "attribute", name: "float wd", access: Access::Read },
    Binding { slot: 4, kind: "attribute", name: "float4 pos_rad", access: Access::Read },
    Binding { slot: 0, kind: "sampler", name: "sampler2DDepth depth_tx", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float ndc_offset_factor", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float wire_opacity", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool use_coloring", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool is_transform", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int color_type", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float wire_step_param", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "int pass_type", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool use_point_radius", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool use_gsplat", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "mesh", kind: "PipelineGraphic", stages: "vert_main, frag_mesh, Resources{.pass_type = 0 /*MESH*/, .use_point_radius = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "mesh_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_mesh, Resources{.pass_type = 0 /*MESH*/, .use_point_radius = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "mesh_selectable", kind: "PipelineGraphic", stages: "vert_main, frag_mesh, Resources{.pass_type = 0 /*MESH*/, .use_point_radius = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "mesh_selectable_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_mesh, Resources{.pass_type = 0 /*MESH*/, .use_point_radius = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "curve", kind: "PipelineGraphic", stages: "vert_main, frag_curves, Resources{.pass_type = 1 /*CURVES*/, .use_point_radius = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "curve_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_curves, Resources{.pass_type = 1 /*CURVES*/, .use_point_radius = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "curve_selectable", kind: "PipelineGraphic", stages: "vert_main, frag_curves, Resources{.pass_type = 1 /*CURVES*/, .use_point_radius = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "curve_selectable_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_curves, Resources{.pass_type = 1 /*CURVES*/, .use_point_radius = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "points", kind: "PipelineGraphic", stages: "vert_main, frag_point, Resources{.pass_type = 2 /*POINTS*/, .use_point_radius = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "points_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_point, Resources{.pass_type = 2 /*POINTS*/, .use_point_radius = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "points_selectable", kind: "PipelineGraphic", stages: "vert_main, frag_point, Resources{.pass_type = 2 /*POINTS*/, .use_point_radius = false, .use_gsplat = false}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "points_selectable_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_point, Resources{.pass_type = 2 /*POINTS*/, .use_point_radius = false, .use_gsplat = false}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "points_with_radius", kind: "PipelineGraphic", stages: "vert_main, frag_point, Resources{.pass_type = 2 /*POINTS*/, .use_point_radius = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "points_with_radius_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_point, Resources{.pass_type = 2 /*POINTS*/, .use_point_radius = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "points_with_radius_selectable", kind: "PipelineGraphic", stages: "vert_main, frag_point, Resources{.pass_type = 2 /*POINTS*/, .use_point_radius = true, .use_gsplat = false}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "points_with_radius_selectable_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_point, Resources{.pass_type = 2 /*POINTS*/, .use_point_radius = true, .use_gsplat = false}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "gsplat", kind: "PipelineGraphic", stages: "vert_main, frag_point, Resources{.pass_type = 2 /*POINTS*/, .use_point_radius = false, .use_gsplat = true}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "gsplat_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_point, Resources{.pass_type = 2 /*POINTS*/, .use_point_radius = false, .use_gsplat = true}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "gsplat_selectable", kind: "PipelineGraphic", stages: "vert_main, frag_point, Resources{.pass_type = 2 /*POINTS*/, .use_point_radius = false, .use_gsplat = true}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "gsplat_selectable_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_point, Resources{.pass_type = 2 /*POINTS*/, .use_point_radius = false, .use_gsplat = true}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = true}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// GeomType MESH/CURVES/POINTS, use_point_radius, use_gsplat constants.
// attribute pos/nor/wd, pos_rad(4) for points; sampler(0) depth copy;
// push ndc_offset_factor, wire_opacity, use_coloring, is_transform,
// color_type, wire_step_param (mesh). Edge visible when wd <= step param.
// Facing factor 0 (single color) or 0.5; zero normal = no attribute.
"#;

pub const GEOM_MESH: i32 = 0;
pub const GEOM_CURVES: i32 = 1;
pub const GEOM_POINTS: i32 = 2;
pub fn edge_sharpness_visible(pass_type: i32, wire_data: f32, step_param: f32) -> bool {
    if pass_type == GEOM_MESH { wire_data <= step_param } else { true }
}
/// Facing shade factor: none for single-color shading, else 0.5.
pub fn no_normal_facing(single_color: bool) -> f32 { if single_color { 0.0 } else { 0.5 } }
pub fn has_attribute(normal: Float3) -> bool { normal != [0.0;3] }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn wire() {
        assert!(edge_sharpness_visible(GEOM_MESH,0.5,1.0));
        assert!(!edge_sharpness_visible(GEOM_MESH,2.0,1.0));
        assert!(edge_sharpness_visible(GEOM_CURVES,99.0,0.0));
        assert_eq!(no_normal_facing(true),0.0);
        assert!(!has_attribute([0.0;3]));
    }
}
