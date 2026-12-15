//! Rust equivalent of upstream `extern/ufbx/CMakeLists.txt`
//! (Blender Foundation, GPL-2.0-or-later): the build description for the
//! vendored ufbx FBX loader library.
//!
//! The CMake file declares one library, `extern_ufbx` (aliased
//! `bf::extern::ufbx`), built from `ufbx.c` with `ufbx.h` listed
//! alongside it. The folder itself is the public include directory;
//! there are no system include directories and no link dependencies.
//! Nine `UFBX_NO_*` preprocessor definitions turn off ufbx features
//! Blender does not use, shrinking the compiled library: subdivision,
//! tessellation, geometry cache, scene evaluation, skinning
//! evaluation, animation baking, triangulation, index generation and
//! the OBJ file format.
//!
//! This module models that description as data and can render it back
//! to equivalent CMake text.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/ufbx/CMakeLists.txt";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 34;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// The complete library declaration from the CMake file.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LibrarySpec {
    pub name: &'static str,
    pub alias: &'static str,
    /// Public include directories (`INC`), with visibility keywords.
    pub include_dirs: &'static [&'static str],
    /// System include directories (`INC_SYS`); empty upstream.
    pub system_include_dirs: &'static [&'static str],
    /// Sources (`SRC`): the translation unit and its header.
    pub sources: &'static [&'static str],
    /// Link dependencies (`LIB`); empty upstream.
    pub libraries: &'static [&'static str],
    /// Preprocessor definitions (`add_definitions`), without the `-D`
    /// prefix CMake adds.
    pub definitions: &'static [&'static str],
}

/// ufbx features disabled because Blender does not use them, in the
/// order the CMake file lists them.
pub const DISABLED_FEATURES: &[&str] = &[
    "UFBX_NO_SUBDIVISION",
    "UFBX_NO_TESSELLATION",
    "UFBX_NO_GEOMETRY_CACHE",
    "UFBX_NO_SCENE_EVALUATION",
    "UFBX_NO_SKINNING_EVALUATION",
    "UFBX_NO_ANIMATION_BAKING",
    "UFBX_NO_TRIANGULATION",
    "UFBX_NO_INDEX_GENERATION",
    "UFBX_NO_FORMAT_OBJ",
];

/// The `extern_ufbx` library exactly as declared upstream.
pub const LIBRARY: LibrarySpec = LibrarySpec {
    name: "extern_ufbx",
    alias: "bf::extern::ufbx",
    include_dirs: &["PUBLIC ."],
    system_include_dirs: &[],
    sources: &["ufbx.c", "ufbx.h"],
    libraries: &[],
    definitions: DISABLED_FEATURES,
};

impl LibrarySpec {
    /// Sources the build system actually compiles (the `.c` file; the
    /// header is listed for IDE visibility).
    pub fn translation_units(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.sources.iter().copied().filter(|s| s.ends_with(".c"))
    }

    /// Whether a given ufbx feature macro is disabled by this build.
    pub fn is_feature_disabled(&self, feature_macro: &str) -> bool {
        self.definitions.contains(&feature_macro)
    }

    /// Render the equivalent CMake declaration.
    pub fn render_cmake(&self) -> String {
        fn set_block(out: &mut String, name: &str, items: &[&str]) {
            out.push_str(&format!("set({name}\n"));
            for item in items {
                out.push_str(&format!("  {item}\n"));
            }
            out.push_str(")\n\n");
        }
        let mut out = String::new();
        set_block(&mut out, "INC", self.include_dirs);
        set_block(&mut out, "INC_SYS", self.system_include_dirs);
        set_block(&mut out, "SRC", self.sources);
        set_block(&mut out, "LIB", self.libraries);
        out.push_str("add_definitions(\n");
        out.push_str("  # Turn off ufbx features that Blender does not use\n");
        for def in self.definitions {
            out.push_str(&format!("  -D{def}\n"));
        }
        out.push_str(")\n\n");
        out.push_str(&format!(
            "blender_add_lib({} \"${{SRC}}\" \"${{INC}}\" \"${{INC_SYS}}\" \"${{LIB}}\")\n",
            self.name
        ));
        out.push_str(&format!("add_library({} ALIAS {})\n", self.alias, self.name));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_c_file_is_compiled() {
        assert_eq!(LIBRARY.translation_units().collect::<Vec<_>>(), vec!["ufbx.c"]);
        assert!(LIBRARY.sources.contains(&"ufbx.h"));
        assert!(LIBRARY.libraries.is_empty());
        assert!(LIBRARY.system_include_dirs.is_empty());
    }

    #[test]
    fn nine_features_disabled() {
        assert_eq!(DISABLED_FEATURES.len(), 9);
        assert!(LIBRARY.is_feature_disabled("UFBX_NO_SUBDIVISION"));
        assert!(LIBRARY.is_feature_disabled("UFBX_NO_FORMAT_OBJ"));
        assert!(!LIBRARY.is_feature_disabled("UFBX_NO_ANIMATION"));
    }

    #[test]
    fn rendered_cmake_keeps_key_facts() {
        let text = LIBRARY.render_cmake();
        assert!(text.contains("-DUFBX_NO_SKINNING_EVALUATION"));
        assert!(text.contains("blender_add_lib(extern_ufbx"));
        assert!(text.contains("add_library(bf::extern::ufbx ALIAS extern_ufbx)"));
    }
}
