//! Scaffold stub for upstream Blender file `source/blender/blenkernel/intern/camera.cc`.
//!
//! Upstream commit: 7d892b4e. Status: stub — 0% converted.
//! This file mirrors the upstream folder layout 1:1. It contains no
//! copied upstream code, only the original path, its line count, and
//! a checklist of declared symbol names to convert.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/camera.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1484;

/// Conversion status of this file.
pub const STATUS: &str = "stub";

// TODO(convert): declared symbols in the original, to be implemented in Rust:
// - [ ] blender
// - [ ] CameraCyclesCompatibilityData
// - [ ] CameraViewFrameData
// - [ ] camera_init_data
// - [ ] camera_copy_data
// - [ ] camera_free_data
// - [ ] camera_foreach_id
// - [ ] camera_foreach_path
// - [ ] camera_write_cycles_compatibility_data_create
// - [ ] camera_write_cycles_compatibility_data_clear
// - [ ] camera_blend_write
// - [ ] camera_blend_read_data
// - [ ] BKE_camera_add
// - [ ] BKE_camera_object_dof_distance
// - [ ] BKE_camera_sensor_size
// - [ ] BKE_camera_sensor_fit
// - [ ] BKE_camera_frame_size
// - [ ] BKE_camera_params_init
// - [ ] BKE_camera_params_from_object
// - [ ] BKE_camera_params_from_view3d
// - [ ] BKE_camera_params_compute_viewplane
// - [ ] BKE_camera_viewplane_offset_transform
// - [ ] BKE_camera_params_crop_viewplane
// - [ ] BKE_camera_params_compute_matrix
// - [ ] BKE_camera_view_border
// - [ ] camera_passepartout_is_opaque
// - [ ] BKE_camera_view_render_border
// - [ ] BKE_camera_view_frame_ex
// - [ ] BKE_camera_view_frame
// - [ ] camera_to_frame_view_cb
