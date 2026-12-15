//! Rust equivalent of upstream `source/blender/draw/engines/workbench/shaders/CMakeLists.txt` (write-only conversion, commit 7d892b4e).
//! Workbench shaders build list: GLSL include dirs + BSL linting TU.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/shaders/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";

pub const INC_GLSL: &[&str] = &[".", "..", "../../../../blenlib", "../../../intern",
    "../../../intern/shaders", "../../../../gpu", "../../../../gpu/intern",
    "../../../../gpu/shaders", "../../../../gpu/shaders/common",
    "../../../../gpu/shaders/compat", "../../../../gpu/shaders/infos",
    "../../../../gpu/shaders/nodes", "../../gpencil"];
pub const SRC_BSL: &[&str] = &["bsl_shader_linting.cc"];
pub const COMPILE_TARGET: &str = "workbench_cpp_shaders_bsl";
#[cfg(test)]
mod tests { use super::*;
    #[test] fn cmake() { assert_eq!(SRC_BSL.len(),1); assert!(INC_GLSL.contains(&"../../gpencil")); }
}
