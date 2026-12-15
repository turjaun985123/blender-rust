//! Build definition for the bf_io_spz library and its header test suite.

pub const ORIGINAL_PATH: &str = "source/blender/io/spz/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_io_spz";

pub const INC: &[&str] = &[
    ".",
    "intern",
    "../common",
    "../../makesrna",
];

pub const INC_SYS: &[&str] = &[
    ")",
    "set(SRC",
    "IO_spz.cc",
    "importer/spz_import.cc",
    "IO_spz.hh",
    "importer/spz_import.hh",
    "intern/spz_header.cc",
    "intern/spz_header.hh",
    "intern/spz_read.cc",
    "intern/spz_read.hh",
    "intern/spz_read_common.cc",
    "intern/spz_read_common.hh",
    "intern/spz_read_gzip.cc",
    "intern/spz_read_ngsp.cc",
];

pub const SRC: &[&str] = &[
    "IO_spz.cc",
    "importer/spz_import.cc",
    "IO_spz.hh",
    "importer/spz_import.hh",
    "intern/spz_header.cc",
    "intern/spz_header.hh",
    "intern/spz_read.cc",
    "intern/spz_read.hh",
    "intern/spz_read_common.cc",
    "intern/spz_read_common.hh",
    "intern/spz_read_gzip.cc",
    "intern/spz_read_ngsp.cc",
];

pub const LIB: &[&str] = &[
    "bf::blenlib",
    "bf::blenkernel",
    "bf::blentranslation",
    "bf::dna",
    "bf::depsgraph",
    "bf_io_common",
    "bf::intern::guardedalloc",
    "bf::intern::clog",
    "bf::dependencies::zlib",
    "bf::dependencies::zstd",
];


pub fn source_count() -> usize { SRC.len() }
pub fn has_source(name: &str) -> bool { SRC.contains(&name) }
