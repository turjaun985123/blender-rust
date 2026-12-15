//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_fx_outline.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Object outline effect from object-id buffer neighbors.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_fx_outline.bsl.hh";
pub const ORIGINAL_LINES: u32 = 49;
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

pub const INCLUDES: &[&str] = &["gpu_shader_fullscreen.bsl.hh", "workbench_shader_shared.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vert"), (ShaderStage::Fragment, "frag")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "sampler", name: "usampler2D object_id_buffer", access: Access::Read },
    Binding { slot: -3, kind: "uniform", name: "WorldData world_data (slot WB_WORLD_SLOT)", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "workbench_effect_outline", kind: "PipelineGraphic", stages: "workbench::outline::vert, workbench::outline::frag" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// sampler(0) usampler2D object_id, uniform world.
// opacity = 1 - dot(equal(center, adjacent4), 0.25);
// color = object_outline_color * opacity.
"#;

pub fn outline_opacity(center: u32, adjacent: [u32;4]) -> f32 {
    let eq: f32 = adjacent.iter().map(|&a| if a==center {0.25} else {0.0}).sum();
    1.0 - eq
}
pub fn outline_color(center: u32, adjacent: [u32;4], color: Float4) -> Float4 {
    let o = outline_opacity(center, adjacent);
    [color[0]*o, color[1]*o, color[2]*o, color[3]*o]
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn outline() {
        assert_eq!(outline_opacity(1,[1,1,1,1]),0.0);
        assert_eq!(outline_opacity(1,[2,2,2,2]),1.0);
        assert_eq!(outline_opacity(1,[1,2,1,2]),0.5);
    }
}
