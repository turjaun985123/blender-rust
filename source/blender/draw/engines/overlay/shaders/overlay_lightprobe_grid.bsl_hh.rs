//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_lightprobe_grid.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Light-probe grid points overlay, depth-tested against scene depth.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_lightprobe_grid.bsl.hh";
pub const ORIGINAL_LINES: u32 = 121;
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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "overlay_common.bsl.hh", "select_lib.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "grid_points_vert")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "sampler", name: "sampler2DDepth depth_buffer", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float4x4 grid_model_matrix", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool is_transform", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "overlay_extra_grid", kind: "PipelineGraphic", stages: "overlay::lightprobe::grid_points_vert, overlay::point_frag, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_extra_grid_clipped", kind: "PipelineGraphic", stages: "overlay::lightprobe::grid_points_vert, overlay::point_frag, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_extra_grid_selectable", kind: "PipelineGraphic", stages: "overlay::lightprobe::grid_points_vert, overlay::point_frag, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "overlay_extra_grid_selectable_clipped", kind: "PipelineGraphic", stages: "overlay::lightprobe::grid_points_vert, overlay::point_frag, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// sampler(0) depth_buffer; push grid_model_matrix, is_transform, Param block.
// Vertex generates grid point positions from vertex id, colors by validity,
// shrinks/occludes points behind scene depth; point_frag draws discs.
"#;

/// Grid point coordinate from linear id over a 3D lattice.
pub fn grid_coord(id: u32, dims: [u32;3]) -> [u32;3] {
    [id % dims[0], (id / dims[0]) % dims[1], id / (dims[0]*dims[1])]
}
pub fn grid_count(dims: [u32;3]) -> u32 { dims[0]*dims[1]*dims[2] }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn lattice() {
        assert_eq!(grid_coord(13,[4,3,2]), [1,0,1]);
        assert_eq!(grid_count([4,3,2]), 24);
    }
}
