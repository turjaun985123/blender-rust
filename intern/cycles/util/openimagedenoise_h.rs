//! Rust conversion of upstream Blender file `intern/cycles/util/openimagedenoise.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/openimagedenoise.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 32;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OIDN library presence is a build flag; CPU check modelled";

pub const WITH_OPENIMAGEDENOISE:bool=cfg!(feature="openimagedenoise");
pub fn system_cpu_support_sse42()->bool{
 #[cfg(target_arch="x86_64")] { std::is_x86_feature_detected!("sse4.2") }
 #[cfg(not(target_arch="x86_64"))] { false } }
pub fn openimagedenoise_supported()->bool{
 if !WITH_OPENIMAGEDENOISE { return false; }
 #[cfg(any(target_os="macos",target_arch="aarch64"))] { true }
 #[cfg(not(any(target_os="macos",target_arch="aarch64")))] { system_cpu_support_sse42() } }
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let _=openimagedenoise_supported();}}
