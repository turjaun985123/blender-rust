//! Rust equivalent of upstream `source/blender/gpu/shaders/nodes/bsl_shader_linting.cc`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/nodes/bsl_shader_linting.cc";
pub const ORIGINAL_LINES: u32 = 171;
pub const STATUS: &str = "written";
pub const SHADER_SOURCE: &str = r####"#include "gpu_shader_bicubic_sampler.bsl.hh"
#include "gpu_shader_debug_gradients.bsl.hh"
#include "gpu_shader_fullscreen.bsl.hh"
#include "gpu_shader_index_load.bsl.hh"
#include "gpu_shader_math_angle.bsl.hh"
#include "gpu_shader_math_axis_angle.bsl.hh"
#include "gpu_shader_math_base.bsl.hh"
#include "gpu_shader_math_constants.bsl.hh"
#include "gpu_shader_math_euler.bsl.hh"
#include "gpu_shader_math_fast.bsl.hh"
#include "gpu_shader_math_matrix.bsl.hh"
#include "gpu_shader_math_matrix_adjoint.bsl.hh"
#include "gpu_shader_math_matrix_compare.bsl.hh"
#include "gpu_shader_math_matrix_construct.bsl.hh"
#include "gpu_shader_math_matrix_conversion.bsl.hh"
#include "gpu_shader_math_matrix_interpolate.bsl.hh"
#include "gpu_shader_math_matrix_normalize.bsl.hh"
#include "gpu_shader_math_matrix_projection.bsl.hh"
#include "gpu_shader_math_matrix_transform.bsl.hh"
#include "gpu_shader_math_octahedral.bsl.hh"
#include "gpu_shader_math_precise.bsl.hh"
#include "gpu_shader_math_quaternion.bsl.hh"
#include "gpu_shader_math_rotation.bsl.hh"
#include "gpu_shader_math_rotation_conversion.bsl.hh"
#include "gpu_shader_math_safe.bsl.hh"
#include "gpu_shader_math_vector.bsl.hh"
#include "gpu_shader_math_vector_compare.bsl.hh"
#include "gpu_shader_math_vector_reduce.bsl.hh"
#include "gpu_shader_math_vector_safe.bsl.hh"
#include "gpu_shader_offset_indices_lib.glsl"
#include "gpu_shader_ray.bsl.hh"
#include "gpu_shader_ray_utils.bsl.hh"
#include "gpu_shader_sampling.bsl.hh"
#include "gpu_shader_shared_exponent.bsl.hh"
#include "gpu_shader_test_lib.bsl.hh"
#include "gpu_shader_tiled_image_lookup.bsl.hh"
#include "gpu_shader_utildefines.bsl.hh"

