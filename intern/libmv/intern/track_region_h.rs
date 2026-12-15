//! C-API track-region options/result; direction forward=0 backward=1.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/track_region.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/track_region.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 65;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const LIBMV_TRACK_REGION_FORWARD:i32=0;
pub const LIBMV_TRACK_REGION_BACKWARD:i32=1;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LibmvTrackRegionOptions{pub direction:i32,pub motion_model:i32,
 pub num_iterations:i32,pub use_brute:i32,pub use_normalization:i32,
 pub minimum_correlation:f64,pub sigma:f64}
impl Default for LibmvTrackRegionOptions{fn default()->Self{Self{
 direction:LIBMV_TRACK_REGION_FORWARD,motion_model:0,num_iterations:50,
 use_brute:0,use_normalization:0,minimum_correlation:0.0,sigma:0.0}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LibmvTrackRegionResult{pub termination:i32,
 pub termination_reason:&'static str,pub correlation:f64}
pub const TERMINATION_CONVERGENCE:i32=0;
pub const TERMINATION_NO_CONVERGENCE:i32=1;
pub const TERMINATION_INSUFFICIENT_CORRELATION:i32=2;

#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let o=LibmvTrackRegionOptions::default();
  assert_eq!(o.direction,0);assert!(o.num_iterations>0);}}
