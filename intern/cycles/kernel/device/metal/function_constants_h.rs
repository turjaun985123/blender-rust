//! Rust port of upstream Blender file `intern/cycles/kernel/device/metal/function_constants.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/metal/function_constants.h";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written-partial: SVM node-type constants generated from node type names";

/// Metal function constants: index 0 is the dummy, then one constant
/// per KernelData member (KernelData_<parent>_<name>), then
/// KernelData_kernel_features. Values specialize the shader.
pub const KERNEL_DUMMY_CONSTANT: usize = 0;
pub const FUNCTION_CONSTANTS: &[(&str, &str, &str, &str)] = &[
    ("KernelData_parent_name", "parent", "name", "type"),
    ("KernelData_background_sun", "background", "sun", "float4"),
    ("KernelData_background_use_sun_guiding", "background", "use_sun_guiding", "int"),
    ("KernelData_background_surface_shader", "background", "surface_shader", "int"),
    ("KernelData_background_volume_shader", "background", "volume_shader", "int"),
    ("KernelData_background_transparent", "background", "transparent", "int"),
    ("KernelData_background_transparent_roughness_squared_threshold", "background", "transparent_roughness_squared_threshold", "float"),
    ("KernelData_background_sun_weight", "background", "sun_weight", "float"),
    ("KernelData_background_map_weight", "background", "map_weight", "float"),
    ("KernelData_background_portal_weight", "background", "portal_weight", "float"),
    ("KernelData_background_map_res_x", "background", "map_res_x", "int"),
    ("KernelData_background_map_res_y", "background", "map_res_y", "int"),
    ("KernelData_background_map_dD", "background", "map_dD", "float"),
    ("KernelData_background_use_mis", "background", "use_mis", "int"),
    ("KernelData_background_lightgroup", "background", "lightgroup", "int"),
    ("KernelData_background_object_index", "background", "object_index", "int"),
    ("KernelData_background_pad1", "background", "pad1", "int"),
    ("KernelData_bvh_root", "bvh", "root", "int"),
    ("KernelData_bvh_have_motion", "bvh", "have_motion", "int"),
    ("KernelData_bvh_have_curves", "bvh", "have_curves", "int"),
    ("KernelData_bvh_have_points", "bvh", "have_points", "int"),
    ("KernelData_bvh_have_volumes", "bvh", "have_volumes", "int"),
    ("KernelData_bvh_bvh_layout", "bvh", "bvh_layout", "int"),
    ("KernelData_bvh_use_bvh_steps", "bvh", "use_bvh_steps", "int"),
    ("KernelData_bvh_curve_subdivisions", "bvh", "curve_subdivisions", "int"),
    ("KernelData_film_xyz_to_r", "film", "xyz_to_r", "float4"),
    ("KernelData_film_xyz_to_g", "film", "xyz_to_g", "float4"),
    ("KernelData_film_xyz_to_b", "film", "xyz_to_b", "float4"),
    ("KernelData_film_rgb_to_y", "film", "rgb_to_y", "float4"),
    ("KernelData_film_white_xyz", "film", "white_xyz", "float4"),
    ("KernelData_film_rec709_to_r", "film", "rec709_to_r", "float4"),
    ("KernelData_film_rec709_to_g", "film", "rec709_to_g", "float4"),
    ("KernelData_film_rec709_to_b", "film", "rec709_to_b", "float4"),
    ("KernelData_film_is_rec709", "film", "is_rec709", "int"),
    ("KernelData_film_exposure", "film", "exposure", "float"),
    ("KernelData_film_pass_flag", "film", "pass_flag", "int"),
    ("KernelData_film_denoising_pass_flag", "film", "denoising_pass_flag", "int"),
    ("KernelData_film_light_pass_flag", "film", "light_pass_flag", "int"),
    ("KernelData_film_pass_stride", "film", "pass_stride", "int"),
    ("KernelData_film_pass_combined", "film", "pass_combined", "int"),
    ("KernelData_film_pass_depth", "film", "pass_depth", "int"),
    ("KernelData_film_pass_position", "film", "pass_position", "int"),
    ("KernelData_film_pass_normal", "film", "pass_normal", "int"),
    ("KernelData_film_pass_roughness", "film", "pass_roughness", "int"),
    ("KernelData_film_pass_motion", "film", "pass_motion", "int"),
    ("KernelData_film_pass_motion_weight", "film", "pass_motion_weight", "int"),
    ("KernelData_film_pass_uv", "film", "pass_uv", "int"),
    ("KernelData_film_pass_object_id", "film", "pass_object_id", "int"),
    ("KernelData_film_pass_material_id", "film", "pass_material_id", "int"),
    ("KernelData_film_pass_diffuse_color", "film", "pass_diffuse_color", "int"),
    ("KernelData_film_pass_glossy_color", "film", "pass_glossy_color", "int"),
    ("KernelData_film_pass_transmission_color", "film", "pass_transmission_color", "int"),
    ("KernelData_film_pass_diffuse_indirect", "film", "pass_diffuse_indirect", "int"),
    ("KernelData_film_pass_glossy_indirect", "film", "pass_glossy_indirect", "int"),
    ("KernelData_film_pass_transmission_indirect", "film", "pass_transmission_indirect", "int"),
    ("KernelData_film_pass_volume_indirect", "film", "pass_volume_indirect", "int"),
    ("KernelData_film_pass_diffuse_direct", "film", "pass_diffuse_direct", "int"),
    ("KernelData_film_pass_glossy_direct", "film", "pass_glossy_direct", "int"),
    ("KernelData_film_pass_transmission_direct", "film", "pass_transmission_direct", "int"),
    ("KernelData_film_pass_volume_direct", "film", "pass_volume_direct", "int"),
    ("KernelData_film_pass_volume_scatter", "film", "pass_volume_scatter", "int"),
    ("KernelData_film_pass_volume_scatter_denoised", "film", "pass_volume_scatter_denoised", "int"),
    ("KernelData_film_pass_volume_transmit", "film", "pass_volume_transmit", "int"),
    ("KernelData_film_pass_volume_transmit_denoised", "film", "pass_volume_transmit_denoised", "int"),
    ("KernelData_film_pass_volume_majorant", "film", "pass_volume_majorant", "int"),
    ("KernelData_film_pass_volume_majorant_sample_count", "film", "pass_volume_majorant_sample_count", "int"),
    ("KernelData_film_pass_emission", "film", "pass_emission", "int"),
    ("KernelData_film_pass_background", "film", "pass_background", "int"),
    ("KernelData_film_pass_ao", "film", "pass_ao", "int"),
    ("KernelData_film_pass_alpha_threshold", "film", "pass_alpha_threshold", "float"),
    ("KernelData_film_pass_shadow_catcher", "film", "pass_shadow_catcher", "int"),
    ("KernelData_film_pass_shadow_catcher_sample_count", "film", "pass_shadow_catcher_sample_count", "int"),
    ("KernelData_film_pass_shadow_catcher_matte", "film", "pass_shadow_catcher_matte", "int"),
    ("KernelData_film_pass_render_time", "film", "pass_render_time", "int"),
    ("KernelData_film_cryptomatte_passes", "film", "cryptomatte_passes", "int"),
    ("KernelData_film_cryptomatte_depth", "film", "cryptomatte_depth", "int"),
    ("KernelData_film_pass_cryptomatte", "film", "pass_cryptomatte", "int"),
    ("KernelData_film_pass_adaptive_aux_buffer", "film", "pass_adaptive_aux_buffer", "int"),
    ("KernelData_film_pass_sample_count", "film", "pass_sample_count", "int"),
    ("KernelData_film_pass_mist", "film", "pass_mist", "int"),
    ("KernelData_film_mist_start", "film", "mist_start", "float"),
    ("KernelData_film_mist_inv_depth", "film", "mist_inv_depth", "float"),
    ("KernelData_film_mist_falloff", "film", "mist_falloff", "float"),
    ("KernelData_film_pass_denoising_albedo", "film", "pass_denoising_albedo", "int"),
    ("KernelData_film_pass_denoising_specular_albedo", "film", "pass_denoising_specular_albedo", "int"),
    ("KernelData_film_pass_denoising_normal", "film", "pass_denoising_normal", "int"),
    ("KernelData_film_pass_denoising_roughness", "film", "pass_denoising_roughness", "int"),
    ("KernelData_film_pass_denoising_depth", "film", "pass_denoising_depth", "int"),
    ("KernelData_film_pass_denoising_backward_motion", "film", "pass_denoising_backward_motion", "int"),
    ("KernelData_film_pass_denoising_specular_motion", "film", "pass_denoising_specular_motion", "int"),
    ("KernelData_film_denoising_pass_options_flag", "film", "denoising_pass_options_flag", "int"),
    ("KernelData_film_pass_aov_color", "film", "pass_aov_color", "int"),
    ("KernelData_film_pass_aov_value", "film", "pass_aov_value", "int"),
    ("KernelData_film_pass_lightgroup", "film", "pass_lightgroup", "int"),
    ("KernelData_film_pass_bake_primitive", "film", "pass_bake_primitive", "int"),
    ("KernelData_film_pass_bake_seed", "film", "pass_bake_seed", "int"),
    ("KernelData_film_pass_bake_differential", "film", "pass_bake_differential", "int"),
    ("KernelData_film_use_approximate_shadow_catcher", "film", "use_approximate_shadow_catcher", "int"),
    ("KernelData_film_pass_guiding_color", "film", "pass_guiding_color", "int"),
    ("KernelData_film_pass_guiding_probability", "film", "pass_guiding_probability", "int"),
    ("KernelData_film_pass_guiding_avg_roughness", "film", "pass_guiding_avg_roughness", "int"),
    ("KernelData_film_pad1", "film", "pad1", "int"),
    ("KernelData_integrator_use_direct_light", "integrator", "use_direct_light", "int"),
    ("KernelData_integrator_use_light_mis", "integrator", "use_light_mis", "int"),
    ("KernelData_integrator_use_light_tree", "integrator", "use_light_tree", "int"),
    ("KernelData_integrator_num_lights", "integrator", "num_lights", "int"),
    ("KernelData_integrator_num_distant_lights", "integrator", "num_distant_lights", "int"),
    ("KernelData_integrator_num_background_lights", "integrator", "num_background_lights", "int"),
    ("KernelData_integrator_num_portals", "integrator", "num_portals", "int"),
    ("KernelData_integrator_portal_offset", "integrator", "portal_offset", "int"),
    ("KernelData_integrator_num_distribution", "integrator", "num_distribution", "int"),
    ("KernelData_integrator_distribution_pdf_triangles", "integrator", "distribution_pdf_triangles", "float"),
    ("KernelData_integrator_distribution_pdf_lights", "integrator", "distribution_pdf_lights", "float"),
    ("KernelData_integrator_light_inv_rr_threshold", "integrator", "light_inv_rr_threshold", "float"),
    ("KernelData_integrator_min_bounce", "integrator", "min_bounce", "int"),
    ("KernelData_integrator_max_bounce", "integrator", "max_bounce", "int"),
    ("KernelData_integrator_max_diffuse_bounce", "integrator", "max_diffuse_bounce", "int"),
    ("KernelData_integrator_max_glossy_bounce", "integrator", "max_glossy_bounce", "int"),
    ("KernelData_integrator_max_transmission_bounce", "integrator", "max_transmission_bounce", "int"),
    ("KernelData_integrator_max_volume_bounce", "integrator", "max_volume_bounce", "int"),
    ("KernelData_integrator_ao_bounces", "integrator", "ao_bounces", "int"),
    ("KernelData_integrator_ao_bounces_distance", "integrator", "ao_bounces_distance", "float"),
    ("KernelData_integrator_ao_bounces_factor", "integrator", "ao_bounces_factor", "float"),
    ("KernelData_integrator_ao_additive_factor", "integrator", "ao_additive_factor", "float"),
    ("KernelData_integrator_transparent_min_bounce", "integrator", "transparent_min_bounce", "int"),
    ("KernelData_integrator_transparent_max_bounce", "integrator", "transparent_max_bounce", "int"),
    ("KernelData_integrator_transparent_shadows", "integrator", "transparent_shadows", "int"),
    ("KernelData_integrator_caustics_reflective", "integrator", "caustics_reflective", "int"),
    ("KernelData_integrator_caustics_refractive", "integrator", "caustics_refractive", "int"),
    ("KernelData_integrator_filter_glossy", "integrator", "filter_glossy", "float"),
    ("KernelData_integrator_differential_widen_scale", "integrator", "differential_widen_scale", "float"),
    ("KernelData_integrator_seed", "integrator", "seed", "int"),
    ("KernelData_integrator_sample_clamp_direct", "integrator", "sample_clamp_direct", "float"),
    ("KernelData_integrator_sample_clamp_indirect", "integrator", "sample_clamp_indirect", "float"),
    ("KernelData_integrator_use_caustics", "integrator", "use_caustics", "int"),
    ("KernelData_integrator_sampling_pattern", "integrator", "sampling_pattern", "int"),
    ("KernelData_integrator_scrambling_distance", "integrator", "scrambling_distance", "float"),
    ("KernelData_integrator_tabulated_sobol_sequence_size", "integrator", "tabulated_sobol_sequence_size", "int"),
    ("KernelData_integrator_sobol_index_mask", "integrator", "sobol_index_mask", "int"),
    ("KernelData_integrator_blue_noise_sequence_length", "integrator", "blue_noise_sequence_length", "int"),
    ("KernelData_integrator_use_volumes", "integrator", "use_volumes", "int"),
    ("KernelData_integrator_volume_ray_marching", "integrator", "volume_ray_marching", "int"),
    ("KernelData_integrator_volume_max_steps", "integrator", "volume_max_steps", "int"),
    ("KernelData_integrator_has_shadow_catcher", "integrator", "has_shadow_catcher", "int"),
    ("KernelData_integrator_filter_closures", "integrator", "filter_closures", "int"),
    ("KernelData_integrator_direct_light_sampling_type", "integrator", "direct_light_sampling_type", "int"),
    ("KernelData_integrator_surface_guiding_probability", "integrator", "surface_guiding_probability", "float"),
    ("KernelData_integrator_volume_guiding_probability", "integrator", "volume_guiding_probability", "float"),
    ("KernelData_integrator_guiding_distribution_type", "integrator", "guiding_distribution_type", "int"),
    ("KernelData_integrator_guiding_directional_sampling_type", "integrator", "guiding_directional_sampling_type", "int"),
    ("KernelData_integrator_guiding_roughness_threshold", "integrator", "guiding_roughness_threshold", "float"),
    ("KernelData_integrator_use_guiding", "integrator", "use_guiding", "int"),
    ("KernelData_integrator_train_guiding", "integrator", "train_guiding", "int"),
    ("KernelData_integrator_use_surface_guiding", "integrator", "use_surface_guiding", "int"),
    ("KernelData_integrator_use_volume_guiding", "integrator", "use_volume_guiding", "int"),
    ("KernelData_integrator_use_guiding_direct_light", "integrator", "use_guiding_direct_light", "int"),
    ("KernelData_integrator_use_guiding_mis_weights", "integrator", "use_guiding_mis_weights", "int"),
    ("KernelData_integrator_pad1", "integrator", "pad1", "int"),
    ("KernelData_integrator_pixel_jitter", "integrator", "pixel_jitter", "float2"),
    ("KernelData_image_mip_bias", "image", "mip_bias", "float"),
    ("KernelData_image_pad1", "image", "pad1", "int"),
    ("KernelData_image_pad2", "image", "pad2", "int"),
    ("KernelData_image_pad3", "image", "pad3", "int"),
    ("KernelData_svm_usage_type", "svm_usage", "type", "int"),
];
pub fn kernel_features_index() -> usize { FUNCTION_CONSTANTS.len() + 1 }
pub fn index_of(parent: &str, name: &str) -> Option<usize> {
    FUNCTION_CONSTANTS.iter().position(|(_, p, n, _)| *p == parent && *n == name)
        .map(|i| i + 1)
}
pub fn constant_name(parent: &str, name: &str) -> String {
    format!("kernel_data_{parent}_{name}")
}
#[derive(Clone, Debug, Default)]
pub struct FunctionConstantValues { pub values: std::collections::BTreeMap<usize, u64> }
impl FunctionConstantValues {
    pub fn set(&mut self, parent: &str, name: &str, value: u64) -> bool {
        match index_of(parent, name) {
            Some(i) => { self.values.insert(i, value); true } None => false }
    }
    pub fn get(&self, parent: &str, name: &str) -> Option<u64> {
        index_of(parent, name).and_then(|i| self.values.get(&i).copied())
    }
    pub fn set_kernel_features(&mut self, features: u64) {
        self.values.insert(kernel_features_index(), features);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn indices() {
        assert_eq!(index_of("background", "sun"), Some(1));
        assert!(kernel_features_index() > FUNCTION_CONSTANTS.len());
        let mut v = FunctionConstantValues::default();
        assert!(v.set("integrator", "max_bounce", 12));
        assert_eq!(v.get("integrator", "max_bounce"), Some(12));
        assert!(!v.set("integrator", "bogus", 1));
    }
}
