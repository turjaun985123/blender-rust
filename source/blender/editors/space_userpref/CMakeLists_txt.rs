//! Build description mirror: include paths, sources and link libraries
//! for the `bf_editor_space_userpref` editor library, including conditional additions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_userpref/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibrarySpec {
    pub name: &'static str,
    pub include_dirs: &'static [&'static str],
    pub system_include_dirs: &'static [&'static str],
    pub sources: &'static [&'static str],
    /// Link libraries; `PRIVATE` entries keep their visibility prefix.
    pub libraries: &'static [&'static str],
    /// Targets that must be built first (generated RNA headers).
    pub dependencies: &'static [&'static str],
}

pub const SPEC: LibrarySpec = LibrarySpec {
    name: "bf_editor_space_userpref",
    include_dirs: &[
        "../asset",
        "../include",
        "../../makesrna",
        "${CMAKE_BINARY_DIR}/source/blender/makesrna",
    ],
    system_include_dirs: &[],
    sources: &[
        "space_userpref.cc",
        "userpref_asset_libraries_list.cc",
        "userpref_ops.cc",
        "userpref_panels.cc",
        "userpref_intern.hh",
    ],
    libraries: &[
        "PRIVATE bf::asset_system",
        "PRIVATE bf::blenkernel",
        "PRIVATE bf::blenlib",
        "PRIVATE bf::blenloader",
        "PRIVATE bf::blentranslation",
        "PRIVATE bf::dna",
        "PRIVATE bf::intern::guardedalloc",
        "PRIVATE bf::windowmanager",
    ],
    dependencies: &["bf_rna"],
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spec_is_complete() {
        assert!(!SPEC.sources.is_empty());
        assert!(SPEC.dependencies.contains(&"bf_rna"));
        assert_eq!(SPEC.sources.len(), 5);
    }
}
