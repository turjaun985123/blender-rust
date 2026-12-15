//! Scaffold stub for upstream Blender file `extern/xxhash/xxhash.h`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/xxhash/xxhash.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 6773;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] XXH32_state_s
// - [ ] XXH64_state_s
// - [ ] XXH3_state_s
// - [ ] XXH_VECTOR_TYPE
// - [ ] XXH_memcpy
// - [ ] XXH_read32
// - [ ] XXH_isLittleEndian
// - [ ] XXH_swap32
// - [ ] XXH_readLE32
// - [ ] XXH_readBE32
// - [ ] XXH32_round
// - [ ] XXH32_avalanche
// - [ ] XXH32
// - [ ] XXH32_createState
// - [ ] XXH32_freeState
// - [ ] XXH32_copyState
// - [ ] XXH32_reset
// - [ ] XXH32_digest
// - [ ] XXH32_canonicalFromHash
// - [ ] XXH32_hashFromCanonical
// - [ ] XXH_read64
// - [ ] XXH_swap64
// - [ ] XXH_readLE64
// - [ ] XXH_readBE64
// - [ ] XXH64_round
// - [ ] XXH64_mergeRound
// - [ ] XXH64_avalanche
// - [ ] XXH64
// - [ ] XXH64_createState
// - [ ] XXH64_freeState
