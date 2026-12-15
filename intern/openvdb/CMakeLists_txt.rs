//! Rust model of upstream Blender file `intern/openvdb/CMakeLists.txt`.
//!
//! The original is a build-system description, not runtime code: when
//! `WITH_OPENVDB` is enabled it declares the static library
//! `bf_intern_openvdb` from the three bridge sources, publicly exposes
//! its own directory as an include path, and publicly links the
//! optional OpenVDB dependency target. When the option is off it
//! declares an empty `INTERFACE` target of the same name so consumers
//! can link unconditionally. Either way the alias
//! `bf::intern::optional::openvdb` points at that target. This file
//! encodes exactly that decision as data plus a pure resolver, so the
//! build graph can be reasoned about (and tested) without CMake.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/openvdb/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 29;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Name of the library target declared in both branches.
pub const TARGET_NAME: &str = "bf_intern_openvdb";

/// Alias target always created for consumers.
pub const ALIAS_TARGET: &str = "bf::intern::optional::openvdb";

/// Optional dependency linked publicly when OpenVDB is enabled.
pub const OPENVDB_DEPENDENCY: &str = "bf::dependencies::optional::openvdb";

/// Sources compiled into the library when OpenVDB is enabled, in the
/// order listed by the original `SRC` variable.
pub const SOURCES: [&str; 3] = ["openvdb_capi.h", "openvdb_fwd.hh", "openvdb_capi.cc"];

/// Public include directories when enabled: the module directory
/// itself (`.`), marked `PUBLIC` in the original.
pub const PUBLIC_INCLUDE_DIRS: [&str; 1] = ["."];

/// System include directories: the original `INC_SYS` is empty.
pub const SYSTEM_INCLUDE_DIRS: [&str; 0] = [];

/// Kind of target the original declares for a given configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TargetKind {
    /// Real library built from [`SOURCES`] (`blender_add_lib`).
    Library,
    /// Empty interface target (`add_library(... INTERFACE)`).
    Interface,
}

/// Fully resolved description of the `bf_intern_openvdb` target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetSpec {
    /// Target name, always [`TARGET_NAME`].
    pub name: &'static str,
    /// Alias consumers link against, always [`ALIAS_TARGET`].
    pub alias: &'static str,
    /// Whether this is a compiled library or an empty interface.
    pub kind: TargetKind,
    /// Sources to compile; empty for the interface target.
    pub sources: &'static [&'static str],
    /// Public include directories propagated to consumers.
    pub public_include_dirs: &'static [&'static str],
    /// System include directories; always empty here.
    pub system_include_dirs: &'static [&'static str],
    /// Publicly linked libraries; the OpenVDB dependency when
    /// enabled, nothing when disabled.
    pub public_link_libraries: &'static [&'static str],
}

/// Resolve the target description for a `WITH_OPENVDB` setting,
/// mirroring the original `if`/`else` exactly.
pub const fn resolve_target(with_openvdb: bool) -> TargetSpec {
    if with_openvdb {
        TargetSpec {
            name: TARGET_NAME,
            alias: ALIAS_TARGET,
            kind: TargetKind::Library,
            sources: &SOURCES,
            public_include_dirs: &PUBLIC_INCLUDE_DIRS,
            system_include_dirs: &SYSTEM_INCLUDE_DIRS,
            public_link_libraries: &[OPENVDB_DEPENDENCY],
        }
    } else {
        TargetSpec {
            name: TARGET_NAME,
            alias: ALIAS_TARGET,
            kind: TargetKind::Interface,
            sources: &[],
            public_include_dirs: &[],
            system_include_dirs: &SYSTEM_INCLUDE_DIRS,
            public_link_libraries: &[],
        }
    }
}

/// Whether the resolved target actually compiles bridge code, i.e.
/// whether calls such as the version query have a real definition
/// behind them rather than needing a stub at the call site.
pub const fn provides_implementation(with_openvdb: bool) -> bool {
    matches!(resolve_target(with_openvdb).kind, TargetKind::Library)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabled_builds_library_with_dependency() {
        let spec = resolve_target(true);
        assert_eq!(spec.kind, TargetKind::Library);
        assert_eq!(spec.sources, SOURCES.as_slice());
        assert_eq!(spec.public_include_dirs, ["."].as_slice());
        assert_eq!(spec.public_link_libraries, [OPENVDB_DEPENDENCY].as_slice());
        assert!(provides_implementation(true));
    }

    #[test]
    fn disabled_is_empty_interface_with_same_alias() {
        let spec = resolve_target(false);
        assert_eq!(spec.kind, TargetKind::Interface);
        assert!(spec.sources.is_empty());
        assert!(spec.public_link_libraries.is_empty());
        assert_eq!(spec.name, TARGET_NAME);
        assert_eq!(spec.alias, ALIAS_TARGET);
        assert!(!provides_implementation(false));
    }

    #[test]
    fn system_includes_always_empty() {
        assert!(resolve_target(true).system_include_dirs.is_empty());
        assert!(resolve_target(false).system_include_dirs.is_empty());
    }
}
