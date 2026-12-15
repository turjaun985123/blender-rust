//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/paint.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/paint.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2853;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] bke
// - [ ] palette_init_data
// - [ ] palette_copy_data
// - [ ] palette_free_data
// - [ ] palette_foreach_working_space_color
// - [ ] palette_blend_write
// - [ ] palette_blend_read_data
// - [ ] palette_undo_preserve
// - [ ] paint_curve_copy_data
// - [ ] paint_curve_free_data
// - [ ] paint_curve_blend_write
// - [ ] paint_curve_blend_read_data
// - [ ] invalidate_overlay_tex
// - [ ] invalidate_cursor_overlay
// - [ ] invalidate_overlay_all
// - [ ] get_overlay_flags
// - [ ] set_overlay_brush_override
// - [ ] reset_overlay_flag
// - [ ] cursor_reinitialize_textures
// - [ ] BKE_paint_ensure_from_paintmode
// - [ ] BKE_paint_get_active_from_paintmode
// - [ ] BKE_paint_get_tool_enum_from_paintmode
// - [ ] BKE_paint_get_active
// - [ ] BKE_paint_get_active_from_context
// - [ ] BKE_paintmode_get_active_from_context
// - [ ] BKE_paintmode_get_from_tool
// - [ ] paint_brush_update_from_asset_reference
// - [ ] BKE_paint_brush
// - [ ] BKE_paint_brush_for_read
