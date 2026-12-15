//! Rust equivalent of upstream `source/blender/draw/engines/select/shaders/bsl_shader_linting.cc` (write-only conversion, commit 7d892b4e).
//! BSL linting translation unit including select shaders as C++.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/select/shaders/bsl_shader_linting.cc";
pub const ORIGINAL_LINES: u32 = 12;
pub const STATUS: &str = "written";

pub const INCLUDED_SHADERS: &[&str] = &["select_id.bsl.hh", "select_lib.bsl.hh"];
pub fn main() {}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn lint() { assert_eq!(INCLUDED_SHADERS.len(), 2); main(); }
}
