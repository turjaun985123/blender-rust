//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_motion_path.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Motion path lines (geometry-emulated thick lines) and keyframe points.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_motion_path.bsl.hh";
pub const ORIGINAL_LINES: u32 = 331;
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

pub const INCLUDES: &[&str] = &["draw_view.bsl.hh", "gpu_shader_attribute_load.bsl.hh", "gpu_shader_index_load.bsl.hh", "gpu_shader_math_matrix_transform.bsl.hh", "gpu_shader_math_vector.bsl.hh", "overlay_common.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Vertex, "vert_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 1, kind: "attribute", name: "int flag", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int2 gpu_attr_0", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int gpu_attr_0_len", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int4 mpath_line_settings", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool selected", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float3 custom_color_pre", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float3 custom_color_post", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int line_thickness", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float4x4 camera_object_persinv", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int4 mpath_point_settings", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool show_key_frames", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "motion_path_line", kind: "PipelineGraphic", stages: "motion_path::line::vert_main, wire_frag_smooth_no_aa, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "motion_path_line_clipped", kind: "PipelineGraphic", stages: "motion_path::line::vert_main, wire_frag_smooth_no_aa, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "motion_path_point", kind: "PipelineGraphic", stages: "motion_path::point::vert_main, point_frag, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "motion_path_point_clipped", kind: "PipelineGraphic", stages: "motion_path::point::vert_main, point_frag, ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// Lines: storage(0) float pos[], push gpu_attr_0/len, mpath_line_settings,
// selected, custom_color_pre/post, line_thickness px, camera persinv.
// Vertex emulates geometry shader: 1 input vertex -> 2 triangles (6 verts)
// thick segment between path samples, color by frame relation to current.
// Points: attribute pos+flag, mpath_point_settings, show_key_frames,
// pre/post colors; point size by keyframe flag.
"#;

pub const INPUT_PRIMITIVE_VERTEX_COUNT: u32 = 1;
pub const OUTPUT_PRIMITIVE_VERTEX_COUNT: u32 = 3;
pub const OUTPUT_PRIMITIVE_COUNT: u32 = 2;
pub const OUTPUT_INVOCATION_COUNT: u32 = 1;
pub const OUTPUT_VERTEX_COUNT_PER_INVOCATION: u32 =
    OUTPUT_PRIMITIVE_COUNT * OUTPUT_PRIMITIVE_VERTEX_COUNT;
pub const OUTPUT_VERTEX_COUNT_PER_INPUT_PRIMITIVE: u32 =
    OUTPUT_VERTEX_COUNT_PER_INVOCATION * OUTPUT_INVOCATION_COUNT;
/// Pre/post/current color pick by signed frame offset.
pub fn path_color(frame_offset: i32, pre: Float3, post: Float3, current: Float3) -> Float3 {
    if frame_offset < 0 { pre } else if frame_offset > 0 { post } else { current }
}
/// Thick-line quad corners around a screen-space segment.
pub fn thick_segment(a: Float2, b: Float2, thickness_px: f32) -> [Float2; 4] {
    let d = [b[0]-a[0], b[1]-a[1]];
    let l = (d[0]*d[0]+d[1]*d[1]).sqrt().max(1e-6);
    let n = [-d[1]/l*thickness_px*0.5, d[0]/l*thickness_px*0.5];
    [[a[0]+n[0],a[1]+n[1]],[a[0]-n[0],a[1]-n[1]],[b[0]+n[0],b[1]+n[1]],[b[0]-n[0],b[1]-n[1]]]
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn motion() {
        assert_eq!(OUTPUT_VERTEX_COUNT_PER_INPUT_PRIMITIVE, 6);
        assert_eq!(path_color(-1,[1.0,0.0,0.0],[0.0;3],[0.0;3]), [1.0,0.0,0.0]);
        let q = thick_segment([0.0,0.0],[10.0,0.0],2.0);
        assert_eq!(q[0], [0.0,1.0]); assert_eq!(q[3], [10.0,-1.0]);
    }
}
