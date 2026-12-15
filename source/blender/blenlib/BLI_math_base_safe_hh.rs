//! Rust conversion of upstream Blender file
//! `source/blender/blenlib/BLI_math_base_safe.hh` (upstream commit
//! 7d892b4e): safe alternatives to common math functions (`sqrt`,
//! `powf`, ...), where "safe" means the output is not NaN if the input
//! is not NaN.
//!
//! Upstream the header declares the functions in namespace `blender`
//! and, when `BLI_MATH_DO_INLINE` is set, includes the definitions
//! from `intern/math_base_safe_inline.cc`; the bodies below follow
//! those definitions. (`safe_floored_modf` exists only in that inline
//! file, not in this header, so it belongs to that conversion unit.)

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_base_safe.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 31;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// `blender::safe_divide`: `a / b`, or `0.0` when `b` is zero.
#[inline]
pub fn safe_divide(a: f32, b: f32) -> f32 {
    if b != 0.0 {
        a / b
    } else {
        0.0
    }
}

/// `blender::safe_modf`: `fmodf(a, b)` (truncating remainder, sign of
/// `a`), or `0.0` when `b` is zero.
#[inline]
pub fn safe_modf(a: f32, b: f32) -> f32 {
    if b != 0.0 {
        a % b
    } else {
        0.0
    }
}

/// `blender::safe_logf`: logarithm of `a` in `base`, or `0.0` when
/// either argument is non-positive (a `base` of 1 also yields `0.0`,
/// through [`safe_divide`]).
#[inline]
pub fn safe_logf(a: f32, base: f32) -> f32 {
    if a <= 0.0 || base <= 0.0 {
        return 0.0;
    }
    safe_divide(a.ln(), base.ln())
}

/// `blender::safe_sqrtf`: square root, with negative input clamped
/// to `0.0` instead of producing NaN.
#[inline]
pub fn safe_sqrtf(a: f32) -> f32 {
    a.max(0.0).sqrt()
}

/// `blender::safe_inverse_sqrtf`: `1.0 / sqrt(a)` for positive `a`,
/// else `0.0`.
#[inline]
pub fn safe_inverse_sqrtf(a: f32) -> f32 {
    if a > 0.0 {
        1.0 / a.sqrt()
    } else {
        0.0
    }
}

/// `blender::safe_asinf`: arc sine with the input clamped to
/// `[-1.0, 1.0]`.
#[inline]
pub fn safe_asinf(a: f32) -> f32 {
    a.clamp(-1.0, 1.0).asin()
}

/// `blender::safe_acosf`: arc cosine with the input clamped to
/// `[-1.0, 1.0]`.
#[inline]
pub fn safe_acosf(a: f32) -> f32 {
    a.clamp(-1.0, 1.0).acos()
}

/// `blender::safe_powf`: `powf(base, exponent)`, except that a negative
/// base with a non-integer exponent (which would be NaN) yields `0.0`.
#[inline]
pub fn safe_powf(base: f32, exponent: f32) -> f32 {
    if base < 0.0 && exponent != exponent.trunc() {
        return 0.0;
    }
    base.powf(exponent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divide_and_mod() {
        assert_eq!(safe_divide(6.0, 3.0), 2.0);
        assert_eq!(safe_divide(6.0, 0.0), 0.0);
        assert_eq!(safe_modf(7.0, 3.0), 1.0);
        assert_eq!(safe_modf(-7.0, 3.0), -1.0);
        assert_eq!(safe_modf(7.0, 0.0), 0.0);
    }

    #[test]
    fn log() {
        assert!((safe_logf(8.0, 2.0) - 3.0).abs() < 1e-6);
        assert_eq!(safe_logf(0.0, 2.0), 0.0);
        assert_eq!(safe_logf(-1.0, 2.0), 0.0);
        assert_eq!(safe_logf(8.0, 0.0), 0.0);
        assert_eq!(safe_logf(8.0, 1.0), 0.0);
    }

    #[test]
    fn sqrt_family() {
        assert_eq!(safe_sqrtf(9.0), 3.0);
        assert_eq!(safe_sqrtf(-9.0), 0.0);
        assert_eq!(safe_inverse_sqrtf(4.0), 0.5);
        assert_eq!(safe_inverse_sqrtf(0.0), 0.0);
        assert_eq!(safe_inverse_sqrtf(-4.0), 0.0);
    }

    #[test]
    fn inverse_trig_clamps() {
        assert!((safe_asinf(2.0) - core::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert!((safe_asinf(-2.0) + core::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert_eq!(safe_acosf(2.0), 0.0);
        assert!((safe_acosf(-2.0) - core::f32::consts::PI).abs() < 1e-6);
    }

    #[test]
    fn pow() {
        assert_eq!(safe_powf(2.0, 3.0), 8.0);
        assert_eq!(safe_powf(-2.0, 3.0), -8.0);
        assert_eq!(safe_powf(-2.0, 0.5), 0.0);
        assert!(!safe_powf(-2.0, 0.5).is_nan());
    }
}
