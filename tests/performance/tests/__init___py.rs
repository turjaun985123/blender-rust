//! Performance test package marker.
//! Rust conversion of upstream Blender `tests/performance/tests/__init__.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/tests/__init__.py";
pub const ORIGINAL_LINES: u32 = 3;
pub const STATUS: &str = "written";


pub const PACKAGE: &str = "tests.performance.tests";
#[cfg(test)]
mod tests { #[test] fn package_name() { assert_eq!(super::PACKAGE, "tests.performance.tests"); } }
