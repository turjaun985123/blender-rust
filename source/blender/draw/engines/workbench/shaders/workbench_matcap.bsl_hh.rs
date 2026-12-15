//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_matcap.bsl.hh` (write-only conversion, commit 7d892b4e).
//! Matcap UV computation and lighting lookup.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_matcap.bsl.hh";
pub const ORIGINAL_LINES: u32 = 62;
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

pub const INCLUDES: &[&str] = &["gpu_shader_compat.hh", "workbench_common.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[];
pub const BINDINGS: &[Binding] = &[
];
pub const PIPELINES: &[PipelineDef] = &[
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
vec2 matcap_uv_compute(vec3 I, vec3 N, bool flipped);
vec3 get_matcap_lighting(world, diffuse, specular, base, N, I);
// Orthonormal basis from incident vector; uv*0.496+0.5;
// result = diffuse*base + specular*use_specular.
"#;

pub fn matcap_uv_compute(i: Float3, n: Float3, flipped: bool) -> Float2 {
    let a = 1.0 / (1.0 + i[2]);
    let b = -i[0]*i[1]*a;
    let b1 = [1.0 - i[0]*i[0]*a, b, -i[0]];
    let b2 = [b, 1.0 - i[1]*i[1]*a, -i[1]];
    let dot = |u: Float3, v: Float3| u[0]*v[0]+u[1]*v[1]+u[2]*v[2];
    let mut uv = [dot(b1,n), dot(b2,n)];
    if flipped { uv[0] = -uv[0]; }
    [uv[0]*0.496+0.5, uv[1]*0.496+0.5]
}
pub fn matcap_lighting(diffuse: Float3, specular: Float3, base: Float3,
                       use_specular: bool) -> Float3 {
    let s = if use_specular {1.0} else {0.0};
    [0,1,2].map(|i| diffuse[i]*base[i] + specular[i]*s)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn matcap() {
        assert_eq!(matcap_uv_compute([0.0,0.0,1.0],[0.0,0.0,1.0],false),[0.5,0.5]);
        assert_eq!(matcap_lighting([1.0;3],[0.5;3],[0.5,0.0,0.0],true),[1.0,0.5,0.5]);
        assert_eq!(matcap_lighting([1.0;3],[0.5;3],[0.5,0.0,0.0],false),[0.5,0.0,0.0]);
    }
}
