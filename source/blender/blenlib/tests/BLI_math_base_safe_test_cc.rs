//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_math_base_safe_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (safe_powf/safe_modf/safe_logf,
//! ported from `intern/math_base_safe_inline.cc`) below the header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_base_safe_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 43;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

pub fn safe_divide(a: f32, b: f32) -> f32 {
    if b != 0.0 { a / b } else { 0.0 }
}

pub fn safe_modf(a: f32, b: f32) -> f32 {
    if b != 0.0 { a % b } else { 0.0 }
}

pub fn safe_logf(a: f32, base: f32) -> f32 {
    if a <= 0.0 || base <= 0.0 {
        return 0.0;
    }
    safe_divide(a.ln(), base.ln())
}

pub fn safe_powf(base: f32, exponent: f32) -> f32 {
    if base < 0.0 && exponent != (exponent as i32) as f32 {
        return 0.0;
    }
    base.powf(exponent)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// gtest EXPECT_FLOAT_EQ: within 4 ULPs.
    fn expect_float_eq(actual: f32, expected: f32) {
        let diff = (actual.to_bits() as i64 - expected.to_bits() as i64).abs();
        assert!(diff <= 4, "{actual} != {expected} within 4 ULPs");
    }

    #[test]
    fn safe_powf_test() {
        expect_float_eq(safe_powf(4.0, 3.0), 64.0);
        expect_float_eq(safe_powf(3.2, 5.6), 674.2793796);
        expect_float_eq(safe_powf(4.0, -2.0), 0.0625);
        expect_float_eq(safe_powf(6.0, -3.2), 0.003235311);
        expect_float_eq(safe_powf(-4.0, 6.0), 4096.0);
        expect_float_eq(safe_powf(-3.0, 5.5), 0.0);
        expect_float_eq(safe_powf(-2.5, -4.0), 0.0256);
        expect_float_eq(safe_powf(-3.7, -4.5), 0.0);
    }

    #[test]
    fn safe_modf_test() {
        expect_float_eq(safe_modf(3.4, 2.2), 1.2);
        expect_float_eq(safe_modf(3.4, -2.2), 1.2);
        expect_float_eq(safe_modf(-3.4, -2.2), -1.2);
        expect_float_eq(safe_modf(-3.4, 0.0), 0.0);
        expect_float_eq(safe_modf(0.0, 3.0), 0.0);
        expect_float_eq(safe_modf(55.0, 10.0), 5.0);
    }

    #[test]
    fn safe_logf_test() {
        expect_float_eq(safe_logf(3.3, 2.5), 1.302995247);
        expect_float_eq(safe_logf(0.0, 3.0), 0.0);
        expect_float_eq(safe_logf(3.0, 0.0), 0.0);
        expect_float_eq(safe_logf(-2.0, 4.3), 0.0);
        expect_float_eq(safe_logf(2.0, -4.3), 0.0);
        expect_float_eq(safe_logf(-2.0, -4.3), 0.0);
    }
}
