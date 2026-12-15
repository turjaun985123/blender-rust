//! Rust equivalent of upstream
//! `extern/vulkan_memory_allocator/CMakeLists.txt`
//! (Blender Foundation, GPL-2.0-or-later): the build description for the
//! vendored Vulkan Memory Allocator (VMA) library.
//!
//! The CMake file declares one library, `extern_vulkan_memory_allocator`
//! (aliased `bf::extern::vulkan_memory_allocator`), built from the single
//! implementation translation unit `vk_mem_alloc_impl.cc` plus the public
//! header. It publicly depends on volk, exposes its own folder as the
//! public include directory, and — for GNU and Clang C compilers —
//! publicly disables the nullability-completeness warning that the VMA
//! header would otherwise trigger in consumers.
//!
//! This module models that description as data, including the
//! compiler-conditional compile option, and can render it back to
//! equivalent CMake text.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/vulkan_memory_allocator/CMakeLists.txt";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 29;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// C compiler families the conditional option distinguishes. The upstream
/// test is `CMAKE_C_COMPILER_ID STREQUAL "GNU"` or `MATCHES "Clang"`,
/// so e.g. `AppleClang` also matches the second branch.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CCompiler {
    Gnu,
    Clang,
    AppleClang,
    Other,
}

impl CCompiler {
    /// Classify a `CMAKE_C_COMPILER_ID` value the way the upstream
    /// condition does.
    pub fn from_cmake_id(id: &str) -> Self {
        if id == "GNU" {
            CCompiler::Gnu
        } else if id.contains("Clang") {
            if id == "AppleClang" {
                CCompiler::AppleClang
            } else {
                CCompiler::Clang
            }
        } else {
            CCompiler::Other
        }
    }

    /// Whether the upstream `if(...)` around `target_compile_options`
    /// is taken for this compiler.
    pub fn gets_nullability_waiver(self) -> bool {
        matches!(self, CCompiler::Gnu | CCompiler::Clang | CCompiler::AppleClang)
    }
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
    pub sources: &'static [&'static str],
    /// Link dependencies with visibility, as written (`LIB`).
    pub libraries: &'static [&'static str],
}

/// Compile option applied publicly to GNU/Clang consumers.
pub const NULLABILITY_WAIVER: &str = "-Wno-nullability-completeness";

/// The `extern_vulkan_memory_allocator` library exactly as declared.
pub const LIBRARY: LibrarySpec = LibrarySpec {
    name: "extern_vulkan_memory_allocator",
    alias: "bf::extern::vulkan_memory_allocator",
    include_dirs: &["PUBLIC ."],
    system_include_dirs: &[],
    sources: &["vk_mem_alloc_impl.cc", "vk_mem_alloc.h"],
    libraries: &["PUBLIC bf::extern::volk"],
};

impl LibrarySpec {
    /// Public compile options for a given C compiler.
    pub fn compile_options(&self, compiler: CCompiler) -> &'static [&'static str] {
        if compiler.gets_nullability_waiver() {
            &[NULLABILITY_WAIVER]
        } else {
            &[]
        }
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
        out.push_str(")\n\nset(SRC\n");
        for src in self.sources {
            out.push_str(&format!("  {src}\n"));
        }
        out.push_str(")\n\nset(LIB\n");
        for lib in self.libraries {
            out.push_str(&format!("  {lib}\n"));
        }
        out.push_str(&format!(
            ")\n\nblender_add_lib({} \"${{SRC}}\" \"${{INC}}\" \"${{INC_SYS}}\" \"${{LIB}}\")\nadd_library({} ALIAS {})\n\n",
            self.name, self.alias, self.name
        ));
        out.push_str(&format!(
            "if((CMAKE_C_COMPILER_ID STREQUAL \"GNU\") OR (CMAKE_C_COMPILER_ID MATCHES \"Clang\"))\n  target_compile_options({}\n    PUBLIC \"{NULLABILITY_WAIVER}\"\n  )\nendif()\n",
            self.name
        ));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waiver_only_for_gnu_and_clang() {
        for id in ["GNU", "Clang", "AppleClang"] {
            assert_eq!(
                LIBRARY.compile_options(CCompiler::from_cmake_id(id)),
                &[NULLABILITY_WAIVER],
                "{id}"
            );
        }
        assert!(LIBRARY.compile_options(CCompiler::from_cmake_id("MSVC")).is_empty());
    }

    #[test]
    fn rendered_cmake_keeps_key_facts() {
        let text = LIBRARY.render_cmake();
        assert!(text.contains("PUBLIC bf::extern::volk"));
        assert!(text.contains("vk_mem_alloc_impl.cc"));
        assert!(text.contains(
            "add_library(bf::extern::vulkan_memory_allocator ALIAS extern_vulkan_memory_allocator)"
        ));
    }
}
