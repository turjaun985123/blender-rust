//! Build definition for the bf_io_stl library and its exporter test suite.

pub const ORIGINAL_PATH: &str = "source/blender/io/stl/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_io_stl";

pub const INC: &[&str] = &[
    ".",
    "exporter",
    "importer",
    "intern",
    "../common",
    "../../editors/include",
    "../../makesrna",
];

pub const INC_SYS: &[&str] = &[
    ")",
    "set(SRC",
    "IO_stl.cc",
    "importer/stl_import.cc",
    "importer/stl_import_ascii_reader.cc",
    "importer/stl_import_binary_reader.cc",
    "importer/stl_import_mesh.cc",
    "exporter/stl_export.cc",
    "exporter/stl_export_writer.cc",
    "intern/stl_data.hh",
    "IO_stl.hh",
    "importer/stl_import.hh",
    "importer/stl_import_ascii_reader.hh",
    "importer/stl_import_binary_reader.hh",
    "importer/stl_import_mesh.hh",
    "exporter/stl_export.hh",
    "exporter/stl_export_writer.hh",
];

pub const SRC: &[&str] = &[
    "IO_stl.cc",
    "importer/stl_import.cc",
    "importer/stl_import_ascii_reader.cc",
    "importer/stl_import_binary_reader.cc",
    "importer/stl_import_mesh.cc",
    "exporter/stl_export.cc",
    "exporter/stl_export_writer.cc",
    "intern/stl_data.hh",
    "IO_stl.hh",
    "importer/stl_import.hh",
    "importer/stl_import_ascii_reader.hh",
    "importer/stl_import_binary_reader.hh",
    "importer/stl_import_mesh.hh",
    "exporter/stl_export.hh",
    "exporter/stl_export_writer.hh",
];

pub const LIB: &[&str] = &[
    "bf::blenkernel",
    "bf::blenlib",
    "bf::bmesh",
    "bf::depsgraph",
    "bf::dna",
    "bf::intern::clog",
    "bf::intern::guardedalloc",
    "bf_io_common",
    "bf::extern::fast_float",
    "bf::windowmanager",
];


pub fn source_count() -> usize { SRC.len() }
pub fn has_source(name: &str) -> bool { SRC.contains(&name) }
