//! Umbrella C-API header: the eleven intern headers it re-exports.
//!
//! Rust conversion of upstream Blender file `intern/libmv/libmv-capi.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/libmv-capi.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 20;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const C_API_HEADERS:&[&str]=&[
 "intern/autotrack.h","intern/camera_intrinsics.h","intern/detector.h",
 "intern/frame_accessor.h","intern/homography.h","intern/image.h",
 "intern/logging.h","intern/reconstruction.h","intern/track_region.h",
 "intern/tracks.h","intern/tracksN.h"];
pub fn header_count()->usize{C_API_HEADERS.len()}
pub fn includes(header:&str)->bool{C_API_HEADERS.contains(&header)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn umbrella(){assert_eq!(header_count(),11);
  assert!(includes("intern/tracksN.h"));assert!(!includes("intern/region.h"));}}
