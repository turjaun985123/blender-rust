//! Asset tests subdirectory registration.
//! Rust conversion of upstream Blender `tests/python/assets/CMakeLists.txt` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/python/assets/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 5;
pub const STATUS: &str = "written";


pub const SUBDIRECTORIES: &[&str] = &["remote_library"];
#[cfg(test)]
mod tests { #[test] fn subdirs() { assert_eq!(super::SUBDIRECTORIES, ["remote_library"]); } }
