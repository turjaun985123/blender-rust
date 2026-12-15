//! Port of upstream Blender file `extern/gtest/include/gtest/internal/custom/gtest.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 37 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/internal/custom/gtest.h";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written";

//! Custom gtest header: empty upstream customization point.
pub const CUSTOM_GTEST_OVERRIDES: &[&str] = &[];
pub fn has_custom_gtest_overrides()->bool{!CUSTOM_GTEST_OVERRIDES.is_empty()}
#[cfg(test)] mod tests{use super::*;#[test]fn custom(){assert!(!has_custom_gtest_overrides());}}
