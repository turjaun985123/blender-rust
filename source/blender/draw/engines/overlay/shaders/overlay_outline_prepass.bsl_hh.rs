// Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_outline_prepass.bsl.hh` (write-only conversion, commit 7d892b4e).
// Outline prepass: writes object outline id + depth for mesh/curves/pointcloud/gpencil/wire.
// Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_outline_prepass.bsl.hh";
pub const ORIGINAL_LINES: u32 = 460;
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

pub const INCLUDES: &[&str] = &["draw_curves.bsl.hh", "draw_grease_pencil.bsl.hh", "draw_model.bsl.hh", "draw_pointcloud.bsl.hh", "draw_view.bsl.hh", "gpu_shader_attribute_load.bsl.hh", "gpu_shader_index_load.bsl.hh", "gpu_shader_utildefines.bsl.hh", "overlay_common.bsl.hh", "overlay_shader_shared.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Fragment, "frag_main"), (ShaderStage::Vertex, "vert_main"), (ShaderStage::Fragment, "frag_main"), (ShaderStage::Vertex, "vert_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 0, kind: "storage", name: "const float", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool is_transform", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool gp_stroke_order3d", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float4 gp_depth_plane", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int2 gpu_attr_0", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "int object_type", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "prepass_mesh", kind: "PipelineGraphic", stages: "vert_main, frag_main, ClippingConstant{.use_clipping = false}, Prepass{.object_type = 0 /*PrepassType::MESH */}" },
    PipelineDef { name: "prepass_curves", kind: "PipelineGraphic", stages: "vert_main, frag_main, ClippingConstant{.use_clipping = false}, Prepass{.object_type = 1 /*PrepassType::CURVES */}" },
    PipelineDef { name: "prepass_pointcloud", kind: "PipelineGraphic", stages: "vert_main, frag_main, ClippingConstant{.use_clipping = false}, Prepass{.object_type = 2 /*PrepassType::POINTCLOUD */}" },
    PipelineDef { name: "prepass_mesh_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_main, ClippingConstant{.use_clipping = true}, Prepass{.object_type = 0 /*PrepassType::MESH */}" },
    PipelineDef { name: "prepass_curves_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_main, ClippingConstant{.use_clipping = true}, Prepass{.object_type = 1 /*PrepassType::CURVES */}" },
    PipelineDef { name: "prepass_pointcloud_clipped", kind: "PipelineGraphic", stages: "vert_main, frag_main, ClippingConstant{.use_clipping = true}, Prepass{.object_type = 2 /*PrepassType::POINTCLOUD */}" },
    PipelineDef { name: "prepass_gpencil", kind: "PipelineGraphic", stages: "gpencil::vert_main, gpencil::frag_main, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "prepass_gpencil_clipped", kind: "PipelineGraphic", stages: "gpencil::vert_main, gpencil::frag_main, ClippingConstant{.use_clipping = true}" },
    PipelineDef { name: "prepass_wire", kind: "PipelineGraphic", stages: "wire::vert_main, frag_main, ClippingConstant{.use_clipping = false}" },
    PipelineDef { name: "prepass_wire_clipped", kind: "PipelineGraphic", stages: "wire::vert_main, frag_main, ClippingConstant{.use_clipping = true}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// PrepassType MESH=0 CURVES=1 POINTCLOUD=2; push is_transform.
// Vertex: min point width 1.25px expanded in world space for points/curves;
// frag writes outline_colorid (object flag -> id) and depth.
// Gpencil variant: stroke order 3d + depth plane. Wire variant: storage(0)
// positions, geometry-emulated segments (4 in -> 2 prims).
"#;

pub const PREPASS_MESH: i32 = 0;
pub const PREPASS_CURVES: i32 = 1;
pub const PREPASS_POINTCLOUD: i32 = 2;
pub const MIN_WIDTH_PX: f32 = 1.25;
pub const WIRE_INPUT_PRIMITIVE_VERTEX_COUNT: u32 = 4;
pub const WIRE_OUTPUT_PRIMITIVE_VERTEX_COUNT: u32 = 2;
pub const WIRE_OUTPUT_PRIMITIVE_COUNT: u32 = 1;
/// Outline id stored per object: resource id + 1 (0 = background).
pub fn outline_object_id(resource_id: u32) -> u32 { resource_id + 1 }
/// Minimum world-space width so a point covers MIN_WIDTH_PX pixels:
/// homogenous w times pixel size factor.
pub fn min_width_world(homogenous_w: f32, pixel_size: f32) -> f32 {
    homogenous_w * MIN_WIDTH_PX * pixel_size
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn prepass() {
        assert_eq!(outline_object_id(0), 1);
        // Upstream: w * 1.25f * pixel factor. Binary-exact factor 1/128:
        // in f32, 2.0 * 1.25 * 0.01 = 0.024999999 != 0.025.
        assert_eq!(min_width_world(2.0, 0.0078125), 0.01953125);
        assert_eq!([PREPASS_MESH,PREPASS_CURVES,PREPASS_POINTCLOUD], [0,1,2]);
    }
}
