//! Build description of the `bf_intern_slim` static library (SLIM UV
//! unwrapping, derived from libigl), transcribed as data: include
//! directories, source list and link dependencies. The CMake call
//! `blender_add_lib(bf_intern_slim ...)` plus the `bf::intern::slim`
//! alias become constants here; no build logic is executed.

pub const ORIGINAL_PATH: &str = "intern/slim/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";

/// Library target name passed to `blender_add_lib`.
pub const LIBRARY_NAME: &str = "bf_intern_slim";
/// Namespaced alias target (`add_library(... ALIAS ...)`).
pub const LIBRARY_ALIAS: &str = "bf::intern::slim";

/// `INC`: private include directories, relative to `intern/slim`.
pub const INCLUDE_DIRS: &[&str] = &[".", "../../source/blender/blenlib", "../guardedalloc"];
/// `INC_SYS`: system include directories (empty upstream).
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

/// `SRC`: translation units and headers of the library, in upstream
/// order. Note some `.cpp` files (cotmatrix, doublearea, edge_lengths,
/// flip_avoiding_line_search) are absent: they are included from their
/// headers as template/inline implementations.
pub const SOURCES: &[&str] = &[
    "slim_matrix_transfer.h",
    "intern/area_compensation.cpp",
    "intern/area_compensation.h",
    "intern/cotmatrix.h",
    "intern/doublearea.h",
    "intern/edge_lengths.h",
    "intern/flip_avoiding_line_search.h",
    "intern/geometry_data_retrieval.cpp",
    "intern/geometry_data_retrieval.h",
    "intern/least_squares_relocator.cpp",
    "intern/least_squares_relocator.h",
    "intern/slim.cpp",
    "intern/slim.h",
    "intern/slim_matrix_transfer.cpp",
    "intern/slim_parametrizer.cpp",
    "intern/uv_initializer.cpp",
    "intern/uv_initializer.h",
];

/// `LIB`: linked libraries with their CMake visibility.
pub const LINK_LIBRARIES: &[(&str, &str)] = &[("PRIVATE", "bf::dependencies::eigen")];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_list_shape() {
        assert_eq!(SOURCES.len(), 17);
        assert!(SOURCES.contains(&"intern/slim.cpp"));
        assert_eq!(LINK_LIBRARIES[0].1, "bf::dependencies::eigen");
        assert!(SYSTEM_INCLUDE_DIRS.is_empty());
    }
}
