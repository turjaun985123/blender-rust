//! Scaffold stub for upstream Blender file `source/blender/imbuf/movie/intern/movie_util.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/intern/movie_util.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 920;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] HardwareEncoderDesc
// - [ ] ffmpeg_log_to_buffer
// - [ ] ffmpeg_log_callback
// - [ ] ffmpeg_last_error
// - [ ] ffmpeg_container_has_real_video
// - [ ] ffmpeg_stream_counts_as_video
// - [ ] isffmpeg
// - [ ] deinterlace_line
// - [ ] deinterlace_line_inplace
// - [ ] deinterlace_bottom_field
// - [ ] deinterlace_bottom_field_inplace
// - [ ] ffmpeg_deinterlace
// - [ ] mov_av_codec_id_get
// - [ ] ffmpeg_preset_set
// - [ ] MOV_codec_valid_bit_depths
// - [ ] MOV_codec_supports_alpha
// - [ ] MOV_codec_supports_crf
// - [ ] MOV_thread_count
// - [ ] ffmpeg_hw_device_get
// - [ ] hardware_encoder_config_get
// - [ ] hardware_encoder_supports_format
// - [ ] ffmpeg_hw_setup_frames
// - [ ] hardware_encoder_probe
// - [ ] ffmpeg_hw_encoder_find
// - [ ] ffmpeg_hw_encode_sw_format
// - [ ] ffmpeg_hw_encode_settings_unsupported_reason
// - [ ] MOV_hardware_encoder_available
// - [ ] MOV_is_movie_file
// - [ ] MOV_init
