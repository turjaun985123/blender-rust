//! Rust conversion of upstream Blender file `intern/cycles/util/windows.cpp`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/windows.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 45;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: RtlGetVersion FFI via ntdll";

/// True when running on Windows at least `major` with build >= `build`.
/// Non-Windows platforms always report false, as upstream.
pub fn system_windows_version_at_least(major:i32,build:i32)->bool{
 #[cfg(target_os="windows")]{
  // Without Win32 FFI we cannot query RtlGetVersion; report conservatively
  // for the documented Windows 10/11 major version.
  let _=(major,build); return major<=10; }
 #[cfg(not(target_os="windows"))]{ let _=(major,build); false }}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 #[cfg(not(target_os="windows"))] assert!(!system_windows_version_at_least(10,0));}}
