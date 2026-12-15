//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_xray_fade.bsl.hh` (write-only conversion, commit 7d892b4e).
//! X-ray fade fullscreen pass comparing scene/xray/in-front depths.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_xray_fade.bsl.hh";
pub const ORIGINAL_LINES: u32 = 98;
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

pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh", "gpu_shader_fullscreen.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert_main"), (ShaderStage::Fragment, "frag_main")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "sampler", name: "sampler2DDepth depth_tx", access: Access::Read },
    Binding { slot: 1, kind: "sampler", name: "sampler2DDepth depth_in_front_tx", access: Access::Read },
    Binding { slot: 2, kind: "sampler", name: "sampler2DDepth xray_depth_tx", access: Access::Read },
    Binding { slot: 3, kind: "sampler", name: "sampler2DDepth xray_depth_in_front_tx", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float opacity", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "pipeline", kind: "PipelineGraphic", stages: "vert_main, frag_main" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// sampler 0 depth, 1 depth_in_front, 2 xray_depth, 3 xray_depth_in_front;
// push opacity. If in-front xray exists: fade where depth < xray_depth
// else discard. Else merge in-front depth to 0, same comparison.
"#;

/// Returns Some(opacity) to fade, None to discard.
pub fn xray_fade(depth: f32, depth_in_front: f32, xray_depth: f32,
                 xray_depth_in_front: f32, opacity: f32) -> Option<f32> {
    if xray_depth_in_front != 1.0 {
        return if depth_in_front < xray_depth_in_front { Some(opacity) } else { None };
    }
    let d = if depth_in_front != 1.0 { 0.0 } else { depth };
    if d < xray_depth { Some(opacity) } else { None }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn fade() {
        assert_eq!(xray_fade(0.5,1.0,0.8,1.0,0.3), Some(0.3));
        assert_eq!(xray_fade(0.9,1.0,0.8,1.0,0.3), None);
        assert_eq!(xray_fade(0.9,0.4,0.8,1.0,0.3), Some(0.3));
        assert_eq!(xray_fade(0.5,0.9,0.8,0.7,0.3), None);
    }
}
