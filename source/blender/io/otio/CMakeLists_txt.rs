//! Rust equivalent of upstream Blender file `source/blender/io/otio/CMakeLists.txt`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/otio/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME:&str="bf_io_otio";
pub const INCLUDE_DIRS:&[&str]=&[".","exporter","importer","intern","../../editors/include","../../makesrna"];
pub const SOURCES:&[&str]=&["IO_otio.cc","exporter/otio_export.cc","exporter/otio_export_resolve.cc",
 "importer/otio_import.cc","importer/otio_import_kdenlive.cc","importer/otio_import_resolve.cc",
 "intern/otio_metadata.cc","intern/otio_resolve.cc","IO_otio.hh","exporter/otio_export.hh",
 "exporter/otio_export_resolve.hh","importer/otio_import.hh","importer/otio_import_kdenlive.hh",
 "importer/otio_import_resolve.hh","intern/otio_metadata.hh","intern/otio_resolve.hh"];
pub const LIBRARIES:&[&str]=&["bf::animrig","bf::blenkernel","bf::blenlib","bf::blentranslation",
 "bf::depsgraph","bf::dna","bf::gpu","bf::intern::clog","bf::intern::guardedalloc","bf::imbuf",
 "bf::sequencer","bf::windowmanager","bf::dependencies::optional::opentimelineio"];
pub const TEST_SOURCES:&[&str]=&["tests/otio_round_trip_test.cc"];
pub const TEST_LIBRARIES:&[&str]=&["bf_io_otio","bf_blenloader_test_util","bf::render",
 "bf::dependencies::optional::audaspace","bf::dependencies::optional::ffmpeg"];
pub fn depends_on_rna()->bool{true} // add_dependencies(bf_io_otio bf_rna)
#[cfg(test)] mod tests{use super::*;#[test] fn manifest(){assert_eq!(SOURCES.len(),16);assert!(LIBRARIES.iter().any(|l|l.contains("opentimelineio")));}}
