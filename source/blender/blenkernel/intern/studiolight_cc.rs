//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/studiolight.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/studiolight.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1038;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] studiolight_free_image_buffers
// - [ ] studiolight_free_gpu_textures
// - [ ] studiolight_free
// - [ ] studiolight_free_temp_resources
// - [ ] studiolight_create
// - [ ] studiolight_load_solid_light
// - [ ] studiolight_write_solid_light
// - [ ] direction_to_equirect
// - [ ] studiolight_read_matcap_pass
// - [ ] studiolight_load_equirect_image
// - [ ] studiolight_create_equirect_radiance_gputexture
// - [ ] studiolight_create_matcap_gputexture
// - [ ] studiolight_create_matcap_diffuse_gputexture
// - [ ] studiolight_create_matcap_specular_gputexture
// - [ ] studiolight_calculate_radiance
// - [ ] area_element
// - [ ] brdf_approx
// - [ ] wrapped_lighting
// - [ ] blinn_specular
// - [ ] studiolight_lights_eval
// - [ ] studiolight_add_file
// - [ ] studiolight_add_files_from_datafolder
// - [ ] studiolight_flag_cmp_order
// - [ ] studiolight_cmp
// - [ ] alpha_circle_mask
// - [ ] sphere_normal_from_uv
// - [ ] studiolight_radiance_preview
// - [ ] studiolight_matcap_preview
// - [ ] studiolight_irradiance_preview