#include "gpu_shader_common_color_ramp.bsl.hh"
#include "gpu_shader_common_color_utils.bsl.hh"
#include "gpu_shader_common_curves.bsl.hh"
#include "gpu_shader_common_hash.bsl.hh"
#include "gpu_shader_common_math.bsl.hh"
#include "gpu_shader_common_math_utils.bsl.hh"
#include "gpu_shader_common_mix_rgb.bsl.hh"
#include "gpu_shader_material_add_shader.bsl.hh"
#include "gpu_shader_material_align_rotation_to_vector.bsl.hh"
#include "gpu_shader_material_ambient_occlusion.bsl.hh"
#include "gpu_shader_material_attribute.bsl.hh"
#include "gpu_shader_material_axes_to_rotation.bsl.hh"
#include "gpu_shader_material_axis_angle_to_rotation.bsl.hh"
#include "gpu_shader_material_background.bsl.hh"
#include "gpu_shader_material_bevel.bsl.hh"
#include "gpu_shader_material_bit_math.bsl.hh"
#include "gpu_shader_material_blackbody.bsl.hh"
#include "gpu_shader_material_boolean_math.bsl.hh"
#include "gpu_shader_material_bright_contrast.bsl.hh"
#include "gpu_shader_material_bump.bsl.hh"
#include "gpu_shader_material_camera.bsl.hh"
#include "gpu_shader_material_clamp.bsl.hh"
#include "gpu_shader_material_combine_color.bsl.hh"
#include "gpu_shader_material_combine_transform.bsl.hh"
#include "gpu_shader_material_combine_xyz.bsl.hh"
#include "gpu_shader_material_compare.bsl.hh"
#include "gpu_shader_material_diffuse.bsl.hh"
#include "gpu_shader_material_displacement.bsl.hh"
#include "gpu_shader_material_emission.bsl.hh"
#include "gpu_shader_material_euler_to_rotation.bsl.hh"
#include "gpu_shader_material_float_to_int.bsl.hh"
#include "gpu_shader_material_fractal_noise.bsl.hh"
#include "gpu_shader_material_fractal_voronoi.bsl.hh"
#include "gpu_shader_material_fresnel.bsl.hh"
#include "gpu_shader_material_gamma.bsl.hh"
#include "gpu_shader_material_geometry.bsl.hh"
#include "gpu_shader_material_get_vector_component.bsl.hh"
#include "gpu_shader_material_glass.bsl.hh"
#include "gpu_shader_material_hair.bsl.hh"
#include "gpu_shader_material_hair_info.bsl.hh"
#include "gpu_shader_material_hash_value.bsl.hh"
#include "gpu_shader_material_holdout.bsl.hh"
#include "gpu_shader_material_hue_sat_val.bsl.hh"
#include "gpu_shader_material_implicit_defaults.bsl.hh"
#include "gpu_shader_material_integer_math.bsl.hh"
#include "gpu_shader_material_invert.bsl.hh"
#include "gpu_shader_material_invert_rotation.bsl.hh"
#include "gpu_shader_material_layer_weight.bsl.hh"
#include "gpu_shader_material_light_accumulation.bsl.hh"
#include "gpu_shader_material_light_evaluation.bsl.hh"
#include "gpu_shader_material_light_falloff.bsl.hh"
#include "gpu_shader_material_light_info.bsl.hh"
#include "gpu_shader_material_light_iter_internal.bsl.hh"
#include "gpu_shader_material_light_path.bsl.hh"
#include "gpu_shader_material_map_range.bsl.hh"
#include "gpu_shader_material_mapping.bsl.hh"
#include "gpu_shader_material_matrix_svd.bsl.hh"
#include "gpu_shader_material_metallic.bsl.hh"
#include "gpu_shader_material_mix_color.bsl.hh"
#include "gpu_shader_material_mix_shader.bsl.hh"
#include "gpu_shader_material_noise.bsl.hh"
#include "gpu_shader_material_normal.bsl.hh"
#include "gpu_shader_material_normal_map.bsl.hh"
#include "gpu_shader_material_object_info.bsl.hh"
#include "gpu_shader_material_open_pbr_util.bsl.hh"
#include "gpu_shader_material_output_aov.bsl.hh"
#include "gpu_shader_material_output_material.bsl.hh"
#include "gpu_shader_material_particle_info.bsl.hh"
#include "gpu_shader_material_point_info.bsl.hh"
#include "gpu_shader_material_principled.bsl.hh"
#include "gpu_shader_material_quaternion_to_rotation.bsl.hh"
#include "gpu_shader_material_random_value.bsl.hh"
#include "gpu_shader_material_ray_portal.bsl.hh"
#include "gpu_shader_material_raycast.bsl.hh"
#include "gpu_shader_material_refraction.bsl.hh"
#include "gpu_shader_material_repeat_zone.bsl.hh"
#include "gpu_shader_material_rgb_to_bw.bsl.hh"
#include "gpu_shader_material_rotate_rotation.bsl.hh"
#include "gpu_shader_material_rotate_vector.bsl.hh"
#include "gpu_shader_material_rotation_to_axis_angle.bsl.hh"
#include "gpu_shader_material_rotation_to_euler.bsl.hh"
#include "gpu_shader_material_rotation_to_quaternion.bsl.hh"
#include "gpu_shader_material_scene_time.bsl.hh"
#include "gpu_shader_material_separate_color.bsl.hh"
#include "gpu_shader_material_separate_transform.bsl.hh"
#include "gpu_shader_material_separate_xyz.bsl.hh"
#include "gpu_shader_material_set.bsl.hh"
#include "gpu_shader_material_shader_to_rgba.bsl.hh"
#include "gpu_shader_material_shadow_raycast.bsl.hh"
#include "gpu_shader_material_sheen.bsl.hh"
#include "gpu_shader_material_squeeze.bsl.hh"
#include "gpu_shader_material_subsurface_scattering.bsl.hh"
#include "gpu_shader_material_tangent.bsl.hh"
#include "gpu_shader_material_tex_brick.bsl.hh"
#include "gpu_shader_material_tex_checker.bsl.hh"
#include "gpu_shader_material_tex_environment.bsl.hh"
#include "gpu_shader_material_tex_gabor.bsl.hh"
#include "gpu_shader_material_tex_gradient.bsl.hh"
#include "gpu_shader_material_tex_image.bsl.hh"
#include "gpu_shader_material_tex_magic.bsl.hh"
#include "gpu_shader_material_tex_noise.bsl.hh"
#include "gpu_shader_material_tex_sky.bsl.hh"
#include "gpu_shader_material_tex_voronoi.bsl.hh"
#include "gpu_shader_material_tex_wave.bsl.hh"
#include "gpu_shader_material_tex_white_noise.bsl.hh"
#include "gpu_shader_material_texture_coordinates.bsl.hh"
#include "gpu_shader_material_toon.bsl.hh"
#include "gpu_shader_material_transform_utils.bsl.hh"
#include "gpu_shader_material_translucent.bsl.hh"
#include "gpu_shader_material_transparent.bsl.hh"
#include "gpu_shader_material_uv_map.bsl.hh"
#include "gpu_shader_material_vector_displacement.bsl.hh"
#include "gpu_shader_material_vector_math.bsl.hh"
#include "gpu_shader_material_vector_rotate.bsl.hh"
#include "gpu_shader_material_vertex_color.bsl.hh"
#include "gpu_shader_material_volume_absorption.bsl.hh"
#include "gpu_shader_material_volume_coefficients.bsl.hh"
#include "gpu_shader_material_volume_principled.bsl.hh"
#include "gpu_shader_material_volume_scatter.bsl.hh"
#include "gpu_shader_material_voronoi.bsl.hh"
#include "gpu_shader_material_wavelength.bsl.hh"
#include "gpu_shader_material_wireframe.bsl.hh"

