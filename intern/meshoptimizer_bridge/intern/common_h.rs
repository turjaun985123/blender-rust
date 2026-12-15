//! Rust counterpart of upstream Blender file
//! `intern/meshoptimizer_bridge/intern/common.h`.
//!
//! The bridge's export macro: `API(returnType)` expands to an
//! `extern "C"` declaration, with `__declspec(dllexport)` and
//! `__cdecl` added under MSVC so the symbols are exported from the
//! shared bridge library. Expressed here as the expansion logic over
//! a platform stand-in. Self-contained (not module-wired).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/meshoptimizer_bridge/intern/common.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 11;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Name of the export macro.
pub const MACRO_NAME: &str = "API";

/// Compiler family the macro expansion depends on (`_MSC_VER`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Compiler {
    /// Microsoft Visual C++: `_MSC_VER` defined.
    Msvc,
    /// GCC/Clang and everything else.
    Other,
}

impl Compiler {
    /// Whether `_MSC_VER` is defined for this compiler.
    pub fn defines_msc_ver(&self) -> bool {
        matches!(self, Compiler::Msvc)
    }
}

/// Expansion of `API(returnType)` for a compiler: the declaration
/// prefix placed before the function name.
pub fn api_expansion(compiler: Compiler, return_type: &str) -> String {
    match compiler {
        Compiler::Msvc => format!("extern \"C\" __declspec(dllexport) {} __cdecl", return_type),
        Compiler::Other => format!("extern \"C\" {}", return_type),
    }
}

/// Whether the expansion exports the symbol from the shared library
/// explicitly (only MSVC needs the declspec; elsewhere default
/// visibility exports it).
pub fn needs_dllexport(compiler: Compiler) -> bool {
    compiler.defines_msc_ver()
}

/// Full declaration line for an exported bridge function, e.g.
/// `API(size_t) encodeIndexBufferBound(...);`.
pub fn declaration(compiler: Compiler, return_type: &str, signature: &str) -> String {
    format!("{} {};", api_expansion(compiler, return_type), signature)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn msvc_expansion_exports_and_cdecl() {
        assert_eq!(
            api_expansion(Compiler::Msvc, "size_t"),
            "extern \"C\" __declspec(dllexport) size_t __cdecl"
        );
        assert!(needs_dllexport(Compiler::Msvc));
    }

    #[test]
    fn other_expansion_is_plain_extern_c() {
        assert_eq!(api_expansion(Compiler::Other, "void"), "extern \"C\" void");
        assert!(!needs_dllexport(Compiler::Other));
        assert_eq!(
            declaration(Compiler::Other, "int", "decodeFilterOct(void *buffer)"),
            "extern \"C\" int decodeFilterOct(void *buffer);"
        );
    }
}
