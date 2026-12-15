//! Scaffold stub for upstream Blender file `intern/cycles/kernel/film/light_passes.h`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/film/light_passes.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 700;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] bsdf_eval_init
// - [ ] bsdf_eval_accum
// - [ ] bsdf_eval_is_zero
// - [ ] bsdf_eval_mul
// - [ ] bsdf_eval_sum
// - [ ] bsdf_eval_pass_diffuse_weight
// - [ ] bsdf_eval_pass_glossy_weight
// - [ ] film_clamp_light
// - [ ] film_write_sample
// - [ ] film_write_adaptive_buffer
// - [ ] film_write_volume_scattering_guiding_pass
// - [ ] film_write_shadow_catcher
// - [ ] film_write_shadow_catcher_transparent
// - [ ] film_write_shadow_catcher_transparent_only
// - [ ] film_write_shadow_catcher_bounce_data
// - [ ] film_write_combined_pass
// - [ ] film_write_combined_transparent_pass
// - [ ] film_write_emission_or_background_pass
// - [ ] film_write_direct_light
// - [ ] film_write_transparent
// - [ ] film_write_holdout
// - [ ] film_write_background
// - [ ] film_write_volume_emission
// - [ ] film_write_surface_emission
