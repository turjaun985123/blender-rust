//! Rust port of upstream Blender file `intern/cycles/test/util_half_avx2_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_half_avx2_test.cpp";
pub const ORIGINAL_LINES: u32 = 14;
pub const STATUS: &str = "written-partial: shared half test body lives in util_half_test.h port; AVX2/F16C include gate as data";

//! Variant TU: SSE/AVX/AVX2 kernel macros, shared half tests included
//! only on x86 with AVX2 compiled in.
pub const TEST_CATEGORY_NAME: &str = "util_half_avx2";
pub const KERNEL_SSE: bool = true;
pub const KERNEL_AVX: bool = true;
pub const KERNEL_AVX2: bool = true;
pub fn included() -> bool {
    cfg!(any(target_arch = "x86", target_arch = "x86_64")) && cfg!(target_feature = "avx2")
}
pub fn validate_cpu_capabilities() -> bool {
    #[cfg(target_arch = "x86_64")]
    { std::is_x86_feature_detected!("avx2") }
    #[cfg(not(target_arch = "x86_64"))]
    { false }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn category() {
        assert_eq!(TEST_CATEGORY_NAME, "util_half_avx2");
        let _ = validate_cpu_capabilities();
    }
}
