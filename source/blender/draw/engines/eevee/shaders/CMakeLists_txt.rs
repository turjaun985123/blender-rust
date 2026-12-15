//! Build description for the Eevee shader sources: include paths and lint unit.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 39;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Include directories the shader compiler searches, relative to the
/// shaders folder. Order matters: local headers shadow shared ones.
pub const GLSL_INCLUDE_DIRS: &[&str] = &[
    ".",
    "..",
    "../../../../blenlib",
    "../../../intern",
    "../../../intern/shaders",
    "../../../../gpu",
    "../../../../gpu/intern",
    "../../../../gpu/shaders",
    "../../../../gpu/shaders/common",
    "../../../../gpu/shaders/compat",
    "../../../../gpu/shaders/infos",
    "../../gpencil",
];

/// Sources compiled as C++ purely to lint the shader headers and give
/// IDEs something to index. The real shaders are compiled by the GPU
/// backend at runtime, not by the build system.
pub const BSL_LINT_SOURCES: &[&str] = &["bsl_shader_linting.cc"];

/// Build options that affect this directory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShaderBuildOptions {
    /// Compile shader headers as C++ during the build.
    pub gpu_shader_cpp_compilation: bool,
}
impl ShaderBuildOptions {
    pub fn lint_target_enabled(&self) -> bool { self.gpu_shader_cpp_compilation }
    /// Preprocessor definitions added for the lint compilation.
    pub fn definitions(&self) -> Vec<&'static str> {
        if self.gpu_shader_cpp_compilation {
            vec!["USE_GPU_SHADER_CREATE_INFO"]
        } else {
            Vec::new()
        }
    }
}

/// Resolve an include name against the search path (first match wins),
/// returning the directory that would provide it.
pub fn resolve_include<'a>(name: &str, available: &[(&'a str, &str)]) -> Option<&'a str> {
    for dir in GLSL_INCLUDE_DIRS {
        if available.iter().any(|(d, n)| d == dir && *n == name) {
            return Some(dir);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn include_order_prefers_local() {
        let available = [("../../../../gpu/shaders", "common.hh"), (".", "common.hh")];
        assert_eq!(resolve_include("common.hh", &available), Some("."));
        assert_eq!(resolve_include("missing.hh", &available), None);
    }
    #[test]
    fn lint_definitions_follow_option() {
        let off = ShaderBuildOptions::default();
        assert!(!off.lint_target_enabled());
        assert!(off.definitions().is_empty());
        let on = ShaderBuildOptions { gpu_shader_cpp_compilation: true };
        assert_eq!(on.definitions(), vec!["USE_GPU_SHADER_CREATE_INFO"]);
    }
}
