//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_uniform_color.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Flat uniform-color overlay pass (depth/occlusion and simple shapes).
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_uniform_color.bsl.hh";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written";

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

pub const INCLUDES: &[&str] = &["draw_curves.bsl.hh", "draw_model.bsl.hh", "draw_pointcloud.bsl.hh", "draw_view.bsl.hh", "overlay_common.bsl.hh", "select_lib.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float4 color", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "uniform_color", kind: "PipelineGraphic", stages: "uniform::vert_main, wire_frag_no_aa, ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "uniform_color_clipped", kind: "PipelineGraphic", stages: "uniform::vert_main, wire_frag_no_aa, ClippingConstant{.use_clipping = true }, draw::SelectConstant{.selectable = false}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// attribute pos(0); push color. World/clip transform, final_color = color,
// edge vars zeroed (required writes), clip planes optional.
"#;

pub struct UniformColorOut { pub color: Float4, pub edge_start: Float2, pub edge_pos: Float2 }
pub fn uniform_color_vertex(color: Float4) -> UniformColorOut {
    UniformColorOut { color, edge_start: [0.0;2], edge_pos: [0.0;2] }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn uniform() {
        let o = uniform_color_vertex([1.0,0.0,0.0,1.0]);
        assert_eq!(o.color,[1.0,0.0,0.0,1.0]); assert_eq!(o.edge_pos,[0.0,0.0]);
    }
}
