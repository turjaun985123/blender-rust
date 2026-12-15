//! Build definition for `bf_editor_armature`: include directories,
//! source list, link libraries and the RNA dependency, mirroring the
//! upstream CMakeLists.txt as data plus validation/rendering helpers.

pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_editor_armature";

/// `INC`: private include directories. `${CMAKE_BINARY_DIR}` entry is
/// for the generated `RNA_prototypes.hh`.
pub const INCLUDE_DIRS: &[&str] = &[
    "../include",
    "../../makesrna",
    "../../../../intern/eigen",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
/// `INC_SYS`: system include directories (none).
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];

/// `SRC`: translation units and headers of the armature editor.
pub const SOURCES: &[&str] = &[
    "armature_add.cc",
    "armature_edit.cc",
    "armature_naming.cc",
    "armature_ops.cc",
    "armature_relations.cc",
    "armature_select.cc",
    "armature_skinning.cc",
    "armature_utils.cc",
    "bone_collections.cc",
    "editarmature_undo.cc",
    "meshlaplacian.cc",
    "pose_edit.cc",
    "pose_lib_2.cc",
    "pose_select.cc",
    "pose_slide.cc",
    "pose_transform.cc",
    "pose_utils.cc",
    "armature_intern.hh",
    "meshlaplacian.h",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkVisibility { Private, Public, Interface }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkLibrary {
    pub name: &'static str,
    pub visibility: LinkVisibility,
}
const fn private(name: &'static str) -> LinkLibrary {
    LinkLibrary { name, visibility: LinkVisibility::Private }
}
/// `LIB`: all private link dependencies.
pub const LINK_LIBRARIES: &[LinkLibrary] = &[
    private("bf::animrig"),
    private("bf::asset_system"),
    private("bf::blenfont"),
    private("bf::blenkernel"),
    private("bf::blenlib"),
    private("bf::blenloader"),
    private("bf::blentranslation"),
    private("bf::depsgraph"),
    private("bf::dna"),
    private("bf::gpu"),
    private("bf::intern::clog"),
    private("bf::intern::guardedalloc"),
    private("bf::windowmanager"),
];

/// `add_dependencies(bf_editor_armature bf_rna)` for RNA_prototypes.hh.
pub const TARGET_DEPENDENCIES: &[&str] = &["bf_rna"];

pub fn compilation_units() -> Vec<&'static str> {
    SOURCES.iter().copied().filter(|s| s.ends_with(".cc")).collect()
}
pub fn headers() -> Vec<&'static str> {
    SOURCES.iter().copied()
        .filter(|s| s.ends_with(".hh") || s.ends_with(".h"))
        .collect()
}

/// Structural validation of the definition: no duplicate sources, all
/// link libraries namespaced, RNA dependency present (generated
/// header is in the include path).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefinitionError {
    DuplicateSource(&'static str),
    UnnamespacedLibrary(&'static str),
    MissingRnaDependency,
    EmptySources,
}
pub fn validate() -> Result<(), Vec<DefinitionError>> {
    let mut errors = Vec::new();
    if SOURCES.is_empty() {
        errors.push(DefinitionError::EmptySources);
    }
    for (i, source) in SOURCES.iter().enumerate() {
        if SOURCES[..i].contains(source) {
            errors.push(DefinitionError::DuplicateSource(source));
        }
    }
    for library in LINK_LIBRARIES {
        if !library.name.starts_with("bf::") {
            errors.push(DefinitionError::UnnamespacedLibrary(library.name));
        }
    }
    let uses_generated_rna = INCLUDE_DIRS.iter()
        .any(|dir| dir.contains("CMAKE_BINARY_DIR") && dir.contains("makesrna"));
    if uses_generated_rna && !TARGET_DEPENDENCIES.contains(&"bf_rna") {
        errors.push(DefinitionError::MissingRnaDependency);
    }
    if errors.is_empty() { Ok(()) } else { Err(errors) }
}

/// Render back to CMake text equivalent to the original file.
pub fn render_cmake() -> String {
    let mut out = String::new();
    out.push_str("# SPDX-FileCopyrightText: 2023 Blender Authors\n");
    out.push_str("#\n# SPDX-License-Identifier: GPL-2.0-or-later\n\n");
    out.push_str("set(INC\n");
    for dir in INCLUDE_DIRS {
        if dir.contains("CMAKE_BINARY_DIR") {
            out.push_str("  # RNA_prototypes.hh\n");
        }
        out.push_str(&format!("  {dir}\n"));
    }
    out.push_str(")\n\nset(INC_SYS\n");
    for dir in SYSTEM_INCLUDE_DIRS {
        out.push_str(&format!("  {dir}\n"));
    }
    out.push_str(")\n\nset(SRC\n");
    for source in SOURCES {
        out.push_str(&format!("  {source}\n"));
    }
    out.push_str(")\n\nset(LIB\n");
    for library in LINK_LIBRARIES {
        let visibility = match library.visibility {
            LinkVisibility::Private => "PRIVATE",
            LinkVisibility::Public => "PUBLIC",
            LinkVisibility::Interface => "INTERFACE",
        };
        out.push_str(&format!("  {visibility} {}\n", library.name));
    }
    out.push_str(")\n\n\n");
    out.push_str(&format!(
        "blender_add_lib({LIBRARY_NAME} \"${{SRC}}\" \"${{INC}}\" \"${{INC_SYS}}\" \"${{LIB}}\")\n"
    ));
    for dependency in TARGET_DEPENDENCIES {
        out.push_str(&format!(
            "\n# RNA_prototypes.hh\nadd_dependencies({LIBRARY_NAME} {dependency})\n"
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn definition_is_valid_and_complete() {
        assert_eq!(validate(), Ok(()));
        assert_eq!(compilation_units().len(), 17);
        assert_eq!(headers(), vec!["armature_intern.hh", "meshlaplacian.h"]);
        assert_eq!(LINK_LIBRARIES.len(), 13);
        assert!(LINK_LIBRARIES.iter()
            .all(|l| l.visibility == LinkVisibility::Private));
        assert!(SOURCES.contains(&"pose_lib_2.cc"));
        assert!(SOURCES.contains(&"bone_collections.cc"));
    }
    #[test]
    fn rendered_cmake_matches_structure() {
        let cmake = render_cmake();
        assert!(cmake.contains("blender_add_lib(bf_editor_armature"));
        assert!(cmake.contains("add_dependencies(bf_editor_armature bf_rna)"));
        assert!(cmake.contains("PRIVATE bf::depsgraph"));
        assert!(cmake.contains("../../../../intern/eigen"));
        for source in SOURCES {
            assert!(cmake.contains(source), "{source}");
        }
    }
}
