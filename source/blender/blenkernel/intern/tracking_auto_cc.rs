//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/tracking_auto.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/tracking_auto.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 903;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] AutoTrackClip
// - [ ] AutoTrackTrack
// - [ ] AutoTrackMarker
// - [ ] AutoTrackTrackingResult
// - [ ] AutoTrackContext
// - [ ] AutoTrackTLS
// - [ ] normalized_to_libmv_frame
// - [ ] normalized_relative_to_libmv_frame
// - [ ] libmv_frame_to_normalized
// - [ ] libmv_frame_to_normalized_relative
// - [ ] dna_marker_to_libmv_marker
// - [ ] libmv_marker_to_dna_marker
// - [ ] tracking_check_marker_margin
// - [ ] autotrack_is_marker_usable
// - [ ] autotrack_is_track_trackable
// - [ ] autotrack_context_init_clips
// - [ ] autotrack_context_init_tracks_for_clip
// - [ ] autotrack_context_init_tracks
// - [ ] autotrack_context_init_image_accessor
// - [ ] autotrack_count_all_usable_markers
// - [ ] autotrack_count_trackable_markers
// - [ ] autotrack_context_init_autotrack
// - [ ] autotrack_context_init_markers
// - [ ] BKE_autotrack_context_new
// - [ ] reference_keyframed_image_buffers
// - [ ] BKE_autotrack_context_start
// - [ ] autotrack_context_step_cb
// - [ ] autotrack_context_reduce
// - [ ] BKE_autotrack_context_step
