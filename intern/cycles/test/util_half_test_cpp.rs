//! Rust port of upstream Blender file `intern/cycles/test/util_half_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_half_test.cpp";
pub const ORIGINAL_LINES: u32 = 6;
pub const STATUS: &str = "written-partial: shared half test body lives in util_half_test.h port";

//! Variant TU: category name plus shared half tests include.
pub const TEST_CATEGORY_NAME: &str = "util_half";
pub fn validate_cpu_capabilities() -> bool { true }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn category() { assert_eq!(TEST_CATEGORY_NAME, "util_half"); }
}
