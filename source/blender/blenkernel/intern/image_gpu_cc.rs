//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/image_gpu.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/image_gpu.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 895;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] PackTile
// - [ ] ImageLoadError
// - [ ] image_udim_gpu_cache_get
// - [ ] image_udim_gpu_ibuf_get
// - [ ] image_udim_gpu_ibuf_ensure
// - [ ] image_udim_gpu_ibuf_remove
// - [ ] BKE_image_has_gpu_texture
// - [ ] BKE_image_has_gpu_texture_premultiplied_alpha
// - [ ] is_over_resolution_limit
// - [ ] smaller_power_of_2_limit
// - [ ] gpu_texture_create_tile_mapping
// - [ ] compare_packtile
// - [ ] gpu_texture_create_tile_array
// - [ ] image_cache_free_inactive_frame_gpu_textures
// - [ ] image_gpu_error_imbuf_ensure
// - [ ] image_gpu_log_load_error_once
// - [ ] image_gpu_clear_load_error
// - [ ] BKE_image_free_gpu_fallback
// - [ ] image_gpu_atlas_try_partial_update
// - [ ] image_get_gpu_texture_tiled
// - [ ] image_gpu_texture_fits_full_resolution
// - [ ] image_get_gpu_texture_single
// - [ ] image_get_gpu_texture
// - [ ] BKE_image_acquire_gpu_texture
// - [ ] BKE_image_assign_gpu_texture
// - [ ] BKE_image_acquire_gpu_viewer_texture
// - [ ] BKE_image_acquire_gpu_material_texture
// - [ ] BKE_image_has_gpu_material_texture
// - [ ] BKE_image_ensure_gpu_material_texture
