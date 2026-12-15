//! Rust equivalent of upstream Blender file `source/blender/io/fbx/CMakeLists.txt`.
//! Build description mirrored as data; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written";
pub const TARGET: &str = "bf_io_fbx";
pub const INC: &[&str] = &[
    ".", "importer", "../common", "../../editors/include", "../../makesrna",
];
pub const INC_SYS: &[&str] = &[];
pub const SRC: &[&str] = &[
    "IO_fbx.cc",
    "importer/fbx_import.cc",
    "importer/fbx_import_anim.cc",
    "importer/fbx_import_armature.cc",
    "importer/fbx_import_material.cc",
    "importer/fbx_import_mesh.cc",
    "importer/fbx_import_util.cc",
    "IO_fbx.hh",
    "importer/fbx_import.hh",
    "importer/fbx_import_anim.hh",
    "importer/fbx_import_armature.hh",
    "importer/fbx_import_material.hh",
    "importer/fbx_import_mesh.hh",
    "importer/fbx_import_util.hh",
];
pub const LIB: &[&str] = &["bf_io_common"];
pub const LIB_PRIVATE: &[&str] = &[
    "bf::animrig", "bf::blenkernel", "bf::blenlib", "bf::blentranslation",
    "bf::bmesh", "bf::depsgraph", "bf::dna", "bf::nodes", "bf::imbuf",
    "bf::intern::clog", "bf::intern::guardedalloc",
    "bf::extern::ufbx", "bf::extern::xxhash",
];
