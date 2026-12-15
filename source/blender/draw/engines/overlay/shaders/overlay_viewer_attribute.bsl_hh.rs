//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_viewer_attribute.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Viewer-node attribute overlay for mesh/curves/pointcloud.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_viewer_attribute.bsl.hh";
pub const ORIGINAL_LINES: u32 = 127;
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

pub const INCLUDES: &[&str] = &["draw_curves.bsl.hh", "draw_pointcloud.bsl.hh", "draw_view.bsl.hh", "overlay_common.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 1, kind: "attribute", name: "float4 attribute_value", access: Access::Read },
    Binding { slot: 2, kind: "sampler", name: "samplerBuffer color_tx", access: Access::Read },
    Binding { slot: 3, kind: "sampler", name: "samplerBuffer attribute_tx", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float opacity", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool is_point_domain", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "int object_type", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "mesh", kind: "PipelineGraphic", stages: "vert_main, wire_frag_smooth_no_aa, Resources{.object_type = MESH}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "mesh_clipped", kind: "PipelineGraphic", stages: "vert_main, wire_frag_smooth_no_aa, Resources{.object_type = MESH}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "pointcloud", kind: "PipelineGraphic", stages: "vert_main, wire_frag_smooth_no_aa, Resources{.object_type = POINTCLOUD}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "pointcloud_clipped", kind: "PipelineGraphic", stages: "vert_main, wire_frag_smooth_no_aa, Resources{.object_type = POINTCLOUD}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "curves", kind: "PipelineGraphic", stages: "vert_main, wire_frag_smooth_no_aa, Resources{.object_type = CURVES}, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "curves_clipped", kind: "PipelineGraphic", stages: "vert_main, wire_frag_smooth_no_aa, Resources{.object_type = CURVES}, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// GeometryType MESH=0 CURVES=1 POINTCLOUD=2 (compilation constant).
// Mesh: attribute pos+attribute_value. Curves: sampler(2) color buffer,
// is_point_domain. Pointcloud: sampler(3) attribute buffer.
// push opacity; smooth wire fragment, selectable custom id support.
"#;

pub const GEOMETRY_MESH: i32 = 0;
pub const GEOMETRY_CURVES: i32 = 1;
pub const GEOMETRY_POINTCLOUD: i32 = 2;
pub fn viewer_color(attribute: Float4, opacity: f32) -> Float4 {
    [attribute[0], attribute[1], attribute[2], attribute[3]*opacity]
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn viewer() {
        assert_eq!(viewer_color([1.0,0.5,0.0,0.8],0.5), [1.0,0.5,0.0,0.4]);
        assert_eq!([GEOMETRY_MESH,GEOMETRY_CURVES,GEOMETRY_POINTCLOUD],[0,1,2]);
    }
}
