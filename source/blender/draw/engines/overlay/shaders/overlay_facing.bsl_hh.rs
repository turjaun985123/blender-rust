//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_facing.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Face orientation overlay: front/back face theme colors, depth-equal.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_facing.bsl.hh";
pub const ORIGINAL_LINES: u32 = 66;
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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "gpu_shader_compat.hh", "overlay_common.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Fragment, "frag_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "overlay_facing", kind: "PipelineGraphic", stages: "overlay::facing::vert_main, overlay::facing::frag_main, overlay::ClippingConstant{.use_clipping = false}, draw::SelectConstant{.selectable = false}" },
    PipelineDef { name: "overlay_facing_clipped", kind: "PipelineGraphic", stages: "overlay::facing::vert_main, overlay::facing::frag_main, overlay::ClippingConstant{.use_clipping = true}, draw::SelectConstant{.selectable = false}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// vertex: attribute vec3 pos; world = model*pos; clip = view*world; clip planes.
// fragment: color = gl_FrontFacing ? theme.face_front : theme.face_back;
// premultiply rgb by alpha (no framebuffer blending).
"#;

pub fn facing_color(front: bool, face_front: Float4, face_back: Float4) -> Float4 {
    let c = if front { face_front } else { face_back };
    [c[0]*c[3], c[1]*c[3], c[2]*c[3], c[3]]
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn premultiply() {
        assert_eq!(facing_color(true,[1.0,0.5,0.0,0.5],[0.0;4]), [0.5,0.25,0.0,0.5]);
        assert_eq!(facing_color(false,[1.0;4],[0.2,0.4,0.6,1.0]), [0.2,0.4,0.6,1.0]);
    }
}