void main() {}
"####;
pub const INCLUDES: &[&str] = &["gpu_shader_bicubic_sampler.bsl.hh", "gpu_shader_debug_gradients.bsl.hh", "gpu_shader_fullscreen.bsl.hh", "gpu_shader_index_load.bsl.hh", "gpu_shader_math_angle.bsl.hh", "gpu_shader_math_axis_angle.bsl.hh", "gpu_shader_math_base.bsl.hh", "gpu_shader_math_constants.bsl.hh", "gpu_shader_math_euler.bsl.hh", "gpu_shader_math_fast.bsl.hh", "gpu_shader_math_matrix.bsl.hh", "gpu_shader_math_matrix_adjoint.bsl.hh", "gpu_shader_math_matrix_compare.bsl.hh", "gpu_shader_math_matrix_construct.bsl.hh", "gpu_shader_math_matrix_conversion.bsl.hh", "gpu_shader_math_matrix_interpolate.bsl.hh", "gpu_shader_math_matrix_normalize.bsl.hh", "gpu_shader_math_matrix_projection.bsl.hh", "gpu_shader_math_matrix_transform.bsl.hh", "gpu_shader_math_octahedral.bsl.hh", "gpu_shader_math_precise.bsl.hh", "gpu_shader_math_quaternion.bsl.hh", "gpu_shader_math_rotation.bsl.hh", "gpu_shader_math_rotation_conversion.bsl.hh", "gpu_shader_math_safe.bsl.hh", "gpu_shader_math_vector.bsl.hh", "gpu_shader_math_vector_compare.bsl.hh", "gpu_shader_math_vector_reduce.bsl.hh", "gpu_shader_math_vector_safe.bsl.hh", "gpu_shader_offset_indices_lib.glsl", "gpu_shader_ray.bsl.hh", "gpu_shader_ray_utils.bsl.hh", "gpu_shader_sampling.bsl.hh", "gpu_shader_shared_exponent.bsl.hh", "gpu_shader_test_lib.bsl.hh", "gpu_shader_tiled_image_lookup.bsl.hh", "gpu_shader_utildefines.bsl.hh", "gpu_shader_common_color_ramp.bsl.hh", "gpu_shader_common_color_utils.bsl.hh", "gpu_shader_common_curves.bsl.hh", "gpu_shader_common_hash.bsl.hh", "gpu_shader_common_math.bsl.hh", "gpu_shader_common_math_utils.bsl.hh", "gpu_shader_common_mix_rgb.bsl.hh", "gpu_shader_material_add_shader.bsl.hh", "gpu_shader_material_align_rotation_to_vector.bsl.hh", "gpu_shader_material_ambient_occlusion.bsl.hh", "gpu_shader_material_attribute.bsl.hh", "gpu_shader_material_axes_to_rotation.bsl.hh", "gpu_shader_material_axis_angle_to_rotation.bsl.hh", "gpu_shader_material_background.bsl.hh", "gpu_shader_material_bevel.bsl.hh", "gpu_shader_material_bit_math.bsl.hh", "gpu_shader_material_blackbody.bsl.hh", "gpu_shader_material_boolean_math.bsl.hh", "gpu_shader_material_bright_contrast.bsl.hh", "gpu_shader_material_bump.bsl.hh", "gpu_shader_material_camera.bsl.hh", "gpu_shader_material_clamp.bsl.hh", "gpu_shader_material_combine_color.bsl.hh", "gpu_shader_material_combine_transform.bsl.hh", "gpu_shader_material_combine_xyz.bsl.hh", "gpu_shader_material_compare.bsl.hh", "gpu_shader_material_diffuse.bsl.hh", "gpu_shader_material_displacement.bsl.hh", "gpu_shader_material_emission.bsl.hh", "gpu_shader_material_euler_to_rotation.bsl.hh", "gpu_shader_material_float_to_int.bsl.hh", "gpu_shader_material_fractal_noise.bsl.hh", "gpu_shader_material_fractal_voronoi.bsl.hh", "gpu_shader_material_fresnel.bsl.hh", "gpu_shader_material_gamma.bsl.hh", "gpu_shader_material_geometry.bsl.hh", "gpu_shader_material_get_vector_component.bsl.hh", "gpu_shader_material_glass.bsl.hh", "gpu_shader_material_hair.bsl.hh", "gpu_shader_material_hair_info.bsl.hh", "gpu_shader_material_hash_value.bsl.hh", "gpu_shader_material_holdout.bsl.hh", "gpu_shader_material_hue_sat_val.bsl.hh", "gpu_shader_material_implicit_defaults.bsl.hh", "gpu_shader_material_integer_math.bsl.hh", "gpu_shader_material_invert.bsl.hh", "gpu_shader_material_invert_rotation.bsl.hh", "gpu_shader_material_layer_weight.bsl.hh", "gpu_shader_material_light_accumulation.bsl.hh", "gpu_shader_material_light_evaluation.bsl.hh", "gpu_shader_material_light_falloff.bsl.hh", "gpu_shader_material_light_info.bsl.hh", "gpu_shader_material_light_iter_internal.bsl.hh", "gpu_shader_material_light_path.bsl.hh", "gpu_shader_material_map_range.bsl.hh", "gpu_shader_material_mapping.bsl.hh", "gpu_shader_material_matrix_svd.bsl.hh", "gpu_shader_material_metallic.bsl.hh", "gpu_shader_material_mix_color.bsl.hh", "gpu_shader_material_mix_shader.bsl.hh", "gpu_shader_material_noise.bsl.hh", "gpu_shader_material_normal.bsl.hh", "gpu_shader_material_normal_map.bsl.hh", "gpu_shader_material_object_info.bsl.hh", "gpu_shader_material_open_pbr_util.bsl.hh", "gpu_shader_material_output_aov.bsl.hh", "gpu_shader_material_output_material.bsl.hh", "gpu_shader_material_particle_info.bsl.hh", "gpu_shader_material_point_info.bsl.hh", "gpu_shader_material_principled.bsl.hh", "gpu_shader_material_quaternion_to_rotation.bsl.hh", "gpu_shader_material_random_value.bsl.hh", "gpu_shader_material_ray_portal.bsl.hh", "gpu_shader_material_raycast.bsl.hh", "gpu_shader_material_refraction.bsl.hh", "gpu_shader_material_repeat_zone.bsl.hh", "gpu_shader_material_rgb_to_bw.bsl.hh", "gpu_shader_material_rotate_rotation.bsl.hh", "gpu_shader_material_rotate_vector.bsl.hh", "gpu_shader_material_rotation_to_axis_angle.bsl.hh", "gpu_shader_material_rotation_to_euler.bsl.hh", "gpu_shader_material_rotation_to_quaternion.bsl.hh", "gpu_shader_material_scene_time.bsl.hh", "gpu_shader_material_separate_color.bsl.hh", "gpu_shader_material_separate_transform.bsl.hh", "gpu_shader_material_separate_xyz.bsl.hh", "gpu_shader_material_set.bsl.hh", "gpu_shader_material_shader_to_rgba.bsl.hh", "gpu_shader_material_shadow_raycast.bsl.hh", "gpu_shader_material_sheen.bsl.hh", "gpu_shader_material_squeeze.bsl.hh", "gpu_shader_material_subsurface_scattering.bsl.hh", "gpu_shader_material_tangent.bsl.hh", "gpu_shader_material_tex_brick.bsl.hh", "gpu_shader_material_tex_checker.bsl.hh", "gpu_shader_material_tex_environment.bsl.hh", "gpu_shader_material_tex_gabor.bsl.hh", "gpu_shader_material_tex_gradient.bsl.hh", "gpu_shader_material_tex_image.bsl.hh", "gpu_shader_material_tex_magic.bsl.hh", "gpu_shader_material_tex_noise.bsl.hh", "gpu_shader_material_tex_sky.bsl.hh", "gpu_shader_material_tex_voronoi.bsl.hh", "gpu_shader_material_tex_wave.bsl.hh", "gpu_shader_material_tex_white_noise.bsl.hh", "gpu_shader_material_texture_coordinates.bsl.hh", "gpu_shader_material_toon.bsl.hh", "gpu_shader_material_transform_utils.bsl.hh", "gpu_shader_material_translucent.bsl.hh", "gpu_shader_material_transparent.bsl.hh", "gpu_shader_material_uv_map.bsl.hh", "gpu_shader_material_vector_displacement.bsl.hh", "gpu_shader_material_vector_math.bsl.hh", "gpu_shader_material_vector_rotate.bsl.hh", "gpu_shader_material_vertex_color.bsl.hh", "gpu_shader_material_volume_absorption.bsl.hh", "gpu_shader_material_volume_coefficients.bsl.hh", "gpu_shader_material_volume_principled.bsl.hh", "gpu_shader_material_volume_scatter.bsl.hh", "gpu_shader_material_voronoi.bsl.hh", "gpu_shader_material_wavelength.bsl.hh", "gpu_shader_material_wireframe.bsl.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &[];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "main", return_type: "void", params: "", is_node: false },
];
pub const STAGE: ShaderStage = ShaderStage::Library;

pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage { Library, Vertex, Fragment, Compute, CpuTest, BuildScript }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionDesc { pub name: &'static str, pub return_type: &'static str, pub params: &'static str, pub is_node: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderDesc { pub stage: ShaderStage, pub source_len: usize, pub function_count: usize, pub include_count: usize }
pub fn cpu_clamp(v: f32, lo: f32, hi: f32) -> f32 { if v < lo { lo } else if v > hi { hi } else { v } }
pub fn saturate(v: f32) -> f32 { cpu_clamp(v, 0.0, 1.0) }
pub fn mix(a: f32, b: f32, f: f32) -> f32 { a + (b - a) * f }
pub fn dot3(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn length3(v: Vec3) -> f32 { dot3(v, v).sqrt() }
pub fn normalize3(v: Vec3) -> Vec3 { let l = length3(v); if l == 0.0 { [0.0; 3] } else { [v[0]/l, v[1]/l, v[2]/l] } }
pub fn fract(v: f32) -> f32 { v - v.floor() }
pub fn hash_f32(mut x: u32) -> f32 { x ^= x >> 16; x = x.wrapping_mul(0x7feb_352d); x ^= x >> 15; x = x.wrapping_mul(0x846c_a68b); x ^= x >> 16; (x >> 8) as f32 / 16_777_216.0 }
pub fn descriptor() -> ShaderDesc { ShaderDesc { stage: STAGE, source_len: SHADER_SOURCE.len(), function_count: FUNCTIONS.len(), include_count: INCLUDES.len() } }
pub fn find_function(name: &str) -> Option<&'static FunctionDesc> { FUNCTIONS.iter().find(|f| f.name == name) }
pub fn lint_unit_includes() -> &'static [&'static str] { INCLUDES }
pub fn lint_unit_is_complete() -> bool { INCLUDES.len() > 100 }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn descriptor_consistent() { let d=descriptor(); assert_eq!(d.source_len, SHADER_SOURCE.len()); assert_eq!(d.function_count, FUNCTIONS.len()); assert!(!SHADER_SOURCE.is_empty()); }
    #[test] fn cpu_helpers() { assert_eq!(saturate(2.0),1.0); assert_eq!(mix(0.0,10.0,0.25),2.5); assert_eq!(dot3([1.0,2.0,3.0],[4.0,5.0,6.0]),32.0); assert!((length3([3.0,4.0,0.0])-5.0).abs()<1e-6); let h=hash_f32(42); assert!((0.0..1.0).contains(&h)); }
    #[test] fn first_function_findable() { assert!(find_function("main").is_some()); }
}
