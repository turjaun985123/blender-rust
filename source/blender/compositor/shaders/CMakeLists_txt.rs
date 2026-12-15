//! Build manifest of compositor shader sources and include paths.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/shaders/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 151;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const INC_GLSL: &[&str] = &[
    ".",
    "..",
    "./library",
    "../../gpu",
    "../../gpu/intern",
    "../../gpu/shaders",
    "../../gpu/shaders/common",
    "../../gpu/shaders/compat",
    "../../gpu/shaders/infos",
    "../../gpu/shaders/nodes",
];

pub const SRC_GLSL_COMP: &[&str] = &[
    "compositor_alpha_crop.glsl",
    "compositor_bilateral_blur.glsl",
    "compositor_bokeh_blur_variable_size.glsl",
    "compositor_bokeh_blur.glsl",
    "compositor_bokeh_image.glsl",
    "compositor_box_mask.glsl",
    "compositor_compute_preview.glsl",
    "compositor_convert.glsl",
    "compositor_cryptomatte_image.glsl",
    "compositor_cryptomatte_matte.glsl",
    "compositor_cryptomatte_pick.glsl",
    "compositor_defocus_blur.glsl",
    "compositor_defocus_radius_from_depth.glsl",
    "compositor_defocus_radius_from_scale.glsl",
    "compositor_deriche_gaussian_blur_sum.glsl",
    "compositor_deriche_gaussian_blur.glsl",
    "compositor_despeckle.glsl",
    "compositor_directional_blur.glsl",
    "compositor_displace_anisotropic.glsl",
    "compositor_displace.glsl",
    "compositor_double_edge_mask_compute_boundary.glsl",
    "compositor_double_edge_mask_compute_gradient.glsl",
    "compositor_edge_filter.glsl",
    "compositor_ellipse_mask.glsl",
    "compositor_filter.glsl",
    "compositor_flip.glsl",
    "compositor_gamma_correct.glsl",
    "compositor_glare_bloom_downsample.glsl",
    "compositor_glare_bloom_upsample.glsl",
    "compositor_glare_ghost_accumulate.glsl",
    "compositor_glare_ghost_base.glsl",
    "compositor_glare_highlights.glsl",
    "compositor_glare_kernel_downsample.glsl",
    "compositor_glare_mix.glsl",
    "compositor_glare_simple_star_anti_diagonal_pass.glsl",
    "compositor_glare_simple_star_diagonal_pass.glsl",
    "compositor_glare_simple_star_horizontal_pass.glsl",
    "compositor_glare_simple_star_vertical_pass.glsl",
    "compositor_glare_streaks_accumulate.glsl",
    "compositor_glare_streaks_filter.glsl",
    "compositor_glare_sun_beams.glsl",
    "compositor_glare_write_glare_output.glsl",
    "compositor_glare_write_highlights_output.glsl",
    "compositor_horizontal_lens_distortion.glsl",
    "compositor_id_mask.glsl",
    "compositor_image_coordinates_normalized.glsl",
    "compositor_image_coordinates_pixel.glsl",
    "compositor_image_coordinates_uniform.glsl",
    "compositor_image_crop.glsl",
    "compositor_inpaint_compute_boundary.glsl",
    "compositor_inpaint_compute_region.glsl",
    "compositor_inpaint_fill_region.glsl",
    "compositor_jump_flooding.glsl",
    "compositor_keying_compute_image.glsl",
    "compositor_keying_compute_matte.glsl",
    "compositor_keying_extract_chroma.glsl",
    "compositor_keying_replace_chroma.glsl",
    "compositor_keying_screen.glsl",
    "compositor_keying_tweak_matte.glsl",
    "compositor_kuwahara_anisotropic_compute_structure_tensor.glsl",
    "compositor_kuwahara_anisotropic.glsl",
    "compositor_kuwahara_classic.glsl",
    "compositor_map_uv_anisotropic.glsl",
    "compositor_map_uv.glsl",
    "compositor_mask_to_sdf_compute_boundary.glsl",
    "compositor_mask_to_sdf_compute_distance.glsl",
    "compositor_morphological_blur.glsl",
    "compositor_morphological_distance_feather.glsl",
    "compositor_morphological_distance_threshold.glsl",
    "compositor_morphological_distance_threshold_seeds.glsl",
    "compositor_morphological_distance.glsl",
    "compositor_morphological_step.glsl",
    "compositor_motion_blur_max_velocity_dilate.glsl",
    "compositor_motion_blur.glsl",
    "compositor_movie_distortion.glsl",
    "compositor_normalize.glsl",
    "compositor_pad.glsl",
    "compositor_parallel_reduction.glsl",
    "compositor_pixelate.glsl",
    "compositor_plane_deform_anisotropic.glsl",
    "compositor_plane_deform_mask.glsl",
    "compositor_plane_deform_motion_blur_mask.glsl",
    "compositor_plane_deform_motion_blur.glsl",
    "compositor_plane_deform.glsl",
    "compositor_premultiply_alpha.glsl",
    "compositor_radial_lens_distortion.glsl",
    "compositor_realize_on_domain.glsl",
    "compositor_relative_to_pixel_float.glsl",
    "compositor_relative_to_pixel_float_per_dimension.glsl",
    "compositor_relative_to_pixel_vector.glsl",
    "compositor_sample_pixel.glsl",
    "compositor_scale_variable.glsl",
    "compositor_smaa_blending_weight_calculation.glsl",
    "compositor_smaa_edge_detection.glsl",
    "compositor_smaa_neighborhood_blending.glsl",
    "compositor_split.glsl",
    "compositor_summed_area_table_compute_complete_blocks.glsl",
    "compositor_summed_area_table_compute_complete_x_prologues.glsl",
    "compositor_summed_area_table_compute_complete_y_prologues.glsl",
    "compositor_summed_area_table_compute_incomplete_prologues.glsl",
    "compositor_symmetric_blur_variable_size.glsl",
    "compositor_symmetric_blur.glsl",
    "compositor_symmetric_separable_blur_variable_size.glsl",
    "compositor_symmetric_separable_blur.glsl",
    "compositor_tone_map_photoreceptor.glsl",
    "compositor_tone_map_simple.glsl",
    "compositor_translate_wrapped.glsl",
    "compositor_van_vliet_gaussian_blur_sum.glsl",
    "compositor_van_vliet_gaussian_blur.glsl",
    "compositor_write_output.glsl",
    "compositor_z_combine_compute_mask.glsl",
    "compositor_z_combine_from_mask_depth.glsl",
    "compositor_z_combine_from_mask_image.glsl",
    "compositor_z_combine_simple_depth.glsl",
    "compositor_z_combine_simple_image.glsl",
];

pub const SRC_GLSL_LIB: &[&str] = &[
    "library/gpu_shader_compositor_texture_utilities.glsl",
];

pub const SRC_BSL: &[&str] = &[
    "bsl_shader_linting.cc",
];

/// All shader source files named by the manifest, deduplicated in order.
pub fn all_shader_sources() -> Vec<&'static str> {
    let mut seen: Vec<&'static str> = Vec::new();
    for list in [SRC_GLSL_COMP, SRC_GLSL_LIB, SRC_BSL] {
        for item in list {
            if !seen.contains(item) { seen.push(item); }
        }
    }
    seen
}

/// Whether the manifest lists the given shader file.
pub fn lists_shader(name: &str) -> bool {
    all_shader_sources().contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_nonempty() {
        assert!(!all_shader_sources().is_empty());
        assert!(lists_shader(all_shader_sources()[0]));
        assert!(!lists_shader("compositor_no_such_shader.glsl"));
    }
}
