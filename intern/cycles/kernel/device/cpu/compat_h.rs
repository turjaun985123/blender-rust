//! Rust port of upstream Blender file `intern/cycles/kernel/device/cpu/compat.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/cpu/compat.h";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

/// CPU is the only device where kernel assertions are live; other
/// devices define kernel_assert away. GCC release builds also silence
/// maybe-uninitialized warnings (false positives in the kernel).
pub const KERNEL_ASSERT_ENABLED: bool = true;
pub const GCC_RELEASE_SILENCES_UNINITIALIZED: bool = true;
#[macro_export]
macro_rules! kernel_assert {
    ($cond:expr) => { assert!($cond) };
    ($cond:expr, $($arg:tt)*) => { assert!($cond, $($arg)*) };
}
pub fn kernel_assert_enabled() -> bool { KERNEL_ASSERT_ENABLED }
/// Compiler quirk table from the header's preprocessor condition.
pub fn silence_uninitialized_warnings(is_gnu: bool, is_clang: bool, ndebug: bool) -> bool {
    is_gnu && !is_clang && ndebug
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn quirk_condition() {
        assert!(silence_uninitialized_warnings(true, false, true));
        assert!(!silence_uninitialized_warnings(true, true, true));
        assert!(!silence_uninitialized_warnings(true, false, false));
        kernel_assert!(1 + 1 == 2);
    }
}
