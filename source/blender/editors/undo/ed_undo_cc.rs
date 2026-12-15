//! Scaffold stub for upstream Blender file `source/blender/editors/undo/ed_undo.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/undo/ed_undo.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1190;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] eUndoStepDir
// - [ ] ED_undo_is_state_valid
// - [ ] ED_undo_group_begin
// - [ ] ED_undo_group_end
// - [ ] ED_undo_push
// - [ ] ed_undo_step_pre
// - [ ] ed_undo_step_post
// - [ ] ed_undo_step_direction
// - [ ] ed_undo_step_by_name
// - [ ] ed_undo_step_by_index
// - [ ] ed_undo_grouped_check_by_name
// - [ ] ED_undo_grouped_push
// - [ ] ED_undo_pop
// - [ ] ED_undo_redo
// - [ ] ed_undo_push_check_id_changes_fn
// - [ ] ed_undo_push_check_id_changes_outside_mode
// - [ ] undo_encode_hints_from_context
// - [ ] ED_undo_push_op
// - [ ] ED_undo_grouped_push_op
// - [ ] ED_undo_pop_op
// - [ ] ED_undo_is_valid
// - [ ] ED_undo_has_redo_step
// - [ ] ED_undo_is_memfile_compatible
// - [ ] ED_undo_is_legacy_compatible_for_property
// - [ ] ED_undo_stack_get
// - [ ] ed_undo_refresh_for_op
// - [ ] ed_undo_exec
// - [ ] ed_undo_push_exec
// - [ ] ed_redo_exec
