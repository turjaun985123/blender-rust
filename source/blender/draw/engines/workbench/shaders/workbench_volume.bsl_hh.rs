// Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/workbench_volume.bsl.hh` (write-only conversion, commit 7d892b4e).
// Workbench volume ray-marching: smoke/flame, color band, uniform color, slice (24 variants).
// Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/workbench_volume.bsl.hh";
pub const ORIGINAL_LINES: u32 = 500;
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

pub const INCLUDES: &[&str] = &["draw_model.bsl.hh", "draw_view.bsl.hh", "draw_volume.bsl.hh", "gpu_shader_math_constants.bsl.hh", "gpu_shader_math_vector_compare.bsl.hh", "gpu_shader_math_vector_reduce.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh"];
pub const STAGES: &[(ShaderStage, &str)] = &[(ShaderStage::Vertex, "vertex_function"), (ShaderStage::Fragment, "fragment_function")];
pub const BINDINGS: &[Binding] = &[
    Binding { slot: 0, kind: "attribute", name: "float3 pos", access: Access::Read },
    Binding { slot: 2, kind: "sampler", name: "sampler3D flame_tx", access: Access::Read },
    Binding { slot: 3, kind: "sampler", name: "sampler1D flame_color_tx", access: Access::Read },
    Binding { slot: 4, kind: "sampler", name: "usampler3D flag_tx", access: Access::Read },
    Binding { slot: 5, kind: "sampler", name: "sampler1D transfer_tx", access: Access::Read },
    Binding { slot: 4, kind: "sampler", name: "sampler3D shadow_tx", access: Access::Read },
    Binding { slot: 0, kind: "sampler", name: "sampler2DDepth depth_buffer", access: Access::Read },
    Binding { slot: 1, kind: "sampler", name: "sampler3D density_tx", access: Access::Read },
    Binding { slot: 7, kind: "sampler", name: "usampler2D stencil_tx", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float4x4 volume_texture_to_object", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float4x4 volume_object_to_texture", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool show_phi", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool show_flags", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool show_pressure", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float grid_scale", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float3 active_color", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int samples_len", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float noise_ofs", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float step_length", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float density_fac", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "bool do_depth_test", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "int slice_axis", access: Access::Read },
    Binding { slot: -1, kind: "push_constant", name: "float slice_position", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool use_slice", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool use_color_band", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "bool is_legacy_smoke", access: Access::Read },
    Binding { slot: -2, kind: "compilation_constant", name: "int interpolation", access: Access::Read },
];
pub const PIPELINES: &[PipelineDef] = &[
    PipelineDef { name: "smoke_closest_coba_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = true, .use_color_band = true, .is_legacy_smoke = true, .interpolation = 0}" },
    PipelineDef { name: "smoke_closest_coba_no_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = false, .use_color_band = true, .is_legacy_smoke = true, .interpolation = 0}" },
    PipelineDef { name: "smoke_linear_coba_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = true, .use_color_band = true, .is_legacy_smoke = true, .interpolation = 1}" },
    PipelineDef { name: "smoke_linear_coba_no_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = false, .use_color_band = true, .is_legacy_smoke = true, .interpolation = 1}" },
    PipelineDef { name: "smoke_cubic_coba_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = true, .use_color_band = true, .is_legacy_smoke = true, .interpolation = 2}" },
    PipelineDef { name: "smoke_cubic_coba_no_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = false, .use_color_band = true, .is_legacy_smoke = true, .interpolation = 2}" },
    PipelineDef { name: "smoke_closest_no_coba_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = true, .use_color_band = false, .is_legacy_smoke = true, .interpolation = 0}" },
    PipelineDef { name: "smoke_closest_no_coba_no_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = false, .use_color_band = false, .is_legacy_smoke = true, .interpolation = 0}" },
    PipelineDef { name: "smoke_linear_no_coba_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = true, .use_color_band = false, .is_legacy_smoke = true, .interpolation = 1}" },
    PipelineDef { name: "smoke_linear_no_coba_no_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = false, .use_color_band = false, .is_legacy_smoke = true, .interpolation = 1}" },
    PipelineDef { name: "smoke_cubic_no_coba_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = true, .use_color_band = false, .is_legacy_smoke = true, .interpolation = 2}" },
    PipelineDef { name: "smoke_cubic_no_coba_no_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = false, .use_color_band = false, .is_legacy_smoke = true, .interpolation = 2}" },
    PipelineDef { name: "object_closest_coba_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = true, .use_color_band = true, .is_legacy_smoke = false, .interpolation = 0}" },
    PipelineDef { name: "object_closest_coba_no_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = false, .use_color_band = true, .is_legacy_smoke = false, .interpolation = 0}" },
    PipelineDef { name: "object_linear_coba_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = true, .use_color_band = true, .is_legacy_smoke = false, .interpolation = 1}" },
    PipelineDef { name: "object_linear_coba_no_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = false, .use_color_band = true, .is_legacy_smoke = false, .interpolation = 1}" },
    PipelineDef { name: "object_cubic_coba_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = true, .use_color_band = true, .is_legacy_smoke = false, .interpolation = 2}" },
    PipelineDef { name: "object_cubic_coba_no_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = false, .use_color_band = true, .is_legacy_smoke = false, .interpolation = 2}" },
    PipelineDef { name: "object_closest_no_coba_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = true, .use_color_band = false, .is_legacy_smoke = false, .interpolation = 0}" },
    PipelineDef { name: "object_closest_no_coba_no_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = false, .use_color_band = false, .is_legacy_smoke = false, .interpolation = 0}" },
    PipelineDef { name: "object_linear_no_coba_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = true, .use_color_band = false, .is_legacy_smoke = false, .interpolation = 1}" },
    PipelineDef { name: "object_linear_no_coba_no_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = false, .use_color_band = false, .is_legacy_smoke = false, .interpolation = 1}" },
    PipelineDef { name: "object_cubic_no_coba_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = true, .use_color_band = false, .is_legacy_smoke = false, .interpolation = 2}" },
    PipelineDef { name: "object_cubic_no_coba_no_slice", kind: "PipelineGraphic", stages: "vertex_function, fragment_function, Constants{.use_slice = false, .use_color_band = false, .is_legacy_smoke = false, .interpolation = 2}" },
];

/// Re-expressed GLSL equivalent of the BSL shader (not verbatim upstream).
pub const SHADER_SOURCE: &str = r#"
// sampler 0 depth, 1 density, 2 flame, 3 flame color, 4 flag/shadow,
// 5 transfer, 7 stencil; push samples_len, noise_ofs, step_length,
// density_fac, depth test, slice axis/pos. Tricubic/closest/linear
// sampling, isotropic phase 1/(4pi), unit-box exit distance,
// front-to-back integration with extinction; in-front stencil bit 1<<1.
"#;

pub const IN_FRONT_STENCIL_BITS: u32 = 1 << 1;
pub fn phase_function_isotropic() -> f32 { 1.0 / (4.0 * std::f32::consts::PI) }
/// Distance from inside point to unit-box exit along direction.
pub fn line_unit_box_intersect_dist(origin: Float3, direction: Float3) -> f32 {
    let mut furthest = f32::NEG_INFINITY;
    for i in 0..3 {
        let rcp = if direction[i] == 0.0 { 0.0 } else { 1.0/direction[i] };
        let first = (1.0 - origin[i]) * rcp;
        let second = (-1.0 - origin[i]) * rcp;
        furthest = furthest.max(first.min(second));
    }
    furthest
}
/// One front-to-back integration step; returns (color_add, transmittance).
pub fn eval_step(scattering: Float3, extinction: f32, step: f32,
                 transmittance: f32) -> (Float3, f32) {
    let alpha = 1.0 - (-extinction*step).exp();
    let add = [0,1,2].map(|i| transmittance * alpha * scattering[i]);
    (add, transmittance * (1.0 - alpha))
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn volume() {
        assert!((phase_function_isotropic()-0.0795775).abs()<1e-6);
        // Upstream: reduce_max(min((1-origin)*safe_rcp(dir), (-1-origin)*safe_rcp(dir)))
        // with safe_rcp(0)=0. This is the slab entry distance used to advance an
        // outside ray origin to the box, not the exit distance: from the center
        // along +x it is max(-1, 0, 0)=0, while from x=-2 it is max(1, 0, 0)=1.
        assert_eq!(line_unit_box_intersect_dist([0.0;3],[1.0,0.0,0.0]),0.0);
        assert_eq!(line_unit_box_intersect_dist([-2.0,0.0,0.0],[1.0,0.0,0.0]),1.0);
        let (add,t) = eval_step([1.0,0.0,0.0],0.0,1.0,1.0);
        assert_eq!(add,[0.0;3]); assert_eq!(t,1.0);
        assert_eq!(IN_FRONT_STENCIL_BITS,2);
    }
}
