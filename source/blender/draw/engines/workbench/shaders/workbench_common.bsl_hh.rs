//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_common.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Workbench common: sphere-map normal codec, roughness/metallic pair packing.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_common.bsl.hh";
pub const ORIGINAL_LINES: u32 = 75;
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

pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh", "workbench_defines.hh", "workbench_shader_shared.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: -3, kind: "uniform", name: "WorldData world_data (slot WB_WORLD_SLOT)", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
#define EPSILON 0.00001
#define CAVITY_BUFFER_RANGE 4.0
vec3 normal_decode(vec4 enc); vec2 normal_encode(bool front, vec3 n);
float float_pair_encode(float v1, float v2); // 5-bit roughness, 3-bit metallic
void float_pair_decode(float data, out float v1, out float v2);
"#;

pub const EPSILON: f32 = 0.00001;
pub const CAVITY_BUFFER_RANGE: f32 = 4.0;
pub const TARGET_BITCOUNT: u32 = 8;
pub const METALLIC_BITS: u32 = 3;
pub const ROUGHNESS_BITS: u32 = TARGET_BITCOUNT - METALLIC_BITS;
pub const WB_WORLD_SLOT: i32 = 1;
pub fn normal_decode(enc: Float4) -> Float3 {
    let fenc = [enc[0]*4.0-2.0, enc[1]*4.0-2.0];
    let f = fenc[0]*fenc[0] + fenc[1]*fenc[1];
    let g = (1.0 - f/4.0).sqrt();
    [fenc[0]*g, fenc[1]*g, 1.0 - f/2.0]
}
pub fn normal_encode(front_face: bool, n_in: Float3) -> Float2 {
    let n = if front_face { n_in } else { [-n_in[0],-n_in[1],-n_in[2]] };
    let l = (n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt();
    let n = [n[0]/l, n[1]/l, n[2]/l];
    let p = (n[2]*8.0 + 8.0).sqrt();
    [(n[0]/p+0.5).clamp(0.0,1.0), (n[1]/p+0.5).clamp(0.0,1.0)]
}
pub fn float_pair_encode(v1: f32, v2: f32) -> f32 {
    let iv1 = (v1 * 0x1F as f32) as i32;
    let iv2 = ((v2 * 0x7 as f32) as i32) << ROUGHNESS_BITS;
    (iv1 | iv2) as f32
}
pub fn float_pair_decode(data: f32) -> (f32, f32) {
    let idata = data as i32;
    ((idata & 0x1F) as f32 / 0x1F as f32,
     (idata >> ROUGHNESS_BITS) as f32 / 0x7 as f32)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn codecs() {
        let enc = normal_encode(true,[0.0,0.0,1.0]);
        assert_eq!(enc,[0.5,0.5]);
        let dec = normal_decode([enc[0],enc[1],0.0,0.0]);
        assert!((dec[2]-1.0).abs()<1e-6);
        let (r,m) = float_pair_decode(float_pair_encode(1.0,1.0));
        assert_eq!((r,m),(1.0,1.0));
        let (r,m) = float_pair_decode(float_pair_encode(0.0,0.0));
        assert_eq!((r,m),(0.0,0.0));
    }
}
