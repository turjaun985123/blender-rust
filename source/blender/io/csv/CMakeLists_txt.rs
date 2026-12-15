//! Rust equivalent of upstream Blender file `source/blender/io/csv/CMakeLists.txt`.
//! Build description mirrored as data; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/csv/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";
pub const TARGET: &str = "bf_io_csv";
pub const INC: &[&str] = &[".", "importer", "../common", "../../blenkernel"];
pub const INC_SYS: &[&str] = &[];
pub const SRC: &[&str] = &["importer/csv_reader.cc", "IO_csv.hh"];
pub const LIB: &[&str] = &["bf_blenkernel", "bf_io_common"];
pub const LIB_PRIVATE: &[&str] = &[
    "bf::blenlib", "bf::depsgraph", "bf::dna",
    "bf::intern::guardedalloc", "bf::extern::fast_float",
];
