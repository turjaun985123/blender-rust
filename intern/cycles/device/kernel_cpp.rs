//! Rust port of `intern/cycles/device/kernel.cpp`: the device-kernel
//! name table and the shading / intersection / GPU-function
//! classification of each kernel.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/kernel.cpp";
pub const ORIGINAL_LINES: u32 = 238;
pub const STATUS: &str = "written";

/// Every device kernel's string name, in ordinal order: integrator,
/// path-array management, shader evaluation, film conversion (each
/// variant plus its half-rgba form), adaptive sampling, denoising
/// filters, volume guiding, cryptomatte, and the prefix sum.
pub const KERNEL_NAMES: [&str; 80] = [
    "integrator_init_from_camera",
    "integrator_init_from_bake",
    "integrator_intersect_closest",
    "integrator_intersect_shadow",
    "integrator_intersect_subsurface",
    "integrator_intersect_volume_stack",
    "integrator_intersect_dedicated_light",
    "integrator_intersect_mnee",
    "integrator_shade_background",
    "integrator_shade_light_nee",
    "integrator_shade_light_forward",
    "integrator_shade_surface",
    "integrator_shade_surface_raytrace",
    "integrator_shade_volume",
    "integrator_shade_volume_ray_marching",
    "integrator_shade_shadow",
    "integrator_shade_dedicated_light",
    "integrator_shadow_path_mnee_pending",
    "integrator_megakernel",
    "integrator_queued_paths_array",
    "integrator_queued_shadow_paths_array",
    "integrator_active_paths_array",
    "integrator_terminated_paths_array",
    "integrator_sorted_paths_array",
    "integrator_sort_bucket_pass",
    "integrator_sort_write_pass",
    "integrator_compact_paths_array",
    "integrator_compact_states",
    "integrator_terminated_shadow_paths_array",
    "integrator_compact_shadow_paths_array",
    "integrator_compact_shadow_states",
    "integrator_reset",
    "integrator_shadow_catcher_count_possible_splits",
    "shader_eval_displace",
    "shader_eval_background",
    "shader_eval_curve_shadow_transparency",
    "shader_eval_volume_density",
    "film_convert_depth",
    "film_convert_depth_half_rgba",
    "film_convert_mist",
    "film_convert_mist_half_rgba",
    "film_convert_volume_majorant",
    "film_convert_volume_majorant_half_rgba",
    "film_convert_sample_count",
    "film_convert_sample_count_half_rgba",
    "film_convert_float",
    "film_convert_float_half_rgba",
    "film_convert_light_path",
    "film_convert_light_path_half_rgba",
    "film_convert_rgbe",
    "film_convert_rgbe_half_rgba",
    "film_convert_float3",
    "film_convert_float3_half_rgba",
    "film_convert_motion",
    "film_convert_motion_half_rgba",
    "film_convert_cryptomatte",
    "film_convert_cryptomatte_half_rgba",
    "film_convert_shadow_catcher",
    "film_convert_shadow_catcher_half_rgba",
    "film_convert_shadow_catcher_matte_with_shadow",
    "film_convert_shadow_catcher_matte_with_shadow_half_rgba",
    "film_convert_combined",
    "film_convert_combined_half_rgba",
    "film_convert_float4",
    "film_convert_float4_half_rgba",
    "adaptive_sampling_convergence_check",
    "adaptive_sampling_filter_x",
    "adaptive_sampling_filter_y",
    "filter_guiding_preprocess",
    "filter_guiding_preprocess_to_surface",
    "filter_guiding_set_fake_albedo",
    "filter_color_preprocess",
    "filter_color_preprocess_to_surface",
    "filter_color_postprocess",
    "filter_color_postprocess_from_surface",
    "filter_color_flip_y",
    "volume_guiding_filter_x",
    "volume_guiding_filter_y",
    "cryptomatte_postprocess",
    "prefix_sum",
];

pub const DEVICE_KERNEL_NUM: usize = KERNEL_NAMES.len();

