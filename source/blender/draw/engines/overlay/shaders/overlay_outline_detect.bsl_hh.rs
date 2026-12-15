//! Rust equivalent of upstream `source/blender/draw/engines/overlay/shaders/overlay_outline_detect.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Object outline detection from outline-id/depth buffers with AA line reconstruction.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/overlay/shaders/overlay_outline_detect.bsl.hh";
pub const ORIGINAL_LINES: u32 = 371;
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

pub const INCLUDES: &[&str] = &["gpu_shader_fullscreen.bsl.hh", "overlay_common.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "detect_vert"), (ShaderStage::Fragment, "detect_frag")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "sampler", name: "usampler2D outline_id_tx", access: Access::Read },
    Binding { slot: 1, kind: "sampler", name: "sampler2DDepth outline_depth_tx", access: Access::Read },
    Binding { slot: 2, kind: "sampler", name: "sampler2DDepth scene_depth_tx", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float alpha_occlu", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool is_xray_wires", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool do_anti_aliasing", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool do_thick_outlines", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "detect", kind: "PipelineGraphic", stages: "overlay::outline::detect_vert, overlay::outline::detect_frag" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// push alpha_occlu, is_xray_wires, do_anti_aliasing, do_thick_outlines;
// sampler(0) usampler2D outline_id, (1) outline depth, (2) scene depth.
// Fragment gathers 2x2 id edges (textureGather), classifies straight /
// diagonal / apex patterns from 4-bit edge masks, reconstructs line
// distance for AA; occlusion epsilon 3/8388608, PROXIMITY_OFS -0.35.
"#;

pub const XPOS: i32 = 1 << 0;
pub const XNEG: i32 = 1 << 1;
pub const YPOS: i32 = 1 << 2;
pub const YNEG: i32 = 1 << 3;
pub const ALL: i32 = XPOS | XNEG | YPOS | YNEG;
pub const NONE: i32 = 0;
pub const DIAG_XNEG_YPOS: i32 = XNEG | YPOS;
pub const DIAG_XPOS_YPOS: i32 = XPOS | YPOS;
pub const DIAG_XPOS_YNEG: i32 = XPOS | YNEG;
pub const DIAG_XNEG_YNEG: i32 = XNEG | YNEG;
pub const APEX_XPOS: i32 = ALL & !XPOS;
pub const APEX_XNEG: i32 = ALL & !XNEG;
pub const APEX_YPOS: i32 = ALL & !YPOS;
pub const APEX_YNEG: i32 = ALL & !YNEG;
pub const PROXIMITY_OFS: f32 = -0.35;
pub const DEPTH_EPSILON: f32 = 3.0 / 8388608.0;
pub fn is_occluded(ref_depth: f32, scene_depth: f32) -> bool {
    ref_depth > scene_depth + DEPTH_EPSILON
}
/// Edge mask from 2x2 gathered ids vs reference id.
pub fn edge_mask(ids: [u32;4], reference: u32) -> [bool;4] { ids.map(|i| i != reference) }
pub fn rotate_90(v: [bool;4]) -> [bool;4] { [v[1],v[2],v[3],v[0]] }
pub fn rotate_180(v: [bool;4]) -> [bool;4] { [v[2],v[3],v[0],v[1]] }
pub fn rotate_270(v: [bool;4]) -> [bool;4] { [v[3],v[0],v[1],v[2]] }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn masks() {
        assert_eq!(ALL, 15); assert_eq!(APEX_XPOS, 14); assert_eq!(DIAG_XPOS_YPOS, 5);
        assert!(is_occluded(0.6,0.5)); assert!(!is_occluded(0.5,0.5));
        assert_eq!(edge_mask([1,2,1,1],1), [false,true,false,false]);
        assert_eq!(rotate_180(rotate_180([true,false,false,false])), [true,false,false,false]);
    }
}
