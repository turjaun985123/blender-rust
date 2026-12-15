//! Rust equivalent of upstream `extern/volk/CMakeLists.txt`
//! (Blender Foundation, GPL-2.0-or-later): the build description for the
//! vendored volk Vulkan loader library.
//!
//! The CMake file declares one library, `extern_volk` (aliased
//! `bf::extern::volk`), whose only real translation unit is
//! `volk_impl.cc`. `volk.c` is listed so it shows up in IDE projects but
//! is marked header-only, because `volk.h` includes it when
//! `VOLK_IMPLEMENTATION` is defined; compiling it separately would
//! duplicate every symbol. The public include directory is the folder
//! itself and the only link dependency is the optional Vulkan target.
//!
//! This module models that description as data and can render it back to
//! equivalent CMake text.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/volk/CMakeLists.txt";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 32;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// One source entry of the library, with its build role.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SourceFile {
    pub path: &'static str,
    /// True when listed for IDE visibility only, never compiled alone.
    pub header_only: bool,
}

/// The complete library declaration from the CMake file.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LibrarySpec {
    pub name: &'static str,
    pub alias: &'static str,
    /// Public include directories (`INC`).
    pub include_dirs: &'static [&'static str],
    /// System include directories (`INC_SYS`); empty upstream.
    pub system_include_dirs: &'static [&'static str],
    pub sources: &'static [SourceFile],
    /// Link dependencies with visibility, as written (`LIB`).
    pub libraries: &'static [&'static str],
}

/// Files in the target but never compiled on their own: `volk.c` is
/// textually included by `volk.h` under `VOLK_IMPLEMENTATION`.
pub const VOLK_HEADER_UNITS: &[&str] = &["volk.c"];

/// The `extern_volk` library exactly as declared upstream.
pub const LIBRARY: LibrarySpec = LibrarySpec {
    name: "extern_volk",
    alias: "bf::extern::volk",
    include_dirs: &["PUBLIC ."],
    system_include_dirs: &[],
    sources: &[
        SourceFile { path: "volk_impl.cc", header_only: false },
        SourceFile { path: "volk.h", header_only: false },
        SourceFile { path: "volk.c", header_only: true },
    ],
    libraries: &["PUBLIC bf::dependencies::optional::vulkan"],
};

impl LibrarySpec {
    /// Sources the build system actually compiles.
    pub fn translation_units(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.sources
            .iter()
            .filter(|s| !s.header_only && s.path.ends_with(".cc"))
            .map(|s| s.path)
    }

    /// Render the equivalent CMake declaration.
    pub fn render_cmake(&self) -> String {
        let mut out = String::new();
        out.push_str("set(INC\n");
        for dir in self.include_dirs {
            out.push_str(&format!("  {dir}\n"));
        }
        out.push_str(")\n\nset(INC_SYS\n");
        for dir in self.system_include_dirs {
            out.push_str(&format!("  {dir}\n"));
        }
        out.push_str(")\n\nset(VOLK_HEADER_UNITS\n");
        for unit in VOLK_HEADER_UNITS {
            out.push_str(&format!("  {unit}\n"));
        }
        out.push_str(
            ")\nset_source_files_properties(${VOLK_HEADER_UNITS} PROPERTIES HEADER_FILE_ONLY TRUE)\n\nset(SRC\n",
        );
        for src in self.sources {
            if src.header_only {
                out.push_str("  ${VOLK_HEADER_UNITS}\n");
            } else {
                out.push_str(&format!("  {}\n", src.path));
            }
        }
        out.push_str(")\n\nset(LIB\n");
        for lib in self.libraries {
            out.push_str(&format!("  {lib}\n"));
        }
        out.push_str(&format!(
            ")\n\nblender_add_lib({} \"${{SRC}}\" \"${{INC}}\" \"${{INC_SYS}}\" \"${{LIB}}\")\nadd_library({} ALIAS {})\n",
            self.name, self.alias, self.name
        ));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_impl_is_compiled() {
        assert_eq!(LIBRARY.translation_units().collect::<Vec<_>>(), vec!["volk_impl.cc"]);
        assert!(LIBRARY.sources.iter().any(|s| s.path == "volk.c" && s.header_only));
    }

    #[test]
    fn rendered_cmake_keeps_key_facts() {
        let text = LIBRARY.render_cmake();
        assert!(text.contains("HEADER_FILE_ONLY TRUE"));
        assert!(text.contains("bf::dependencies::optional::vulkan"));
        assert!(text.contains("add_library(bf::extern::volk ALIAS extern_volk)"));
    }
}
