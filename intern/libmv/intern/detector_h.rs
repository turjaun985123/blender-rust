//! C-API detector options; detectors FAST=0 Moravec=1 Harris=2.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/detector.h`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/detector.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 55;

/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const LIBMV_DETECTOR_FAST:i32=0;
pub const LIBMV_DETECTOR_MORAVEC:i32=1;
pub const LIBMV_DETECTOR_HARRIS:i32=2;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LibmvDetectOptions{pub detector:i32,pub margin:i32,pub min_distance:i32,
 pub fast_min_trackness:i32,pub moravec_max_count:i32,pub harris_threshold:f64}
impl Default for LibmvDetectOptions{fn default()->Self{Self{
 detector:LIBMV_DETECTOR_HARRIS,margin:0,min_distance:0,fast_min_trackness:0,
 moravec_max_count:0,harris_threshold:0.0}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Feature{pub x:f64,pub y:f64,pub trackness:f64}
#[derive(Default,Debug)] pub struct LibmvFeatures{pub features:Vec<Feature>}
impl LibmvFeatures{
 pub fn count(&self)->usize{self.features.len()}
 pub fn get(&self,number:usize)->Option<Feature>{self.features.get(number).copied()}
 pub fn destroy(self){}
}

#[cfg(test)] mod tests{use super::*;
 #[test] fn constants(){assert_eq!(LIBMV_DETECTOR_HARRIS,2);
  assert_eq!(LibmvFeatures::default().count(),0);}}
