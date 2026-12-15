//! Scaffold stub for upstream Blender file `source/blender/gpu/metal/mtl_command_buffer.mm`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_command_buffer.mm";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1024;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] prepare
// - [ ] register_encoder_counters
// - [ ] ensure_begin
// - [ ] submit
// - [ ] last_submission_failed
// - [ ] is_inside_render_pass
// - [ ] is_inside_blit
// - [ ] is_inside_compute
// - [ ] get_active_render_command_encoder
// - [ ] get_active_blit_command_encoder
// - [ ] get_active_compute_command_encoder
// - [ ] get_active_framebuffer
// - [ ] end_active_command_encoder
// - [ ] ensure_begin_render_command_encoder
// - [ ] ensure_begin_blit_encoder
// - [ ] ensure_begin_compute_encoder
// - [ ] register_draw_counters
// - [ ] reset_counters
// - [ ] do_break_submission
// - [ ] push_debug_group
// - [ ] pop_debug_group
// - [ ] unfold_pending_debug_groups
// - [ ] fold_remaining_debug_groups
// - [ ] insert_memory_barrier
// - [ ] encode_signal_event
// - [ ] encode_wait_for_event
// - [ ] reset_state
// - [ ] bind_pso
// - [ ] bind_compute_texture
