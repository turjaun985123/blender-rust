//! Rust equivalent of upstream Blender file `source/blender/io/common/CMakeLists.txt`.
//! Build description mirrored as data; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";
pub const TARGET: &str = "bf_io_common";
pub const INC: &[&str] = &[".", "../../makesrna"];
pub const INC_SYS: &[&str] = &[];
pub const SRC: &[&str] = &[
    "intern/abstract_hierarchy_iterator.cc", "intern/dupli_parent_finder.cc",
    "intern/dupli_persistent_id.cc", "intern/gsplat.cc", "intern/mesh_utils.cc",
    "intern/object_identifier.cc", "intern/orientation.cc", "intern/path_util.cc",
    "intern/string_utils.cc", "intern/subdiv_disabler.cc",
    "IO_abstract_hierarchy_iterator.h", "IO_dupli_persistent_id.hh", "IO_gsplat.hh",
    "IO_mesh_utils.hh", "IO_orientation.hh", "IO_path_util.hh", "IO_path_util_types.hh",
    "IO_string_utils.hh", "IO_subdiv_disabler.hh", "IO_types.hh", "IO_validate.hh",
    "intern/dupli_parent_finder.hh",
    // Listed so CMake knows it.
    "../../../../extern/fast_float/fast_float.h",
];
pub const LIB_PRIVATE: &[&str] = &[
    "bf::blenkernel", "bf::blenlib", "bf::depsgraph", "bf::dna",
    "bf::intern::clog", "bf::intern::guardedalloc", "bf::extern::fast_float",
];
/// Test suite, only built with WITH_GTESTS.
pub const TEST_SUITE: &str = "io_common";
pub const TEST_SRC: &[&str] = &[
    "intern/abstract_hierarchy_iterator_test.cc",
    "intern/object_identifier_test.cc",
    "intern/string_utils_tests.cc",
];
pub const TEST_INC: &[&str] = &["../../blenloader"];
pub const TEST_LIB: &[&str] = &["bf_blenloader_test_util", "bf_io_common"];
pub fn test_src(with_gtests: bool) -> &'static [&'static str] {
    if with_gtests { TEST_SRC } else { &[] }
}
