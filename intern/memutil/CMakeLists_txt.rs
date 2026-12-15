//! Conversion of upstream Blender file `intern/memutil/CMakeLists.txt`.
//!
//! Build description for the `bf_intern_memutil` static library: a small
//! memory-utility module (cache limiter, reference counting, allocation
//! string storage) linked against blenlib and guardedalloc. Expressed here
//! as data plus a tiny query API, since this crate has no CMake build.

pub const ORIGINAL_PATH: &str = "intern/memutil/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";

/// CMake target name passed to `blender_add_lib`.
pub const TARGET: &str = "bf_intern_memutil";

/// Namespaced alias target (`add_library(... ALIAS ...)`).
pub const ALIAS: &str = "bf::intern::memutil";

/// Public include directories (`INC`): the module root and its parent
/// (`intern/`), so headers are reachable as `memutil/...` and bare names.
pub const INCLUDE_DIRS: &[&str] = &[".", ".."];

/// System include directories (`INC_SYS`): none.
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

/// Translation units and headers in the library (`SRC`), in listed order.
pub const SOURCES: &[&str] = &[
    "intern/MEM_CacheLimiterC-Api.cpp",
    "intern/MEM_RefCountedC-Api.cpp",
    "intern/MEM_alloc_string_storage.cc",
    "MEM_Allocator.h",
    "MEM_CacheLimiter.h",
    "MEM_CacheLimiterC-Api.h",
    "MEM_RefCounted.h",
    "MEM_RefCountedC-Api.h",
    "MEM_alloc_string_storage.hh",
];

/// Link libraries (`LIB`), all private: blenlib and guardedalloc.
pub const LINK_LIBRARIES: &[&str] = &["bf::blenlib", "bf::intern::guardedalloc"];

/// Visibility of every entry in [`LINK_LIBRARIES`].
pub const LINK_VISIBILITY: &str = "PRIVATE";

/// Whether `path` (relative to `intern/memutil/`) is part of this library.
pub fn is_source(path: &str) -> bool {
    SOURCES.contains(&path)
}

/// Compilable translation units only (`.cpp` / `.cc`), headers excluded.
pub fn translation_units() -> impl Iterator<Item = &'static str> {
    SOURCES
        .iter()
        .copied()
        .filter(|p| p.ends_with(".cpp") || p.ends_with(".cc"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_and_alias() {
        assert_eq!(TARGET, "bf_intern_memutil");
        assert_eq!(ALIAS, "bf::intern::memutil");
    }

    #[test]
    fn sources_split_into_units_and_headers() {
        assert_eq!(SOURCES.len(), 9);
        assert_eq!(translation_units().count(), 3);
        assert!(is_source("MEM_CacheLimiter.h"));
        assert!(is_source("intern/MEM_alloc_string_storage.cc"));
        assert!(!is_source("MEM_guardedalloc.h"));
    }

    #[test]
    fn links_are_private_blenlib_and_guardedalloc() {
        assert_eq!(LINK_LIBRARIES, ["bf::blenlib", "bf::intern::guardedalloc"]);
        assert_eq!(LINK_VISIBILITY, "PRIVATE");
        assert!(SYSTEM_INCLUDE_DIRS.is_empty());
    }
}
