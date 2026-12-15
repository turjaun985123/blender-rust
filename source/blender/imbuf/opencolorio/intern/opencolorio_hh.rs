//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/opencolorio.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/opencolorio.hh";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written-partial: MSVC warning pragmas and OCIO namespace alias have no Rust counterpart";

/// Upstream this header only includes OpenColorIO with MSVC warnings
/// 4251/4275 suppressed. The Rust stand-in records that contract.
pub const SUPPRESSED_MSVC_WARNINGS: &[u32] = &[4251, 4275];
pub const OCIO_NAMESPACE: &str = "OpenColorIO";
pub fn warning_suppressed(code: u32) -> bool { SUPPRESSED_MSVC_WARNINGS.contains(&code) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn warnings() { assert!(warning_suppressed(4251)); assert!(!warning_suppressed(4996)); }
}
