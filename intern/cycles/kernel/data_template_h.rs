//! Rust port of upstream Blender file `intern/cycles/kernel/data_template.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/data_template.h";
pub const ORIGINAL_LINES: u32 = 268;
pub const STATUS: &str = "written-partial: SVM node-type members come from svm/node_types_template.h include, modelled as generated names only";

/// One KERNEL_STRUCT_MEMBER of KernelData. `specialize` is false for
/// members preceded by KERNEL_STRUCT_MEMBER_DONT_SPECIALIZE (seed, Sobol).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub parent: &'static str, pub struct_name: &'static str,
    pub type_name: &'static str, pub name: &'static str, pub specialize: bool,
}
pub const MEMBERS: &[Member] = &[
    Member { parent: "parent", struct_name: "name", type_name: "type", name: "name", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "float4", name: "sun", specialize: false },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "int", name: "use_sun_guiding", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "int", name: "surface_shader", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "int", name: "volume_shader", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "int", name: "transparent", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "float", name: "transparent_roughness_squared_threshold", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "float", name: "sun_weight", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "float", name: "map_weight", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "float", name: "portal_weight", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "int", name: "map_res_x", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "int", name: "map_res_y", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "float", name: "map_dD", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "int", name: "use_mis", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "int", name: "lightgroup", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "int", name: "object_index", specialize: true },
    Member { parent: "background", struct_name: "KernelBackground", type_name: "int", name: "pad1", specialize: true },
    Member { parent: "bvh", struct_name: "KernelBVH", type_name: "int", name: "root", specialize: true },
    Member { parent: "bvh", struct_name: "KernelBVH", type_name: "int", name: "have_motion", specialize: true },
    Member { parent: "bvh", struct_name: "KernelBVH", type_name: "int", name: "have_curves", specialize: true },
    Member { parent: "bvh", struct_name: "KernelBVH", type_name: "int", name: "have_points", specialize: true },
    Member { parent: "bvh", struct_name: "KernelBVH", type_name: "int", name: "have_volumes", specialize: true },
    Member { parent: "bvh", struct_name: "KernelBVH", type_name: "int", name: "bvh_layout", specialize: true },
    Member { parent: "bvh", struct_name: "KernelBVH", type_name: "int", name: "use_bvh_steps", specialize: true },
    Member { parent: "bvh", struct_name: "KernelBVH", type_name: "int", name: "curve_subdivisions", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "float4", name: "xyz_to_r", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "float4", name: "xyz_to_g", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "float4", name: "xyz_to_b", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "float4", name: "rgb_to_y", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "float4", name: "white_xyz", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "float4", name: "rec709_to_r", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "float4", name: "rec709_to_g", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "float4", name: "rec709_to_b", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "is_rec709", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "float", name: "exposure", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_flag", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "denoising_pass_flag", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "light_pass_flag", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_stride", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_combined", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_depth", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_position", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_normal", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_roughness", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_motion", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_motion_weight", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_uv", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_object_id", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_material_id", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_diffuse_color", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_glossy_color", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_transmission_color", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_diffuse_indirect", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_glossy_indirect", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_transmission_indirect", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_volume_indirect", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_diffuse_direct", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_glossy_direct", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_transmission_direct", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_volume_direct", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_volume_scatter", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_volume_scatter_denoised", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_volume_transmit", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_volume_transmit_denoised", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_volume_majorant", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_volume_majorant_sample_count", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_emission", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_background", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_ao", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "float", name: "pass_alpha_threshold", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_shadow_catcher", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_shadow_catcher_sample_count", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_shadow_catcher_matte", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_render_time", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "cryptomatte_passes", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "cryptomatte_depth", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_cryptomatte", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_adaptive_aux_buffer", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_sample_count", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_mist", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "float", name: "mist_start", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "float", name: "mist_inv_depth", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "float", name: "mist_falloff", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_denoising_albedo", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_denoising_specular_albedo", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_denoising_normal", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_denoising_roughness", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_denoising_depth", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_denoising_backward_motion", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_denoising_specular_motion", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "denoising_pass_options_flag", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_aov_color", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_aov_value", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_lightgroup", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_bake_primitive", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_bake_seed", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_bake_differential", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "use_approximate_shadow_catcher", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_guiding_color", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_guiding_probability", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pass_guiding_avg_roughness", specialize: true },
    Member { parent: "film", struct_name: "KernelFilm", type_name: "int", name: "pad1", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "use_direct_light", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "use_light_mis", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "use_light_tree", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "num_lights", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "num_distant_lights", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "num_background_lights", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "num_portals", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "portal_offset", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "num_distribution", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float", name: "distribution_pdf_triangles", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float", name: "distribution_pdf_lights", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float", name: "light_inv_rr_threshold", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "min_bounce", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "max_bounce", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "max_diffuse_bounce", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "max_glossy_bounce", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "max_transmission_bounce", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "max_volume_bounce", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "ao_bounces", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float", name: "ao_bounces_distance", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float", name: "ao_bounces_factor", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float", name: "ao_additive_factor", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "transparent_min_bounce", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "transparent_max_bounce", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "transparent_shadows", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "caustics_reflective", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "caustics_refractive", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float", name: "filter_glossy", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float", name: "differential_widen_scale", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "seed", specialize: false },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float", name: "sample_clamp_direct", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float", name: "sample_clamp_indirect", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "use_caustics", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "sampling_pattern", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float", name: "scrambling_distance", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "tabulated_sobol_sequence_size", specialize: false },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "sobol_index_mask", specialize: false },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "blue_noise_sequence_length", specialize: false },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "use_volumes", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "volume_ray_marching", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "volume_max_steps", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "has_shadow_catcher", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "filter_closures", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "direct_light_sampling_type", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float", name: "surface_guiding_probability", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float", name: "volume_guiding_probability", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "guiding_distribution_type", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "guiding_directional_sampling_type", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float", name: "guiding_roughness_threshold", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "use_guiding", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "train_guiding", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "use_surface_guiding", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "use_volume_guiding", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "use_guiding_direct_light", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "use_guiding_mis_weights", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "int", name: "pad1", specialize: true },
    Member { parent: "integrator", struct_name: "KernelIntegrator", type_name: "float2", name: "pixel_jitter", specialize: true },
    Member { parent: "image", struct_name: "KernelImage", type_name: "float", name: "mip_bias", specialize: true },
    Member { parent: "image", struct_name: "KernelImage", type_name: "int", name: "pad1", specialize: true },
    Member { parent: "image", struct_name: "KernelImage", type_name: "int", name: "pad2", specialize: true },
    Member { parent: "image", struct_name: "KernelImage", type_name: "int", name: "pad3", specialize: true },
    Member { parent: "svm_usage", struct_name: "KernelSVMUsage", type_name: "int", name: "type", specialize: true },
];
pub fn type_size(type_name: &str) -> usize {
    match type_name { "float" | "int" => 4, "float2" => 8, "float4" => 16, _ => 4 }
}
pub fn type_align(type_name: &str) -> usize { type_size(type_name).min(16) }
fn align_up(v: usize, a: usize) -> usize { (v + a - 1) / a * a }
/// Byte offset of a member inside its parent struct, C layout rules.
pub fn member_offset(parent: &str, name: &str) -> Option<usize> {
    let mut off = 0usize;
    for m in MEMBERS.iter().filter(|m| m.parent == parent) {
        off = align_up(off, type_align(m.type_name));
        if m.name == name { return Some(off); }
        off += type_size(m.type_name);
    }
    None
}
pub fn struct_size(parent: &str) -> usize {
    let mut off = 0usize; let mut max_align = 1usize;
    for m in MEMBERS.iter().filter(|m| m.parent == parent) {
        max_align = max_align.max(type_align(m.type_name));
        off = align_up(off, type_align(m.type_name)) + type_size(m.type_name);
    }
    align_up(off, max_align)
}
pub fn parents() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for m in MEMBERS { if !out.contains(&m.parent) { out.push(m.parent); } }
    out
}
pub fn members_of(parent: &str) -> Vec<&'static Member> {
    MEMBERS.iter().filter(|m| m.parent == parent).collect()
}
pub fn find(parent: &str, name: &str) -> Option<&'static Member> {
    MEMBERS.iter().find(|m| m.parent == parent && m.name == name)
}
/// Members eligible for shader specialization constants.
pub fn specializable() -> impl Iterator<Item = &'static Member> {
    MEMBERS.iter().filter(|m| m.specialize)
}
/// SVM usage members are generated from node types (with _DERIVATIVE twins).
pub fn svm_member_names(node_types: &[&str], with_derivative: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = node_types.iter().map(|s| s.to_string()).collect();
    for t in with_derivative { out.push(t.to_string()); out.push(format!("{t}_DERIVATIVE")); }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn layout_and_specialization() {
        assert_eq!(member_offset("background", "sun"), Some(0));
        assert_eq!(member_offset("background", "use_sun_guiding"), Some(16));
        assert!(struct_size("film") > struct_size("image"));
        assert!(!find("integrator", "seed").unwrap().specialize);
        assert!(find("integrator", "max_bounce").unwrap().specialize);
        assert!(parents().contains(&"integrator"));
        assert_eq!(svm_member_names(&["A"], &["B"]), vec!["A", "B", "B_DERIVATIVE"]);
    }
}
