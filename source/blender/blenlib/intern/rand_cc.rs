//! Scaffold stub for upstream Blender file `source/blender/blenlib/intern/rand.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/rand.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 408;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] RNG
// - [ ] RNG_THREAD_ARRAY
// - [ ] BLI_rng_new
// - [ ] BLI_rng_new_srandom
// - [ ] BLI_rng_free
// - [ ] BLI_rng_seed
// - [ ] BLI_rng_srandom
// - [ ] BLI_rng_get_char_n
// - [ ] BLI_rng_get_int
// - [ ] BLI_rng_get_uint
// - [ ] BLI_rng_get_double
// - [ ] BLI_rng_get_float
// - [ ] BLI_rng_get_tri_sample_float_v2
// - [ ] BLI_rng_shuffle_array
// - [ ] BLI_rng_shuffle_bitmap
// - [ ] BLI_rng_skip
// - [ ] BLI_hash_frand
// - [ ] BLI_array_randomize
// - [ ] BLI_bitmap_randomize
// - [ ] BLI_rng_threaded_new
// - [ ] BLI_rng_threaded_free
// - [ ] BLI_rng_thread_rand
// - [ ] halton_ex
// - [ ] BLI_halton_1d
// - [ ] BLI_halton_2d
// - [ ] BLI_halton_3d
// - [ ] radical_inverse
// - [ ] BLI_hammersley_1d
// - [ ] from_random_seed
