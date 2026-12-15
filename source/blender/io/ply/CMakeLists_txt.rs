//! Rust equivalent of upstream Blender file `source/blender/io/ply/CMakeLists.txt`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/ply/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 81;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME:&str="bf_io_ply";
pub const INCLUDE_DIRS:&[&str]=&[".","exporter","importer","intern","../common","../../editors/include","../../makesrna"];
pub const SOURCES:&[&str]=&["exporter/ply_export.cc","exporter/ply_export_data.cc","exporter/ply_export_header.cc",
 "exporter/ply_export_load_plydata.cc","exporter/ply_file_buffer.cc","exporter/ply_file_buffer_ascii.cc",
 "exporter/ply_file_buffer_binary.cc","importer/ply_import.cc","importer/ply_import_buffer.cc",
 "importer/ply_import_data.cc","importer/ply_import_gsplat.cc","importer/ply_import_mesh.cc","IO_ply.cc",
 "exporter/ply_export.hh","exporter/ply_export_data.hh","exporter/ply_export_header.hh",
 "exporter/ply_export_load_plydata.hh","exporter/ply_file_buffer.hh","exporter/ply_file_buffer_ascii.hh",
 "exporter/ply_file_buffer_binary.hh","importer/ply_import.hh","importer/ply_import_buffer.hh",
 "importer/ply_import_data.hh","importer/ply_import_gsplat.hh","importer/ply_import_mesh.hh","IO_ply.hh",
 "intern/ply_data.hh"];
pub const LIBRARIES:&[&str]=&["bf::blenkernel","bf::blenlib","bf::bmesh","bf::depsgraph","bf::dna",
 "bf::geometry","bf::intern::clog","bf::intern::guardedalloc","bf_io_common","bf::extern::fast_float","bf::windowmanager"];
pub const TEST_SOURCES:&[&str]=&["tests/io_ply_exporter_test.cc","tests/io_ply_import_gsplat_test.cc","tests/io_ply_importer_test.cc"];
pub const TEST_LIBRARIES:&[&str]=&["bf_io_ply","bf_blenloader_test_util"];
#[cfg(test)] mod tests{use super::*;#[test] fn manifest(){assert_eq!(SOURCES.len(),27);assert_eq!(TEST_SOURCES.len(),3);}}
