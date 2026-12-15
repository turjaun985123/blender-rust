//! Rust equivalent of upstream `source/blender/draw/engines/select/shaders/CMakeLists.txt` (write-only conversion, commit 7d892b4e).
//! Select shaders build list: GLSL include dirs + BSL linting TU.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/select/shaders/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written";

pub const INC_GLSL: &[&str] = &[".", "..", "../../../../blenlib", "../../overlay",
    "../../overlay/shaders", "../../../intern", "../../../intern/shaders",
    "../../../../gpu", "../../../../gpu/intern", "../../../../gpu/shaders",
    "../../../../gpu/shaders/common", "../../../../gpu/shaders/compat",
    "../../../../gpu/shaders/infos"];
pub const SRC_BSL: &[&str] = &["bsl_shader_linting.cc"];
pub const COMPILE_TARGET: &str = "select_cpp_shaders_bsl";
pub const DEFINES: &[&str] = &["USE_GPU_SHADER_CREATE_INFO"];
#[cfg(test)]
mod tests { use super::*;
    #[test] fn cmake() { assert_eq!(SRC_BSL.len(),1); assert!(INC_GLSL.contains(&"../../overlay")); }
}
