// Rust mirror of upstream Blender `source/blender/io/alembic/CMakeLists.txt`.
//
// The original declares the `bf_io_alembic` library: include directories,
// the source/header list (intern readers, exporter writers, public header),
// link libraries, and a gtest suite gated on `WITH_GTESTS`. This module
// encodes those lists as data with small query helpers; actually invoking
// CMake / compiling is out of scope for a data mirror.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 109;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Library target created by `blender_add_lib` in the original.
pub const LIBRARY_NAME: &str = "bf_io_alembic";

/// `INC`: private include directories, in original order.
pub const INC: &[&str] = &[
    ".",
    "../common",
    "../../editors/include",
    "../../makesrna",
    "../../../../intern/utfconv",
];

/// `INC_SYS`: system include directories (empty in the original).
pub const INC_SYS: &[&str] = &[];

/// `SRC`: translation units and headers, in original order (blank-line
/// groups preserved as comments).
pub const SRC: &[&str] = &[
    // intern/ readers and C-API
    "intern/abc_axis_conversion.cc",
    "intern/abc_customdata.cc",
    "intern/abc_keyframing.cc",
    "intern/abc_reader_archive.cc",
    "intern/abc_reader_camera.cc",
    "intern/abc_reader_curves.cc",
    "intern/abc_reader_mesh.cc",
    "intern/abc_reader_nurbs.cc",
    "intern/abc_reader_object.cc",
    "intern/abc_reader_points.cc",
    "intern/abc_reader_transform.cc",
    "intern/abc_util.cc",
    "intern/alembic_capi.cc",
    // exporter/ writers
    "exporter/abc_archive.cc",
    "exporter/abc_custom_props.cc",
    "exporter/abc_export_capi.cc",
    "exporter/abc_hierarchy_iterator.cc",
    "exporter/abc_writer_abstract.cc",
    "exporter/abc_writer_attribute.cc",
    "exporter/abc_writer_camera.cc",
    "exporter/abc_writer_curves.cc",
    "exporter/abc_writer_hair.cc",
    "exporter/abc_writer_instance.cc",
    "exporter/abc_writer_mball.cc",
    "exporter/abc_writer_mesh.cc",
    "exporter/abc_writer_nurbs.cc",
    "exporter/abc_writer_points.cc",
    "exporter/abc_writer_transform.cc",
    // public + intern headers
    "ABC_alembic.h",
    "intern/abc_axis_conversion.h",
    "intern/abc_customdata.h",
    "intern/abc_keyframing.h",
    "intern/abc_reader_archive.h",
    "intern/abc_reader_camera.h",
    "intern/abc_reader_curves.h",
    "intern/abc_reader_mesh.h",
    "intern/abc_reader_nurbs.h",
    "intern/abc_reader_object.h",
    "intern/abc_reader_points.h",
    "intern/abc_reader_transform.h",
    "intern/abc_util.h",
    // exporter headers
    "exporter/abc_archive.h",
    "exporter/abc_custom_props.h",
    "exporter/abc_hierarchy_iterator.h",
    "exporter/abc_writer_abstract.h",
    "exporter/abc_writer_attribute.h",
    "exporter/abc_writer_camera.h",
    "exporter/abc_writer_curves.h",
    "exporter/abc_writer_hair.h",
    "exporter/abc_writer_instance.h",
    "exporter/abc_writer_mball.h",
    "exporter/abc_writer_mesh.h",
    "exporter/abc_writer_nurbs.h",
    "exporter/abc_writer_points.h",
    "exporter/abc_writer_transform.h",
];

/// One `LIB` entry: CMake link visibility plus target name. `bf_io_common`
/// is the only entry without an explicit `PRIVATE` keyword.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LibEntry {
    pub private: bool,
    pub target: &'static str,
}

const fn private(target: &'static str) -> LibEntry {
    LibEntry {
        private: true,
        target,
    }
}

/// `LIB`: link libraries, in original order.
pub const LIB: &[LibEntry] = &[
    private("bf::animrig"),
    private("bf::blenkernel"),
    private("bf::blenlib"),
    private("bf::blenloader"),
    private("bf::blentranslation"),
    private("bf::bmesh"),
    private("bf::depsgraph"),
    private("bf::dna"),
    private("bf::nodes"),
    private("bf::intern::clog"),
    private("bf::intern::guardedalloc"),
    LibEntry {
        private: false,
        target: "bf_io_common",
    },
    private("bf::windowmanager"),
    private("bf::dependencies::optional::alembic"),
    private("bf::dependencies::openexr"),
];

/// `TEST_SRC` of the `WITH_GTESTS`-gated `io_alembic` test suite.
pub const TEST_SRC: &[&str] = &["tests/abc_export_test.cc", "tests/abc_matrix_test.cc"];

/// `TEST_INC` (empty in the original).
pub const TEST_INC: &[&str] = &[];

/// `TEST_LIB`: the test suite links the library itself.
pub const TEST_LIB: &[&str] = &["bf_io_alembic"];

/// Name passed to `blender_add_test_suite_lib`.
pub const TEST_SUITE_NAME: &str = "io_alembic";

/// Whether the gtest suite is declared: mirrors `if(WITH_GTESTS)`.
pub fn test_suite_enabled(with_gtests: bool) -> bool {
    with_gtests
}

/// `.cc` entries of `SRC` (the actual translation units).
pub fn translation_units() -> Vec<&'static str> {
    SRC.iter().copied().filter(|s| s.ends_with(".cc")).collect()
}

/// `.h` entries of `SRC`.
pub fn headers() -> Vec<&'static str> {
    SRC.iter().copied().filter(|s| s.ends_with(".h")).collect()
}

/// Entries of `SRC` under a subdirectory prefix such as `"exporter/"`.
pub fn sources_under(prefix: &str) -> Vec<&'static str> {
    SRC.iter().copied().filter(|s| s.starts_with(prefix)).collect()
}

/// Whether `target` appears in `LIB`, and with which visibility.
pub fn lib_visibility(target: &str) -> Option<bool> {
    LIB.iter().find(|e| e.target == target).map(|e| e.private)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_match_original_counts() {
        assert_eq!(INC.len(), 5);
        assert!(INC_SYS.is_empty());
        assert_eq!(SRC.len(), 55); // 28 .cc + 27 headers, entry-identical to upstream CMakeLists.txt
        assert_eq!(translation_units().len(), 28);
        assert_eq!(headers().len(), 27);
        assert_eq!(LIB.len(), 15);
        assert_eq!(TEST_SRC.len(), 2);
        assert!(TEST_INC.is_empty());
        assert_eq!(TEST_LIB, &["bf_io_alembic"]);
    }

    #[test]
    fn grouping_and_visibility() {
        assert_eq!(sources_under("intern/").len(), 25);
        assert_eq!(sources_under("exporter/").len(), 29); // 15 .cc + 14 headers upstream
        assert!(SRC.contains(&"ABC_alembic.h"));
        assert_eq!(lib_visibility("bf_io_common"), Some(false));
        assert_eq!(lib_visibility("bf::dna"), Some(true));
        assert_eq!(
            lib_visibility("bf::dependencies::optional::alembic"),
            Some(true)
        );
        assert_eq!(lib_visibility("bf::missing"), None);
        assert!(test_suite_enabled(true));
        assert!(!test_suite_enabled(false));
    }
}
