//! Build description as data: sources, includes, link libraries, conditionals.
pub const ORIGINAL_PATH: &str = "source/blender/editors/render/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written";
pub const LIBRARY: &str = "bf_editor_render";
pub const SOURCES: &[&str] = &[
    "render_internal.cc",
    "render_opengl.cc",
    "render_ops.cc",
    "render_preview.cc",
    "render_shading.cc",
    "render_texture_cache.cc",
    "render_update.cc",
    "render_view.cc",
    "render_intern.hh",
];
pub const INCLUDE_DIRS: &[&str] = &[
    "../include",
    "../../makesrna",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const LINK_LIBRARIES: &[&str] = &[
    "bf::blenkernel",
    "bf::blenlib",
    "bf::blenloader",
    "bf::blentranslation",
    "bf::bmesh",
    "bf::depsgraph",
    "bf::dna",
    "bf::draw",
    "bf::gpu",
    "bf::imbuf",
    "bf::imbuf::movie",
    "bf::intern::clog",
    "bf::intern::guardedalloc",
    "bf::animrig",
    "bf::nodes",
    "bf::render",
    "bf::sequencer",
    "bf::windowmanager",
];
pub const DEPENDS_ON: &[&str] = &["bf_rna"]; // for RNA_prototypes.hh
#[derive(Clone, Copy, Debug, Default)]
pub struct BuildOptions { pub headless: bool, pub freestyle: bool, pub cycles: bool }
pub fn extra_libraries(o: BuildOptions) -> Vec<&'static str> {
    if o.headless { Vec::new() } else { vec!["bf_editor_datafiles"] } }
pub fn defines(o: BuildOptions) -> Vec<&'static str> { let mut d = Vec::new();
    if o.headless { d.push("WITH_HEADLESS"); }
    if o.freestyle { d.push("WITH_FREESTYLE"); }
    if o.cycles { d.push("WITH_CYCLES"); } d }
pub fn extra_includes(o: BuildOptions) -> Vec<&'static str> { let mut v = Vec::new();
    if o.freestyle { v.push("../../freestyle"); }
    if o.cycles { v.push("../../../../intern/cycles/blender"); } v }

pub fn source_count() -> usize { SOURCES.len() }
pub fn links(lib: &str) -> bool { LINK_LIBRARIES.contains(&lib) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn sane() { assert!(!SOURCES.is_empty()); assert!(links("bf::dna")); } }
