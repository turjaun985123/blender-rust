//! Port of upstream Blender file `intern/guardedalloc/CMakeLists.txt`.
//!
//! Build-description logic as data: conditional compile definitions, the
//! source/header list, link libraries, the `bf_intern_guardedalloc` library
//! target (alias `bf::intern::guardedalloc`), and the optional gtest suite.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/CMakeLists.txt";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 62;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Options that gate `add_definitions` calls in the original.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GuardedAllocBuildOptions {
    /// `HAVE_MALLOC_STATS_H`: system malloc statistics header available.
    pub have_malloc_stats_h: bool,
    /// `WITH_MEM_VALGRIND`: valgrind memcheck annotations.
    pub with_mem_valgrind: bool,
    /// `WITH_MEM_JEMALLOC`: jemalloc as the system allocator.
    pub with_mem_jemalloc: bool,
    /// `WITH_GTESTS`: build the guardedalloc test suite.
    pub with_gtests: bool,
}

/// Compile definitions the original adds for the given options, in order.
pub fn compile_definitions(options: &GuardedAllocBuildOptions) -> Vec<&'static str> {
    let mut defs = Vec::new();
    if options.have_malloc_stats_h {
        defs.push("HAVE_MALLOC_STATS_H");
    }
    if options.with_mem_valgrind {
        defs.push("WITH_MEM_VALGRIND");
    }
    if options.with_mem_jemalloc {
        defs.push("WITH_MEM_JEMALLOC");
    }
    defs
}

/// Public include directories (`INC`): just the module root.
pub const INCLUDE_DIRS: &[&str] = &["."];
/// System include directories (`INC_SYS`): empty in the original.
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

/// Sources and headers compiled into the library (`SRC`), in original order.
pub const SOURCES: &[&str] = &[
    "./intern/leak_detector.cc",
    "./intern/mallocn.cc",
    "./intern/mallocn_guarded_impl.cc",
    "./intern/mallocn_lockfree_impl.cc",
    "./intern/memory_usage.cc",
    "MEM_guardedalloc.h",
    "MEM_safe_multiply.h",
    "./intern/mallocn_inline.hh",
    "./intern/mallocn_intern.hh",
    "./intern/mallocn_intern_function_pointers.hh",
];

/// Link libraries (`LIB`), all private.
pub const LIBRARIES: &[&str] = &["bf::intern::profile", "bf::dependencies::pthreads"];
/// Library target created by `blender_add_lib`.
pub const LIBRARY_TARGET: &str = "bf_intern_guardedalloc";
/// Alias target for the library.
pub const LIBRARY_ALIAS: &str = "bf::intern::guardedalloc";

/// Test sources (`TEST_SRC`), built only with `WITH_GTESTS`.
pub const TEST_SOURCES: &[&str] = &[
    "tests/guardedalloc_alignment_test.cc",
    "tests/guardedalloc_overflow_test.cc",
    "tests/guardedalloc_safe_multiply_test.cc",
    "tests/guardedalloc_test_base.h",
];
/// Extra include directories for the test suite (`TEST_INC`).
pub const TEST_INCLUDE_DIRS: &[&str] = &["../../source/blender/blenlib"];
/// Extra link libraries for the test suite (`TEST_LIB`).
pub const TEST_LIBRARIES: &[&str] = &["bf_intern_guardedalloc", "bf_blenlib"];
/// Test suite name passed to `blender_add_test_suite_executable`.
pub const TEST_SUITE_NAME: &str = "guardedalloc";

/// Whether the test suite is built for these options.
pub fn builds_test_suite(options: &GuardedAllocBuildOptions) -> bool {
    options.with_gtests
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_options_no_definitions_no_tests() {
        let options = GuardedAllocBuildOptions::default();
        assert!(compile_definitions(&options).is_empty());
        assert!(!builds_test_suite(&options));
    }

    #[test]
    fn definitions_follow_option_order() {
        let options = GuardedAllocBuildOptions {
            have_malloc_stats_h: true,
            with_mem_valgrind: false,
            with_mem_jemalloc: true,
            with_gtests: true,
        };
        assert_eq!(
            compile_definitions(&options),
            vec!["HAVE_MALLOC_STATS_H", "WITH_MEM_JEMALLOC"]
        );
        assert!(builds_test_suite(&options));
    }

    #[test]
    fn source_list_covers_both_allocators() {
        assert!(SOURCES.contains(&"./intern/mallocn_guarded_impl.cc"));
        assert!(SOURCES.contains(&"./intern/mallocn_lockfree_impl.cc"));
        assert_eq!(TEST_SOURCES.len(), 4);
    }
}
