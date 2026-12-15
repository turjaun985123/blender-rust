//! Rust port of upstream Blender file `intern/cycles/test/util_float8_sse2_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_float8_sse2_test.cpp";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written-partial: shared float8 test body lives in util_float8_test.h port; this TU is the feature-gated include";

//! Variant TU: defines kernel feature macros and includes the shared
//! float8 tests when the compiler target supports them.
pub const TEST_CATEGORY_NAME: &str = "util_sse2";
pub const KERNEL_SSE: bool = true;
pub const REQUIRED_FEATURE: &str = "sse2";
/// Included only on x86 with the feature compiled in upstream.
pub fn included() -> bool {
    cfg!(any(target_arch = "x86", target_arch = "x86_64"))
        && cfg!(target_feature = "sse2")
}
pub fn validate_cpu_capabilities() -> bool {
    #[cfg(target_arch = "x86_64")]
    { std::is_x86_feature_detected!("sse2") }
    #[cfg(not(target_arch = "x86_64"))]
    { false }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn category() {
        assert_eq!(TEST_CATEGORY_NAME, "util_sse2");
        // When included, the shared cases in util_float8_test.h run;
        // capability gate mirrors validate_cpu_capabilities().
        let _ = validate_cpu_capabilities();
    }
}
