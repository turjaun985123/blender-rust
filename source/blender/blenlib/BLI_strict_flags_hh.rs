//! Rust port of upstream Blender file `source/blender/blenlib/BLI_strict_flags.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! The original is only C/C++ compiler pragmas; Rust has no per-file pragma
//! equivalent, so the flag sets are preserved as data for build tooling.
//! Omission: including this module does not itself change compiler diagnostics;
//! a build script / lint table must apply the equivalent rustc lints.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_strict_flags.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 42;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// GCC (non-Clang) diagnostics promoted to errors by the original header:
/// sign comparison, implicit conversion, local shadowing, sign conversion.
pub const GCC_STRICT_WARNINGS: [&str; 4] = [
    "-Wsign-compare",
    "-Wconversion",
    "-Wshadow=local",
    "-Wsign-conversion",
];

/// Opt-in pedantic diagnostic, enabled upstream only with `WARN_PEDANTIC`
/// (with `-Wlanguage-extension-token` ignored again under Clang).
pub const GCC_PEDANTIC_WARNING: &str = "-Wpedantic";
/// Define name that opts into [`GCC_PEDANTIC_WARNING`] upstream.
pub const WARN_PEDANTIC_DEFINE: &str = "WARN_PEDANTIC";
/// Clang diagnostic suppressed when pedantic mode is on.
pub const CLANG_PEDANTIC_IGNORED: &str = "-Wlanguage-extension-token";

/// One MSVC warning promoted to an error, with its upstream meaning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MsvcStrictWarning {
    pub code: u32,
    pub meaning: &'static str,
}

/// MSVC warnings promoted to errors by the original header.
pub const MSVC_STRICT_WARNINGS: [MsvcStrictWarning; 6] = [
    MsvcStrictWarning { code: 4018, meaning: "signed/unsigned mismatch" },
    MsvcStrictWarning { code: 4244, meaning: "conversion, possible loss of data" },
    MsvcStrictWarning { code: 4245, meaning: "conversion from int to unsigned int" },
    MsvcStrictWarning { code: 4267, meaning: "conversion from size_t, possible loss of data" },
    MsvcStrictWarning { code: 4305, meaning: "truncation" },
    MsvcStrictWarning { code: 4389, meaning: "signed/unsigned mismatch" },
];

/// Closest rustc/clippy lints a build script can deny to get the same intent.
/// (Rust already forbids implicit numeric conversion in safe code.)
pub const RUST_EQUIVALENT_LINTS: [&str; 5] = [
    "clippy::cast_sign_loss",
    "clippy::cast_possible_truncation",
    "clippy::cast_possible_wrap",
    "clippy::shadow_unrelated",
    "clippy::pedantic",
];

/// Whether the pedantic set is requested, mirroring the upstream define check.
pub fn pedantic_requested<'a>(defines: impl IntoIterator<Item = &'a str>) -> bool {
    defines.into_iter().any(|d| d == WARN_PEDANTIC_DEFINE)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flag_sets_preserved() {
        assert_eq!(GCC_STRICT_WARNINGS.len(), 4);
        assert!(GCC_STRICT_WARNINGS.contains(&"-Wsign-conversion"));
        assert_eq!(MSVC_STRICT_WARNINGS.map(|w| w.code), [4018, 4244, 4245, 4267, 4305, 4389]);
        assert!(pedantic_requested(["FOO", "WARN_PEDANTIC"]));
        assert!(!pedantic_requested(["FOO"]));
    }
}
