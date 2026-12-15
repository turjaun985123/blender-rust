//! Rust port of upstream `extern/gmock/CMakeLists.txt` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., GoogleMock; see extern/gmock/LICENSE); CMake file GPL-2.0-or-later (Blender Foundation)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/gmock/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";

// Build description transcribed as data (no CMake execution).
pub const LIBRARY_NAME: &str = "extern_gmock";
pub const INC: &[&str] = &[".", "include"];
pub const INC_SYS: &[&str] = &["../gtest/include"];
pub const SRC: &[&str] = &[
    "src/gmock.cc", "src/gmock-cardinalities.cc", "src/gmock-internal-utils.cc",
    "src/gmock-matchers.cc", "src/gmock-spec-builders.cc",
];
pub const SRC_HEADERS: &[&str] = &[
    "include/gmock/gmock.h", "include/gmock/gmock-actions.h",
    "include/gmock/gmock-cardinalities.h", "include/gmock/gmock-function-mocker.h",
    "include/gmock/gmock-matchers.h", "include/gmock/gmock-more-actions.h",
    "include/gmock/gmock-more-matchers.h", "include/gmock/gmock-nice-strict.h",
    "include/gmock/gmock-spec-builders.h",
    "include/gmock/internal/custom/gmock-generated-actions.h",
    "include/gmock/internal/custom/gmock-matchers.h",
    "include/gmock/internal/custom/gmock-port.h",
    "include/gmock/internal/gmock-internal-utils.h",
    "include/gmock/internal/gmock-port.h", "include/gmock/internal/gmock-pp.h",
];
pub fn all_files() -> Vec<&'static str> { SRC.iter().chain(SRC_HEADERS).copied().collect() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lists() {
        assert_eq!(SRC.len(), 5);
        assert_eq!(SRC_HEADERS.len(), 15);
        assert!(all_files().contains(&"src/gmock.cc"));
    }
}
