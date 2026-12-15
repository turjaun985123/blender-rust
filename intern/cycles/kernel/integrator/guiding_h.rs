//! Scaffold stub for upstream Blender file `intern/cycles/kernel/integrator/guiding.h`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/integrator/guiding.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 766;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] GuidingRISSample
// - [ ] calculate_ris_target
// - [ ] guiding_vec3f
// - [ ] guiding_point3f
// - [ ] make_float3
// - [ ] is_guiding_valid
// - [ ] clamp_guiding_position
// - [ ] guiding_has_next_segment
// - [ ] guiding_next_segment
// - [ ] guiding_record_surface_segment
// - [ ] guiding_record_surface_bounce
// - [ ] guiding_record_surface_emission
// - [ ] guiding_record_bssrdf_segment
// - [ ] guiding_record_bssrdf_weight
// - [ ] guiding_record_bssrdf_bounce
// - [ ] guiding_record_volume_segment
// - [ ] guiding_record_volume_bounce
// - [ ] guiding_record_volume_transmission
// - [ ] guiding_record_volume_emission
// - [ ] guiding_record_light_surface_segment
// - [ ] guiding_record_background
// - [ ] guiding_record_direct_light
// - [ ] guiding_record_continuation_probability
// - [ ] guiding_write_debug_passes
// - [ ] guiding_bsdf_init
// - [ ] guiding_bsdf_sample
// - [ ] guiding_bsdf_pdf
// - [ ] guiding_surface_incoming_radiance_pdf
// - [ ] guiding_phase_init
// - [ ] guiding_phase_sample
