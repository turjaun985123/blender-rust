//! Rust mirror of `intern/rigidbody/CMakeLists.txt` (Blender, GPL-2.0-or-later).
//!
//! The original declares one static library, `bf_intern_rigidbody`, built
//! from the Bullet bridge (`rb_bullet_api.cpp`) and the convex-hull bridge
//! (`rb_convex_hull_api.cpp`) against the two public headers. It also turns
//! on Bullet's double-precision scalar type for the whole module, which is
//! why the bridge converts between Blender `float` arrays and Bullet
//! `btScalar` (double) values at every boundary.
//!
//! This file records that build description as data so later tooling can
//! reproduce the target without parsing CMake. No build is performed here.

pub const ORIGINAL_PATH: &str = "intern/rigidbody/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";

/// Name passed to `blender_add_lib`.
pub const LIBRARY_NAME: &str = "bf_intern_rigidbody";

/// Preprocessor definitions added with `add_definitions`.
/// `BT_USE_DOUBLE_PRECISION` makes Bullet's `btScalar` a `double`.
pub const DEFINITIONS: &[&str] = &["BT_USE_DOUBLE_PRECISION"];

/// Whether Bullet scalars are double precision in this module.
pub const BT_USE_DOUBLE_PRECISION: bool = true;

/// Private include directories (`INC`): only the module directory itself.
pub const INCLUDE_DIRS: &[&str] = &["."];

/// System include directories (`INC_SYS`), named by their CMake variables
/// because their values come from the Bullet package discovery.
pub const SYSTEM_INCLUDE_VARS: &[&str] = &["BULLET_INCLUDE_DIRS"];

/// Sources (`SRC`) in the order the original lists them: the two
/// translation units first, then the two public headers.
pub const SOURCES: &[&str] = &[
    "rb_bullet_api.cpp",
    "rb_convex_hull_api.cpp",
    "RBI_hull_api.h",
    "RBI_api.h",
];

/// Translation units among [`SOURCES`].
pub const TRANSLATION_UNITS: &[&str] = &["rb_bullet_api.cpp", "rb_convex_hull_api.cpp"];

/// Public headers among [`SOURCES`].
pub const HEADERS: &[&str] = &["RBI_hull_api.h", "RBI_api.h"];

/// Linked libraries (`LIB`), named by CMake variable.
pub const LINK_LIBRARY_VARS: &[&str] = &["BULLET_LIBRARIES"];

/// The whole target description, mirroring the `blender_add_lib` call:
/// `blender_add_lib(bf_intern_rigidbody "${SRC}" "${INC}" "${INC_SYS}" "${LIB}")`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LibraryTarget {
    pub name: &'static str,
    pub sources: &'static [&'static str],
    pub include_dirs: &'static [&'static str],
    pub system_include_vars: &'static [&'static str],
    pub link_library_vars: &'static [&'static str],
    pub definitions: &'static [&'static str],
}

/// The single target this CMake file declares.
pub const TARGET: LibraryTarget = LibraryTarget {
    name: LIBRARY_NAME,
    sources: SOURCES,
    include_dirs: INCLUDE_DIRS,
    system_include_vars: SYSTEM_INCLUDE_VARS,
    link_library_vars: LINK_LIBRARY_VARS,
    definitions: DEFINITIONS,
};

impl LibraryTarget {
    /// True when `file` is one of the target's listed sources or headers.
    pub fn contains_source(&self, file: &str) -> bool {
        self.sources.contains(&file)
    }

    /// True when the target is compiled with the given definition.
    pub fn has_definition(&self, definition: &str) -> bool {
        self.definitions.contains(&definition)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_shape() {
        assert_eq!(TARGET.name, "bf_intern_rigidbody");
        assert_eq!(TARGET.sources.len(), 4);
        assert_eq!(TRANSLATION_UNITS.len() + HEADERS.len(), SOURCES.len());
        assert!(TARGET.contains_source("rb_bullet_api.cpp"));
        assert!(TARGET.contains_source("RBI_api.h"));
        assert!(!TARGET.contains_source("rb_bullet_api.h"));
    }

    #[test]
    fn double_precision_is_on() {
        assert!(BT_USE_DOUBLE_PRECISION);
        assert!(TARGET.has_definition("BT_USE_DOUBLE_PRECISION"));
        assert_eq!(SYSTEM_INCLUDE_VARS, ["BULLET_INCLUDE_DIRS"]);
        assert_eq!(LINK_LIBRARY_VARS, ["BULLET_LIBRARIES"]);
        assert_eq!(INCLUDE_DIRS, ["."]);
    }
}
