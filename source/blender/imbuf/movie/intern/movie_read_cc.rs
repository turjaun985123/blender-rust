//! Scaffold stub for upstream Blender file `source/blender/imbuf/movie/intern/movie_read.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/intern/movie_read.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1636;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] MOV_close
// - [ ] MOV_get_filename
// - [ ] MOV_load_metadata
// - [ ] probe_video_colorspace
// - [ ] MOV_open_file
// - [ ] MOV_is_initialized_and_valid
// - [ ] MOV_set_multiview_suffix
// - [ ] ffmpeg_stream_start_time_get
// - [ ] ffmpeg_container_frame_count_get
// - [ ] ffmpeg_frame_count_get
// - [ ] calc_pix_fmt_max_component_bits
// - [ ] init_format_context
// - [ ] init_format_context_vpx_workarounds
// - [ ] ffmpeg_hw_codec_supports_device
// - [ ] ffmpeg_hw_device_type_forced
// - [ ] ffmpeg_hw_setup_decode
// - [ ] ffmpeg_codec_pix_fmt_get
// - [ ] ffmpeg_free_decoder
// - [ ] startffmpeg
// - [ ] ffmpeg_pts_per_frame_get
// - [ ] ffmpeg_double_buffer_backup_frame_store
// - [ ] ffmpeg_double_buffer_backup_frame_clear
// - [ ] ffmpeg_double_buffer_frame_fallback_get
// - [ ] float_planar_to_interleaved
// - [ ] ffmpeg_postprocess
// - [ ] final_frame_log
// - [ ] ffmpeg_pts_isect
// - [ ] ffmpeg_frame_by_pts_get
// - [ ] ffmpeg_decode_store_frame_pts
