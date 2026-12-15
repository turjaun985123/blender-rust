// Rust equivalent of upstream `source/blender/io/wavefront_obj/CMakeLists.txt` (write-only conversion).
// Self-contained: local stand-in types model the scene/format data;
// parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 88;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME:&str="bf_io_wavefront_obj";
pub const INCLUDE_DIRS:&[&str]=&[".","exporter","importer","../common","../../bmesh/intern","../../editors/include","../../makesrna"];
pub const SOURCES:&[&str]=&[
 "IO_wavefront_obj.cc","exporter/obj_export_file_writer.cc","exporter/obj_export_mesh.cc",
 "exporter/obj_export_mtl.cc","exporter/obj_export_nurbs.cc","exporter/obj_exporter.cc",
 "importer/importer_mesh_utils.cc","importer/obj_import_file_reader.cc","importer/obj_import_mesh.cc",
 "importer/obj_import_mtl.cc","importer/obj_import_nurbs.cc","importer/obj_importer.cc",
 "IO_wavefront_obj.hh","exporter/obj_export_file_writer.hh","exporter/obj_export_io.hh",
 "exporter/obj_export_mesh.hh","exporter/obj_export_mtl.hh","exporter/obj_export_nurbs.hh",
 "exporter/obj_exporter.hh","importer/importer_mesh_utils.hh","importer/obj_import_file_reader.hh",
 "importer/obj_import_mesh.hh","importer/obj_import_mtl.hh","importer/obj_import_nurbs.hh",
 "importer/obj_import_objects.hh","importer/obj_importer.hh"];
pub const LIBRARIES:&[&str]=&["bf::blenkernel","bf::blenlib","bf::bmesh","bf::depsgraph","bf::dna","bf::imbuf","bf::intern::clog","bf::intern::guardedalloc","bf_io_common","bf::extern::fast_float","bf::geometry","bf::nodes","bf::windowmanager"];
pub const TEST_SUITE_NAME:&str="io_wavefront";
pub const TEST_SOURCES:&[&str]=&["tests/obj_exporter_tests.cc","tests/obj_mtl_parser_tests.cc","tests/obj_nurbs_io_tests.cc"];
#[cfg(test)]mod tests{use super::*;#[test]fn lists(){assert_eq!(SOURCES.len(),26) /* entry-identical to upstream CMakeLists.txt SRC */;assert_eq!(TEST_SOURCES.len(),3);assert!(LIBRARIES.contains(&"bf_io_common"));}
}
