// Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_world_light.bsl.hh` (write-only conversion, commit 7d892b4e).
// Studio lighting: 4-light wrapped diffuse + Blinn specular + shadow factor.
// Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_world_light.bsl.hh";
pub const ORIGINAL_LINES: u32 = 141;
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
vec4 fast_rcp(vec4 v); // bit hack 0x7eef370b - bits(v)
vec3 brdf_approx(spec, roughness, NV); // exp2(-8.35*NV)*(1-roughness)
vec4 blinn_specular(shininess, spec_angle, NL);
vec4 wrapped_lighting(NL, w);
vec3 get_world_lighting(world, base, roughness, metallic, N, I);
float get_shadow(world, N, force_shadow);
"#;

pub fn fast_rcp(v: Float4) -> Float4 {
    v.map(|x| f32::from_bits(0x7eef_370b_u32.wrapping_sub(x.to_bits())))
}
pub fn brdf_approx(spec_color: Float3, roughness: f32, nv: f32) -> Float3 {
    let fresnel = (-8.35*nv).exp2() * (1.0-roughness);
    [0,1,2].map(|i| spec_color[i] + (1.0-spec_color[i])*fresnel)
}
pub fn blinn_specular(shininess: Float4, spec_angle: Float4, nl: Float4) -> Float4 {
    [0,1,2,3].map(|i| spec_angle[i].powf(shininess[i]) * nl[i]
        * (shininess[i]*0.125 + 1.0))
}
pub fn wrapped_lighting(nl: Float4, w: Float4) -> Float4 {
    let w1 = [0,1,2,3].map(|i| w[i]+1.0);
    let denom = fast_rcp([0,1,2,3].map(|i| w1[i]*w1[i]));
    [0,1,2,3].map(|i| ((nl[i]+w[i])*denom[i]).clamp(0.0,1.0))
}
pub fn shadow_factor(light_factor: f32, shift: f32, focus: f32,
                     mul: f32, add: f32, force_shadow: bool) -> f32 {
    let t = ((light_factor-shift)/(focus-shift)).clamp(0.0,1.0);
    let smooth = t*t*(3.0-2.0*t);
    smooth * if force_shadow {0.0} else {mul} + add
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn lighting() {
        // Upstream fast_rcp is the Drobot2014a bit hack
        // intBitsToFloat(0x7eef370b - floatBitsToInt(v)), a deliberately rough
        // reciprocal (~6.5% low here), so assert its exact f32 outputs rather
        // than the true reciprocals [1.0, 0.5, 0.25, 2.0].
        assert_eq!(fast_rcp([1.0,2.0,4.0,0.5]),
                   [0.93443364,0.46721682,0.23360841,1.86886728]);
        assert_eq!(brdf_approx([0.0;3],1.0,0.0),[0.0;3]);
        // wrapped_lighting divides via fast_rcp((w+1)^2); at w=0 the factor is
        // fast_rcp(1)=0.93443364, so NL=1 maps to that, not to 1.0.
        assert_eq!(wrapped_lighting([1.0;4],[0.0;4]),[0.93443364;4]);
        assert_eq!(shadow_factor(1.0,0.0,1.0,0.5,0.5,false),1.0);
        assert_eq!(shadow_factor(1.0,0.0,1.0,0.5,0.5,true),0.5);
    }
}
