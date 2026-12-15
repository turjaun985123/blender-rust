//! Scaffold stub for upstream Blender file `source/blender/windowmanager/gizmo/intern/wm_gizmo_group.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/gizmo/intern/wm_gizmo_group.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1298;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] GizmoTweakData
// - [ ] wm_gizmogroup_new_from_type
// - [ ] wm_gizmogroup_find_by_type
// - [ ] wm_gizmogroup_free
// - [ ] WM_gizmo_group_tag_remove
// - [ ] wm_gizmogroup_gizmo_register
// - [ ] WM_gizmo_cmp_temp_fl
// - [ ] WM_gizmo_cmp_temp_fl_reverse
// - [ ] wm_gizmo_keymap_uses_event_modifier
// - [ ] wm_gizmogroup_find_intersected_gizmo
// - [ ] wm_gizmogroup_intersectable_gizmos_to_list
// - [ ] WM_gizmogroup_ensure_init
// - [ ] WM_gizmo_group_remove_by_tool
// - [ ] wm_gizmogroup_is_visible_in_drawstep
// - [ ] wm_gizmogroup_is_any_selected
// - [ ] gizmo_select_invoke
// - [ ] GIZMOGROUP_OT_gizmo_select
// - [ ] gizmo_tweak_start
// - [ ] gizmo_tweak_start_and_finish
// - [ ] gizmo_tweak_finish
// - [ ] gizmo_tweak_modal
// - [ ] gizmo_tweak_invoke
// - [ ] GIZMOGROUP_OT_gizmo_tweak
// - [ ] wm_gizmogroup_tweak_modal_keymap
// - [ ] WM_gizmogroup_setup_keymap_generic
// - [ ] WM_gizmogroup_setup_keymap_generic_drag
// - [ ] WM_gizmogroup_setup_keymap_generic_maybe_drag
// - [ ] WM_gizmogroup_keymap_template_select_ex
// - [ ] WM_gizmogroup_setup_keymap_generic_select
