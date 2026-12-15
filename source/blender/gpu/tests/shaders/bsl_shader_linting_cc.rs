//! BSL lint translation unit.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/shaders/bsl_shader_linting.cc";
pub const ORIGINAL_LINES: u32 = 11;
pub const STATUS: &str = "written-partial: the included gpu_math_test.bsl.hh is converted in its own file; this unit only re-exports it for linting";

pub const INCLUDED: &str = "gpu_math_test.bsl.hh";
pub fn main() {}
#[cfg(test)]
mod tests {
    #[test]
    fn lint_unit_is_empty() { super::main(); }
}
