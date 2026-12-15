//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_curvature.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Screen-space curvature from normal/object-id neighbors.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_curvature.bsl.hh";
pub const ORIGINAL_LINES: u32 = 59;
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

pub const INCLUDES: &[&str] = &["workbench_common.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[];
pub const BINDINGS: &[Binding] = &[
];
pub const PIPELINES: &[PipelineDef] = &[
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
float curvature_soft_clamp(float curvature, float control);
void curvature_compute(world, object_id_tx, normal_tx, uv, out curvature);
// Neighbor ids differing or all zero -> 0. normal_diff from decoded
// g (vertical) and r (horizontal); signed soft-clamped ridge/valley.
"#;

pub fn curvature_soft_clamp(curvature: f32, control: f32) -> f32 {
    if curvature < 0.5 / control { curvature * (1.0 - curvature * control) }
    else { 0.25 / control }
}
/// ids/normals order: up, down, right, left (g for vertical, r horizontal).
pub fn curvature_compute(ids: [u32;4], normals: [f32;4],
                         ridge: f32, valley: f32) -> f32 {
    if ids[0] != ids[1] || ids[2] != ids[3] { return 0.0; }
    if ids[0] == ids[2] && ids[2] == 0 { return 0.0; }
    let diff = (normals[0]-normals[1]) + (normals[2]-normals[3]);
    if diff < 0.0 { -2.0 * curvature_soft_clamp(-diff, valley) }
    else { 2.0 * curvature_soft_clamp(diff, ridge) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn curvature() {
        assert_eq!(curvature_soft_clamp(0.0,1.0),0.0);
        assert_eq!(curvature_soft_clamp(10.0,1.0),0.25);
        assert_eq!(curvature_compute([1,2,1,1],[0.0;4],1.0,1.0),0.0);
        assert_eq!(curvature_compute([0,0,0,0],[1.0,0.0,0.0,0.0],1.0,1.0),0.0);
        assert!(curvature_compute([1,1,1,1],[0.1,0.0,0.0,0.0],1.0,1.0) > 0.0);
        assert!(curvature_compute([1,1,1,1],[0.0,0.1,0.0,0.0],1.0,1.0) < 0.0);
    }
}
