//! Build definition of the legacy annotation (gpencil_legacy) editor
//! library, mirroring `CMakeLists.txt` as data: include paths, sources,
//! linked libraries and the generated-RNA dependency.

pub const ORIGINAL_PATH: &str = "source/blender/editors/gpencil_legacy/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

/// Name passed to `blender_add_lib`.
pub const LIBRARY_NAME: &str = "bf_editor_gpencil_legacy";

/// `INC`: private include dirs; the makesrna entry is the build-tree dir
/// holding generated `RNA_prototypes.hh`.
pub const INCLUDE_DIRS: &[&str] = &[
    "../include",
    "../../makesrna",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];

/// `INC_SYS` (empty upstream).
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

/// `SRC` in upstream order: seven units plus the internal header.
pub const SOURCES: &[&str] = &[
    "annotate_draw.cc",
    "annotate_paint.cc",
    "editaction_gpencil.cc",
    "gpencil_data.cc",
    "gpencil_edit.cc",
    "gpencil_ops.cc",
    "gpencil_utils.cc",
    "gpencil_intern.hh",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibDependency {
    pub target: &'static str,
    pub private: bool,
}

const fn private(target: &'static str) -> LibDependency {
    LibDependency {
        target,
        private: true,
    }
}

/// `LIB` in upstream order; every entry links PRIVATE.
pub const LIBRARIES: &[LibDependency] = &[
    private("bf::animrig"),
    private("bf::blenfont"),
    private("bf::blenkernel"),
    private("bf::blenlib"),
    private("bf::blentranslation"),
    private("bf::bmesh"),
    private("bf::depsgraph"),
    private("bf::dna"),
    private("bf::gpu"),
    private("bf::imbuf"),
    private("bf::intern::guardedalloc"),
    private("bf::windowmanager"),
];

/// `add_dependencies(bf_editor_gpencil_legacy bf_rna)`.
pub const BUILD_DEPENDENCIES: &[&str] = &["bf_rna"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibraryDef {
    pub name: &'static str,
    pub include_dirs: &'static [&'static str],
    pub system_include_dirs: &'static [&'static str],
    pub sources: &'static [&'static str],
    pub libraries: &'static [LibDependency],
    pub build_dependencies: &'static [&'static str],
}

pub const LIBRARY: LibraryDef = LibraryDef {
    name: LIBRARY_NAME,
    include_dirs: INCLUDE_DIRS,
    system_include_dirs: SYSTEM_INCLUDE_DIRS,
    sources: SOURCES,
    libraries: LIBRARIES,
    build_dependencies: BUILD_DEPENDENCIES,
};

impl LibraryDef {
    pub fn translation_units(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.sources.iter().copied().filter(|s| s.ends_with(".cc"))
    }

    pub fn links(&self, target: &str) -> bool {
        self.libraries.iter().any(|l| l.target == target)
    }

    pub fn needs_generated_rna(&self) -> bool {
        self.build_dependencies.contains(&"bf_rna")
            && self.include_dirs.iter().any(|d| d.contains("makesrna"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_and_units() {
        assert_eq!(LIBRARY.sources.len(), 8);
        assert_eq!(LIBRARY.translation_units().count(), 7);
        assert!(LIBRARY.sources.contains(&"gpencil_intern.hh"));
    }

    #[test]
    fn deps() {
        assert_eq!(LIBRARY.libraries.len(), 12);
        assert!(LIBRARY.libraries.iter().all(|l| l.private));
        assert!(LIBRARY.links("bf::gpu"));
        assert!(!LIBRARY.links("bf::render"));
        assert!(LIBRARY.needs_generated_rna());
        assert!(LIBRARY.system_include_dirs.is_empty());
    }
}
