//! Rust port of upstream Blender file `extern/gmock/include/gmock/internal/custom/gmock-generated-actions.h`
//! (GoogleMock, third-party; Google Inc., BSD-3-Clause).
//!
//! Upstream commit: 7d892b4e. The original is an empty customisation injection point.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/gmock/include/gmock/internal/custom/gmock-generated-actions.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 7;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The C++ include-guard macro name, kept for cross-referencing.
pub const INCLUDE_GUARD: &str = "GOOGLEMOCK_INCLUDE_GMOCK_INTERNAL_CUSTOM_GMOCK_GENERATED_ACTIONS_H_";

/// Whether this injection point contributes declarations. It does not,
/// matching the upstream header (licence text plus include guard only);
/// a customised build may add declarations here. In Rust, custom
/// matchers/actions are ordinary trait impls and platform differences
/// are `cfg`, so no injection hook is required.
pub const HAS_CUSTOM_DECLARATIONS: bool = false;
