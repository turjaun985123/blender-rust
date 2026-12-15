//! Build description for libmv: source lists, optional deps, WITH_LIBMV gate.
//!
//! Rust conversion of upstream Blender file `intern/libmv/CMakeLists.txt`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 247;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: CMake build graph, flag probing and dependency linking not executable in Rust; source/header lists and WITH_LIBMV gating modelled as data";

pub const WITH_LIBMV_SOURCES: &[&str] = &[
 "intern/autotrack.cc","intern/camera_intrinsics.cc","intern/detector.cc",
 "intern/frame_accessor.cc","intern/homography.cc","intern/image.cc",
 "intern/logging.cc","intern/reconstruction.cc","intern/track_region.cc",
 "intern/tracks.cc","intern/tracksN.cc","libmv/autotrack/autotrack.cc",
 "libmv/autotrack/predict_tracks.cc","libmv/autotrack/tracks.cc",
 "libmv/base/aligned_malloc.cc","libmv/image/array_nd.cc","libmv/image/convolve.cc",
 "libmv/multiview/conditioning.cc","libmv/multiview/euclidean_resection.cc",
 "libmv/multiview/fundamental.cc","libmv/multiview/homography.cc",
 "libmv/multiview/panography.cc","libmv/multiview/panography_kernel.cc",
 "libmv/multiview/projection.cc","libmv/multiview/triangulation.cc",
 "libmv/numeric/numeric.cc","libmv/numeric/poly.cc",
 "libmv/simple_pipeline/bundle.cc","libmv/simple_pipeline/camera_intrinsics.cc",
 "libmv/simple_pipeline/detect.cc","libmv/simple_pipeline/distortion_models.cc",
 "libmv/simple_pipeline/initialize_reconstruction.cc","libmv/simple_pipeline/intersect.cc",
 "libmv/simple_pipeline/keyframe_selection.cc","libmv/simple_pipeline/modal_solver.cc",
 "libmv/simple_pipeline/packed_intrinsics.cc","libmv/simple_pipeline/pipeline.cc",
 "libmv/simple_pipeline/reconstruction.cc","libmv/simple_pipeline/reconstruction_scale.cc",
 "libmv/simple_pipeline/resect.cc","libmv/simple_pipeline/tracks.cc",
 "libmv/tracking/brute_region_tracker.cc","libmv/tracking/hybrid_region_tracker.cc",
 "libmv/tracking/klt_region_tracker.cc","libmv/tracking/pyramid_region_tracker.cc",
 "libmv/tracking/retrack_region_tracker.cc","libmv/tracking/track_region.cc",
 "libmv/tracking/trklt_region_tracker.cc"];
pub const ALWAYS_SOURCES: &[&str] = &["libmv-capi.h"];
pub const PRIVATE_LIBS: &[&str] = &["ceres","zlib","eigen","gflags","glog","png"];
pub const PUBLIC_LIBS: &[&str] = &["tbb"];
pub const DEFINITIONS: &[&str] = &["WITH_LIBMV_GUARDED_ALLOC","LIBMV_NO_FAST_DETECTOR="];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct BuildConfig { pub with_libmv: bool, pub with_tbb: bool, pub win32: bool, pub gnu: bool }
impl BuildConfig {
 pub fn sources(&self)->Vec<&'static str>{ let mut v=ALWAYS_SOURCES.to_vec();
   if self.with_libmv { v.extend_from_slice(WITH_LIBMV_SOURCES); } v }
 pub fn definitions(&self)->Vec<&'static str>{ if !self.with_libmv {return Vec::new();}
   let mut v=DEFINITIONS.to_vec(); if self.win32{v.push("_USE_MATH_DEFINES");}
   if self.with_tbb{v.push("LIBMV_USE_TBB_THREADS");} v }
 pub fn cxx_flags(&self)->&'static[&'static str]{ if self.gnu{&["-Wno-deprecated-copy"]}else{&[]} }
 pub fn include_dirs(&self)->Vec<&'static str>{ if self.with_libmv{vec![".","../guardedalloc"]}else{vec!["."]} }
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn gated(){ let off=BuildConfig{with_libmv:false,with_tbb:false,win32:false,gnu:true};
  assert_eq!(off.sources().len(),1); assert!(off.definitions().is_empty());
  let on=BuildConfig{with_libmv:true,with_tbb:true,win32:true,gnu:true};
  assert!(on.sources().len()>40); assert!(on.definitions().contains(&"LIBMV_USE_TBB_THREADS")); } }
