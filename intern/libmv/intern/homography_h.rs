//! C-API homography estimation declaration.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/homography.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/homography.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 21;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub type Homography=[[f64;3];3];
pub fn apply_homography(h:&Homography,p:[f64;2])->[f64;2]{
 let w=h[2][0]*p[0]+h[2][1]*p[1]+h[2][2];
 [(h[0][0]*p[0]+h[0][1]*p[1]+h[0][2])/w,
  (h[1][0]*p[0]+h[1][1]*p[1]+h[1][2])/w]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn identity(){let h=[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
  assert_eq!(apply_homography(&h,[3.0,4.0]),[3.0,4.0]);}}
