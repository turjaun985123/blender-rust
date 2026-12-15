//! Rust equivalent of upstream Blender file `source/blender/io/grease_pencil/CMakeLists.txt`.
//! Build description mirrored as data; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/grease_pencil/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";
pub const TARGET: &str = "bf_io_grease_pencil";
pub const INC: &[&str] = &[
    ".", "../common", "../../editors/include", "../../makesdna", "../../makesrna",
    "../../../../intern/guardedalloc", "../../../../intern/utfconv",
];
pub const INC_SYS: &[&str] = &[];
pub const SRC: &[&str] = &[
    "intern/grease_pencil_io.cc",
    "intern/grease_pencil_io_import_svg.cc",
    "grease_pencil_io.hh",
    "intern/grease_pencil_io_intern.hh",
];
pub const SRC_WITH_PUGIXML: &[&str] = &["intern/grease_pencil_io_export_svg.cc"];
pub const SRC_WITH_HARU: &[&str] = &["intern/grease_pencil_io_export_pdf.cc"];
pub const LIB: &[&str] = &["bf_io_common"];
pub const LIB_PRIVATE: &[&str] = &[
    "bf::blenkernel", "bf::blenlib", "bf::blenloader", "bf::bmesh",
    "bf::depsgraph", "bf::dna", "bf::functions", "bf::geometry",
    "bf::intern::clog", "bf::intern::guardedalloc", "bf::windowmanager",
    "bf::dependencies::thorvg", "bf::dependencies::optional::pugixml",
    "bf::dependencies::optional::haru",
];
pub fn src(with_pugixml: bool, with_haru: bool) -> Vec<&'static str> {
    let mut out: Vec<&str> = SRC.to_vec();
    if with_pugixml { out.extend_from_slice(SRC_WITH_PUGIXML); }
    if with_haru { out.extend_from_slice(SRC_WITH_HARU); }
    out
}
