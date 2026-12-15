//! Build definition for the status bar editor library.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_statusbar/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";

/// Library target name.
pub const LIBRARY_NAME: &str = "bf_editor_space_statusbar";
/// Source files in the library.
pub const SOURCES: &[&str] = &["space_statusbar.cc"];
/// Include directories (relative to the editor folder).
pub const INCLUDE_DIRS: &[&str] = &[
    "../include",
    "../../makesrna",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
/// Linked libraries, all PRIVATE.
pub const LIBRARIES: &[&str] = &[
    "bf::blenkernel", "bf::blenlib", "bf::blenloader", "bf::blentranslation",
    "bf::dna", "bf::gpu", "bf::intern::guardedalloc", "bf::windowmanager",
];
/// Build-order dependency (RNA prototypes / DNA offsets).
pub const DEPENDENCIES: &[&str] = &["bf_rna"];

/// Render the equivalent CMake fragment.
pub fn cmake_fragment() -> String {
    let mut out = String::new();
    out.push_str("set(INC\n");
    for dir in INCLUDE_DIRS { out.push_str(&format!("  {dir}\n")); }
    out.push_str(")\n\nset(SRC\n");
    for src in SOURCES { out.push_str(&format!("  {src}\n")); }
    out.push_str(")\n\nset(LIB\n");
    for lib in LIBRARIES { out.push_str(&format!("  PRIVATE {lib}\n")); }
    out.push_str(")\n\n");
    out.push_str(&format!(
        "blender_add_lib({LIBRARY_NAME} \"${{SRC}}\" \"${{INC}}\" \"${{INC_SYS}}\" \"${{LIB}}\")\n"));
    for dep in DEPENDENCIES {
        out.push_str(&format!("add_dependencies({LIBRARY_NAME} {dep})\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fragment_mentions_target_and_deps() {
        let text = cmake_fragment();
        assert!(text.contains("bf_editor_space_statusbar"));
        assert!(text.contains("space_statusbar.cc"));
        assert!(text.contains("add_dependencies(bf_editor_space_statusbar bf_rna)"));
        assert_eq!(LIBRARIES.len(), 8);
    }
}
