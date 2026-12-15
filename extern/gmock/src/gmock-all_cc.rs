//! Port of upstream Blender file `extern/gmock/src/gmock-all.cc` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 46 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gmock/src/gmock-all.cc";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

//! Amalgamated translation unit: in C++ it #includes every gmock .cc.
//! In Rust the modules are separate files; this records the manifest.
pub const AMALGAMATED_SOURCES: &[&str] = &[
 "gmock-cardinalities.cc","gmock-internal-utils.cc","gmock-matchers.cc",
 "gmock-spec-builders.cc","gmock.cc"];
pub fn amalgamated_source_count()->usize{AMALGAMATED_SOURCES.len()}
pub fn includes_source(name:&str)->bool{AMALGAMATED_SOURCES.contains(&name)}
#[cfg(test)] mod tests{use super::*;#[test]fn manifest(){assert_eq!(amalgamated_source_count(),5);assert!(includes_source("gmock.cc"));}}
