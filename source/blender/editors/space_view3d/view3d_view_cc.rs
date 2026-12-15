//! Scaffold stub for upstream Blender file `source/blender/editors/space_view3d/view3d_view.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/view3d_view.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1505;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] DrawSelectLoopUserData
// - [ ] view3d_camera_to_view_exec
// - [ ] view3d_camera_to_view_poll
// - [ ] VIEW3D_OT_camera_to_view
// - [ ] view3d_camera_to_view_selected_exec
// - [ ] VIEW3D_OT_camera_to_view_selected
// - [ ] sync_viewport_camera_smoothview
// - [ ] view3d_setobjectascamera_exec
// - [ ] ED_operator_rv3d_user_region_poll
// - [ ] VIEW3D_OT_object_as_camera
// - [ ] view3d_winmatrix_set
// - [ ] obmat_to_viewmat
// - [ ] view3d_viewmatrix_set
// - [ ] view3d_gpu_select_cache_begin
// - [ ] view3d_gpu_select_cache_end
// - [ ] drw_select_loop_pass
// - [ ] view3d_select_filter_from_mode_lock_override
// - [ ] ED_view3d_select_filter_from_mode
// - [ ] drw_select_filter_object_mode_lock
// - [ ] drw_select_filter_object_mode_lock_same_type
// - [ ] drw_select_filter_object_mode_lock_for_weight_paint
// - [ ] view3d_gpu_select_ex
// - [ ] view3d_gpu_select
// - [ ] view3d_gpu_select_with_id_filter
// - [ ] free_localview_bit
// - [ ] view3d_localview_init
// - [ ] view3d_localview_exit
// - [ ] ED_localview_exit_if_empty
// - [ ] localview_exec
