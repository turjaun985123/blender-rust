//! Rust mirror of upstream build file `source/blender/gpu/shaders/CMakeLists.txt`.
//!
//! Self-contained Rust mirror; not module-wired. Written, not run
//! (write-only program: no build or test execution in this batch).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 33;

/// Conversion status of this file.
pub const STATUS: &str = "written: build lists and conditional mirrored as data and logic; CMake itself not executed";

pub const CMAKE_SOURCE: &str = r###"
set(INC_GLSL
  .
  ..
  ../intern

  ../../blenlib

  common
  compat
  infos
  nodes
)

set(SRC_BSL
  bsl_shader_linting.cc
)

set(SRC_GLSL_LIB
  common/gpu_shader_print_lib.glsl
)

if(WITH_GPU_SHADER_CPP_COMPILATION)
  compile_sources_as_cpp(gpu_cpp_shaders_bsl  "${SRC_BSL}" "")
endif()
"###;

pub const INC_GLSL: &[&str] = &[
    ".",
    "..",
    "../intern",
    "For",
    "variadic",
    "macros",
    "../../blenlib",
    "common",
    "compat",
    "infos",
    "nodes",
];
pub const SRC_BSL: &[&str] = &[
    "bsl_shader_linting.cc",
];
pub const SRC_GLSL_LIB: &[&str] = &[
    "common/gpu_shader_print_lib.glsl",
];

/// Whether the BSL sources are compiled as C++ for linting.
pub fn compile_bsl_as_cpp(with_gpu_shader_cpp_compilation: bool) -> bool {
    with_gpu_shader_cpp_compilation
}
/// Target name produced when shader C++ compilation is enabled.
pub fn bsl_target(with_gpu_shader_cpp_compilation: bool) -> Option<&'static str> {
    if compile_bsl_as_cpp(with_gpu_shader_cpp_compilation) {
        Some("gpu_cpp_shaders_bsl")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_preserved() {
        assert!(INC_GLSL.contains(&"common"));
        assert_eq!(SRC_BSL, &["bsl_shader_linting.cc"]);
        assert_eq!(SRC_GLSL_LIB, &["common/gpu_shader_print_lib.glsl"]);
        assert_eq!(bsl_target(true), Some("gpu_cpp_shaders_bsl"));
        assert_eq!(bsl_target(false), None);
    }
}
