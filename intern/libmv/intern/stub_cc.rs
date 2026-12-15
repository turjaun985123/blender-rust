//! Stub C-API used when libmv is disabled: every entry point is a no-op/failure.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/stub.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/stub.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 372;

/// Conversion status of this file.
pub const STATUS: &str = "written";

// Mirrors the disabled-libmv stub: callers link, nothing tracks or solves.
pub fn init_logging(_argv0:&str){}
pub fn start_debug_logging(){}
pub fn set_logging_verbosity(_verbosity:i32){}
pub fn track_region()->i32{0}
pub fn sample_planar_patch_float()->Vec<f32>{Vec::new()}
pub fn sample_planar_patch_byte()->Vec<u8>{Vec::new()}
pub fn detect_features_float()->usize{0}
pub fn detect_features_byte()->usize{0}
pub fn count_features()->usize{0}
pub fn get_feature()->Option<(f64,f64)>{None}
pub fn features_destroy(){}
pub fn float_image_destroy(){}
pub fn homography_2d_from_correspondences_euc()->Option<[[f64;3];3]>{None}
pub fn camera_intrinsics_new()->Option<()> {None}
pub fn camera_intrinsics_destroy(){}
pub fn camera_intrinsics_update(){}
pub fn camera_intrinsics_extract_options()->Option<()> {None}
pub fn camera_intrinsics_undistort_byte(src:&[u8])->Vec<u8>{src.to_vec()}
pub fn camera_intrinsics_undistort_float(src:&[f32])->Vec<f32>{src.to_vec()}
pub fn camera_intrinsics_distort_byte(src:&[u8])->Vec<u8>{src.to_vec()}
pub fn camera_intrinsics_distort_float(src:&[f32])->Vec<f32>{src.to_vec()}
pub fn camera_intrinsics_apply(p:[f64;2])->[f64;2]{p}
pub fn camera_intrinsics_invert(p:[f64;2])->[f64;2]{p}
pub fn camera_intrinsics_copy()->Option<()> {None}
pub fn solve_reconstruction()->Option<()> {None}
pub fn solve_modal()->Option<()> {None}
pub fn reconstruction_is_valid()->bool{false}
pub fn reconstruction_destroy(){}
pub fn reprojection_point_for_track()->Option<[f64;3]>{None}
pub fn reprojection_error_for_track()->f64{0.0}
pub fn reprojection_error_for_image()->f64{0.0}
pub fn reprojection_camera_for_image()->Option<[[f64;4];4]>{None}
pub fn reprojection_error()->f64{0.0}
pub fn reconstruction_extract_intrinsics()->Option<()> {None}
pub fn tracks_new()->Option<()> {None}
pub fn tracks_destroy(){}
pub fn tracks_insert(){}
pub fn auto_track_new()->Option<()> {None}
pub fn auto_track_destroy(){}
pub fn auto_track_set_options(){}
pub fn auto_track_marker()->bool{false}
pub fn auto_track_add_marker(){}
pub fn auto_track_set_markers(){}
pub fn auto_track_get_marker()->bool{false}
pub fn frame_accessor_new()->Option<()> {None}
pub fn frame_accessor_destroy(){}
pub fn frame_accessor_get_transform_key()->i64{0}
pub fn frame_accessor_get_transform_run(){}
#[cfg(test)] mod tests{use super::*;
 #[test] fn stubs_fail_cleanly(){assert_eq!(track_region(),0);
  assert!(!reconstruction_is_valid());assert!(!auto_track_marker());
  assert_eq!(camera_intrinsics_undistort_byte(&[1,2]),vec![1,2]);
  assert_eq!(camera_intrinsics_apply([3.0,4.0]),[3.0,4.0]);
  assert!(solve_reconstruction().is_none());}}