/// Name for a kernel ordinal; out-of-range yields the same fallback
/// string the original returns after its fatal log.
pub fn device_kernel_as_string(kernel: usize) -> &'static str {
    KERNEL_NAMES.get(kernel).copied().unwrap_or("UNKNOWN")
}

pub fn kernel_ordinal(name: &str) -> Option<usize> {
    KERNEL_NAMES.iter().position(|n| *n == name)
}

/// Kernels that evaluate shaders (and so need the shading kernel
/// features / SVM machinery).
pub const SHADING_KERNELS: [&str; 13] = [
    "integrator_shade_background",
    "integrator_shade_light_nee",
    "integrator_shade_light_forward",
    "integrator_shade_surface",
    "integrator_shade_surface_raytrace",
    "integrator_shade_volume",
    "integrator_shade_volume_ray_marching",
    "integrator_shade_shadow",
    "integrator_shade_dedicated_light",
    "shader_eval_displace",
    "shader_eval_background",
    "shader_eval_curve_shadow_transparency",
    "shader_eval_volume_density",
];

/// Kernels that trace rays against the BVH. The raytrace shading
/// kernel is in both sets.
pub const INTERSECTION_KERNELS: [&str; 7] = [
    "integrator_intersect_closest",
    "integrator_intersect_shadow",
    "integrator_intersect_subsurface",
    "integrator_intersect_volume_stack",
    "integrator_intersect_dedicated_light",
    "integrator_intersect_mnee",
    "integrator_shade_surface_raytrace",
];

pub fn device_kernel_has_shading(kernel: usize) -> bool {
    SHADING_KERNELS.contains(&device_kernel_as_string(kernel))
}

pub fn device_kernel_has_intersection(kernel: usize) -> bool {
    INTERSECTION_KERNELS.contains(&device_kernel_as_string(kernel))
}

/// Every kernel has a GPU function except the megakernel (a CPU-side
/// concept) and the MNEE pending pass.
pub fn device_kernel_has_gpu_function(kernel: usize) -> bool {
    !matches!(
        device_kernel_as_string(kernel),
        "integrator_megakernel" | "integrator_shadow_path_mnee_pending"
    )
}

/// Space-separated names of the kernels set in a mask given as
/// ordinals, in ascending order.
pub fn device_kernel_mask_as_string(mut ordinals: Vec<usize>) -> String {
    ordinals.sort_unstable();
    ordinals.dedup();
    ordinals
        .iter()
        .map(|&i| device_kernel_as_string(i))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn name_table() {
        assert_eq!(DEVICE_KERNEL_NUM, 80);
        assert_eq!(device_kernel_as_string(0), "integrator_init_from_camera");
        assert_eq!(device_kernel_as_string(79), "prefix_sum");
        assert_eq!(device_kernel_as_string(80), "UNKNOWN");
        assert_eq!(kernel_ordinal("integrator_megakernel"), Some(18));
        // Film variants come in plain/half-rgba pairs.
        let depth = kernel_ordinal("film_convert_depth").unwrap();
        assert_eq!(device_kernel_as_string(depth + 1), "film_convert_depth_half_rgba");
    }
    #[test]
    fn classification() {
        let raytrace = kernel_ordinal("integrator_shade_surface_raytrace").unwrap();
        assert!(device_kernel_has_shading(raytrace));
        assert!(device_kernel_has_intersection(raytrace));
        let closest = kernel_ordinal("integrator_intersect_closest").unwrap();
        assert!(device_kernel_has_intersection(closest));
        assert!(!device_kernel_has_shading(closest));
        assert!(!device_kernel_has_gpu_function(kernel_ordinal("integrator_megakernel").unwrap()));
        assert!(device_kernel_has_gpu_function(closest));
        assert_eq!(
            device_kernel_mask_as_string(vec![2, 0, 2]),
            "integrator_init_from_camera integrator_intersect_closest"
        );
        assert_eq!(device_kernel_mask_as_string(vec![]), "");
    }
}
