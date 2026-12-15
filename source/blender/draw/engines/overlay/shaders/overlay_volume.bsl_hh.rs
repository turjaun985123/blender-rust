//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_volume.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Volume gridlines (flags/range) and velocity streamline overlays.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_volume.bsl.hh";
pub const ORIGINAL_LINES: u32 = 631;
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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "gpu_shader_math_matrix_construct.bsl.hh", "gpu_shader_math_safe.bsl.hh", "gpu_shader_math_vector_compare.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh", "overlay_common.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert"), (ShaderStage::Vertex, "vert")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "sampler", name: "usampler3D flag_tx", access: Access::Read },
    Binding { slot: 1, kind: "sampler", name: "sampler3D field_tx", access: Access::Read },
    Binding { slot: 0, kind: "sampler", name: "sampler3D velocity_x", access: Access::Read },
    Binding { slot: 1, kind: "sampler", name: "sampler3D velocity_y", access: Access::Read },
    Binding { slot: 2, kind: "sampler", name: "sampler3D velocity_z", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float slice_position", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int slice_axis", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int3 volume_size", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float3 cell_size", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float3 domain_origin_offset", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int3 adaptive_cell_offset", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int in_select_id", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float lower_bound", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float upper_bound", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float4 range_color", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int cell_filter", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float display_size", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool scale_with_magnitude", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool is_cell_centered", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool draw_macx", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool draw_macy", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool draw_macz", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool show_flags", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool show_range", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool use_needle", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool use_mac", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "gridlines_flat", kind: "PipelineGraphic", stages: "gridlines::vert, wire_frag, gridlines::Resources{ .show_flags = false, .show_range = false, }, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "gridlines_flat_clipped", kind: "PipelineGraphic", stages: "gridlines::vert, wire_frag, gridlines::Resources{ .show_flags = false, .show_range = false, }, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "gridlines_flat_selectable", kind: "PipelineGraphic", stages: "gridlines::vert, wire_frag, gridlines::Resources{ .show_flags = false, .show_range = false, }, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "gridlines_flat_selectable_clipped", kind: "PipelineGraphic", stages: "gridlines::vert, wire_frag, gridlines::Resources{ .show_flags = false, .show_range = false, }, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "gridlines_flags", kind: "PipelineGraphic", stages: "gridlines::vert, wire_frag, gridlines::Resources{ .show_flags = true, .show_range = false, }, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "gridlines_flags_clipped", kind: "PipelineGraphic", stages: "gridlines::vert, wire_frag, gridlines::Resources{ .show_flags = true, .show_range = false, }, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "gridlines_flags_selectable", kind: "PipelineGraphic", stages: "gridlines::vert, wire_frag, gridlines::Resources{ .show_flags = true, .show_range = false, }, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "gridlines_flags_selectable_clipped", kind: "PipelineGraphic", stages: "gridlines::vert, wire_frag, gridlines::Resources{ .show_flags = true, .show_range = false, }, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "gridlines_range", kind: "PipelineGraphic", stages: "gridlines::vert, wire_frag, gridlines::Resources{ .show_flags = false, .show_range = true, }, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "gridlines_range_clipped", kind: "PipelineGraphic", stages: "gridlines::vert, wire_frag, gridlines::Resources{ .show_flags = false, .show_range = true, }, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "gridlines_range_selectable", kind: "PipelineGraphic", stages: "gridlines::vert, wire_frag, gridlines::Resources{ .show_flags = false, .show_range = true, }, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "gridlines_range_selectable_clipped", kind: "PipelineGraphic", stages: "gridlines::vert, wire_frag, gridlines::Resources{ .show_flags = false, .show_range = true, }, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "velocity_streamline", kind: "PipelineGraphic", stages: "velocity::vert, wire_frag_smooth, velocity::Resources{ .use_needle = false, .use_mac = false, }, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "velocity_streamline_clipped", kind: "PipelineGraphic", stages: "velocity::vert, wire_frag_smooth, velocity::Resources{ .use_needle = false, .use_mac = false, }, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "velocity_streamline_selectable", kind: "PipelineGraphic", stages: "velocity::vert, wire_frag_smooth, velocity::Resources{ .use_needle = false, .use_mac = false, }, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "velocity_streamline_selectable_clipped", kind: "PipelineGraphic", stages: "velocity::vert, wire_frag_smooth, velocity::Resources{ .use_needle = false, .use_mac = false, }, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "velocity_mac", kind: "PipelineGraphic", stages: "velocity::vert, wire_frag_smooth, velocity::Resources{ .use_needle = false, .use_mac = true, }, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "velocity_mac_clipped", kind: "PipelineGraphic", stages: "velocity::vert, wire_frag_smooth, velocity::Resources{ .use_needle = false, .use_mac = true, }, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "velocity_mac_selectable", kind: "PipelineGraphic", stages: "velocity::vert, wire_frag_smooth, velocity::Resources{ .use_needle = false, .use_mac = true, }, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "velocity_mac_selectable_clipped", kind: "PipelineGraphic", stages: "velocity::vert, wire_frag_smooth, velocity::Resources{ .use_needle = false, .use_mac = true, }, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "velocity_needle", kind: "PipelineGraphic", stages: "velocity::vert, wire_frag_smooth, velocity::Resources{ .use_needle = true, .use_mac = false, }, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "velocity_needle_clipped", kind: "PipelineGraphic", stages: "velocity::vert, wire_frag_smooth, velocity::Resources{ .use_needle = true, .use_mac = false, }, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "velocity_needle_selectable", kind: "PipelineGraphic", stages: "velocity::vert, wire_frag_smooth, velocity::Resources{ .use_needle = true, .use_mac = false, }, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "velocity_needle_selectable_clipped", kind: "PipelineGraphic", stages: "velocity::vert, wire_frag_smooth, velocity::Resources{ .use_needle = true, .use_mac = false, }, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// Gridlines: push slice pos/axis, volume_size, cell_size, domain offset,
// adaptive offset, select id; optional range bounds/color/filter,
// sampler(0) usampler3D flags, sampler(1) field. Vertex generates cell
// edges, flag_to_color / range test per cell.
// Velocity: sampler 0/1/2 velocity xyz (MAC or centered), display_size,
// scale_with_magnitude, slice; 6 verts per vector (tail/head per axis),
// weight_to_color by magnitude. 24 pipeline variants total.
"#;

/// Range filter test for gridline cells.
pub fn in_range(value: f32, lower: f32, upper: f32) -> bool {
    value >= lower && value <= upper
}
/// Velocity segment endpoint: tail/head along one axis (cases 0..5).
pub fn velocity_endpoint(case: u32, center: Float3, vector: Float3, size: f32) -> Float3 {
    let axis = (case / 2) as usize;
    let head = case % 2 == 1;
    let mut p = center;
    if head { p[axis] += vector[axis] * size; }
    p
}
pub fn vector_magnitude(v: Float3) -> f32 { (v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt() }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn volume() {
        assert!(in_range(0.5,0.0,1.0)); assert!(!in_range(2.0,0.0,1.0));
        assert_eq!(velocity_endpoint(1,[0.0;3],[2.0,0.0,0.0],0.5), [1.0,0.0,0.0]);
        assert_eq!(velocity_endpoint(4,[1.0,1.0,1.0],[0.0,0.0,9.0],1.0), [1.0,1.0,1.0]);
        assert_eq!(vector_magnitude([3.0,4.0,0.0]), 5.0);
    }
}
