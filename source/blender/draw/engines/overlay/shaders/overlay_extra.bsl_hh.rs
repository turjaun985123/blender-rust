//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_extra.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Overlay 'extra' gizmos: lights, cameras, empties, ground lines, loose points, lattice, instanced via storage buffer.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_extra.bsl.hh";
pub const ORIGINAL_LINES: u32 = 656;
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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "gpu_shader_utildefines.bsl.hh", "overlay_common.bsl.hh", "select_lib.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Vertex, "vert_ground_line"), (ShaderStage::Vertex, "wire_main"), (ShaderStage::Vertex, "loose_point_vert"), (ShaderStage::Fragment, "loose_point_frag"), (ShaderStage::Vertex, "point_outline_main"), (ShaderStage::Vertex, "lattice_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 1, kind: "attribute", name: "int vclass", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int colorid", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "overlay_extra", kind: "PipelineGraphic", stages: "overlay::extra::vert_main, overlay::wire_frag, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_extra_clipped", kind: "PipelineGraphic", stages: "overlay::extra::vert_main, overlay::wire_frag, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_extra_selectable", kind: "PipelineGraphic", stages: "overlay::extra::vert_main, overlay::wire_frag, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "overlay_extra_selectable_clipped", kind: "PipelineGraphic", stages: "overlay::extra::vert_main, overlay::wire_frag, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "overlay_extra_groundline", kind: "PipelineGraphic", stages: "overlay::extra::vert_ground_line, overlay::wire_frag, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_extra_groundline_clipped", kind: "PipelineGraphic", stages: "overlay::extra::vert_ground_line, overlay::wire_frag, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_extra_groundline_selectable", kind: "PipelineGraphic", stages: "overlay::extra::vert_ground_line, overlay::wire_frag, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "overlay_extra_groundline_selectable_clipped", kind: "PipelineGraphic", stages: "overlay::extra::vert_ground_line, overlay::wire_frag, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "overlay_extra_spot_cone", kind: "PipelineGraphic", stages: "overlay::extra::vert_main, overlay::wire_frag_no_aa, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_extra_spot_cone_clipped", kind: "PipelineGraphic", stages: "overlay::extra::vert_main, overlay::wire_frag_no_aa, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_extra_wire", kind: "PipelineGraphic", stages: "overlay::extra::wire_main, overlay::wire_frag_stipple, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_extra_wire_clipped", kind: "PipelineGraphic", stages: "overlay::extra::wire_main, overlay::wire_frag_stipple, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_extra_wire_selectable", kind: "PipelineGraphic", stages: "overlay::extra::wire_main, overlay::wire_frag_stipple, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "overlay_extra_wire_selectable_clipped", kind: "PipelineGraphic", stages: "overlay::extra::wire_main, overlay::wire_frag_stipple, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "overlay_extra_point", kind: "PipelineGraphic", stages: "overlay::extra::loose_point_vert, overlay::extra::loose_point_frag, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_extra_point_clipped", kind: "PipelineGraphic", stages: "overlay::extra::loose_point_vert, overlay::extra::loose_point_frag, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_extra_point_selectable", kind: "PipelineGraphic", stages: "overlay::extra::loose_point_vert, overlay::extra::loose_point_frag, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "overlay_extra_point_selectable_clipped", kind: "PipelineGraphic", stages: "overlay::extra::loose_point_vert, overlay::extra::loose_point_frag, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "overlay_extra_point_outline", kind: "PipelineGraphic", stages: "overlay::extra::point_outline_main, overlay::point_with_outline_frag, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_extra_point_outline_clipped", kind: "PipelineGraphic", stages: "overlay::extra::point_outline_main, overlay::point_with_outline_frag, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_extra_point_outline_selectable", kind: "PipelineGraphic", stages: "overlay::extra::point_outline_main, overlay::point_with_outline_frag, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "overlay_extra_point_outline_selectable_clipped", kind: "PipelineGraphic", stages: "overlay::extra::point_outline_main, overlay::point_with_outline_frag, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "overlay_lattice", kind: "PipelineGraphic", stages: "overlay::extra::lattice_main, overlay::wire_frag, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_lattice_clipped", kind: "PipelineGraphic", stages: "overlay::extra::lattice_main, overlay::wire_frag, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_lattice_selectable", kind: "PipelineGraphic", stages: "overlay::extra::lattice_main, overlay::wire_frag, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = true}" },
    PipelineDef { name: "overlay_lattice_selectable_clipped", kind: "PipelineGraphic", stages: "overlay::extra::lattice_main, overlay::wire_frag, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = true}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// vertex: attribute vec3 pos (0), int vclass (1); storage(0) ExtraInstanceData data_buf[]
// Packed instance data hides in matrix 4th column + color alpha.
// vclass selects transform rule: area-light scale xy, spot cone
// (sin=sqrt(1-cos^2), optional blend scale), light distance axis offset,
// camera frame (center+corner*xy)*|z|, camera distance colors, empty
// scale/size/axes coloring, speaker cone (32 segments, incr 2*pi/32).
// vert_ground_line: storage(0) vec4 lines, stipple via edge vars.
// wire_main: storage(0) VertexData, push int colorid, stipple wire frag.
// loose_point_vert/frag: point sprite disc, selectable id output.
// point_outline_main: expanded point outline ring. lattice_main: lattice pts.
"#;

pub const SPEAKER_SEGMENTS: u32 = 32;
pub const INCR_ANGLE: f32 = 2.0 * 3.1415 / 32.0;
/// Spot-cone ring position from packed cosine (blend scales sine).
pub fn spot_shape(pos: Float3, cosine: f32, blend: Option<f32>) -> Float3 {
    let mut sine = (1.0 - cosine * cosine).max(0.0).sqrt();
    if let Some(b) = blend { sine *= b; }
    [pos[0] * sine, pos[1] * sine, -cosine]
}
pub fn area_shape(pos: Float3, size: Float2) -> Float3 { [pos[0]*size[0], pos[1]*size[1], pos[2]] }
/// Camera frame: xy scaled by |z| after center/corner mapping.
pub fn camera_frame(pos: Float3, center: Float2, corner: Float2, dist: f32, volume: bool, col_b: f32, col_a: f32) -> Float3 {
    let z = if volume { col_b + (col_a - col_b) * pos[2] }
            else if dist > 0.0 { -dist.abs() } else { pos[2] * -dist.abs() };
    [(center[0] + corner[0]*pos[0]) * z.abs(), (center[1] + corner[1]*pos[1]) * z.abs(), z]
}
/// Distance-line endpoint colors: 0 mist, 1 mist active, 2 clip, 3 clip active.
pub fn camera_distance_color(class: i32) -> Option<Float4> {
    Some(match class { 0=>[0.5,0.5,0.5,1.0], 1=>[1.0,1.0,1.0,1.0],
                       2=>[0.5,0.5,0.25,1.0], 3=>[1.0,1.0,0.5,1.0], _=>return None })
}
/// Speaker cone vertex angle for segment index.
pub fn speaker_angle(i: u32) -> f32 { i as f32 * INCR_ANGLE }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn shapes() {
        assert_eq!(spot_shape([1.0,0.0,0.0], 0.0, None), [1.0,0.0,0.0]);
        assert_eq!(area_shape([2.0,3.0,1.0],[0.5,2.0]), [1.0,6.0,1.0]);
        assert_eq!(camera_frame([1.0,1.0,0.0],[0.0,0.0],[0.5,0.5],2.0,false,0.0,0.0), [1.0,1.0,-2.0]);
        assert_eq!(camera_distance_color(3), Some([1.0,1.0,0.5,1.0]));
        assert!((speaker_angle(32) - 2.0*3.1415).abs() < 1e-5);
    }
}
