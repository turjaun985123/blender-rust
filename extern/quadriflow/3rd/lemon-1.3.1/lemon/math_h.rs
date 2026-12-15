//! Extensions to the standard math library: constants, NaN test, rounding.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/lemon/math.h` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) Boost Software License 1.0: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion. Upstream constants are `long double`;
//! Rust has no portable f128, so they are stored as `f64` (the extra
//! upstream digits beyond f64 precision are therefore not retained).

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/math.h";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written";

/// The Euler constant e.
pub const E: f64 = 2.7182818284590452353602874713526625;
/// log_2(e).
pub const LOG2E: f64 = 1.4426950408889634073599246810018921;
/// log_10(e).
pub const LOG10E: f64 = 0.4342944819032518276511289189166051;
/// ln(2).
pub const LN2: f64 = 0.6931471805599453094172321214581766;
/// ln(10).
pub const LN10: f64 = 2.3025850929940456840179914546843642;
/// pi.
pub const PI: f64 = 3.1415926535897932384626433832795029;
/// pi/2.
pub const PI_2: f64 = 1.5707963267948966192313216916397514;
/// pi/4.
pub const PI_4: f64 = 0.7853981633974483096156608458198757;
/// sqrt(2).
pub const SQRT2: f64 = 1.4142135623730950488016887242096981;
/// 1/sqrt(2).
pub const SQRT1_2: f64 = 0.7071067811865475244008443621048490;

/// Check whether the parameter is NaN. Upstream spells this `v != v`
/// because `std::isnan` was not provided by all compilers of the time.
pub fn is_nan(v: f64) -> bool {
    v != v
}

/// Round a value to its closest integer, halves away from zero:
/// upstream `floor(r + 0.5)` for positive `r`, `ceil(r - 0.5)` otherwise
/// (so `round(0.0)` takes the ceil branch and yields 0.0, and NaN
/// propagates through the arithmetic).
pub fn round(r: f64) -> f64 {
    if r > 0.0 {
        (r + 0.5).floor()
    } else {
        (r - 0.5).ceil()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_std() {
        assert_eq!(E, std::f64::consts::E);
        assert_eq!(PI, std::f64::consts::PI);
        assert_eq!(LN2, std::f64::consts::LN_2);
        assert_eq!(SQRT2, std::f64::consts::SQRT_2);
        assert!((PI_2 * 2.0 - PI).abs() < 1e-15);
        assert!((SQRT1_2 * SQRT2 - 1.0).abs() < 1e-15);
    }

    #[test]
    fn nan_and_round() {
        assert!(is_nan(f64::NAN));
        assert!(!is_nan(1.0));
        assert!(!is_nan(f64::INFINITY));
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(2.49), 2.0);
        assert_eq!(round(-2.5), -3.0);
        assert_eq!(round(-2.49), -2.0);
        assert_eq!(round(0.0), 0.0);
        assert!(is_nan(round(f64::NAN)));
    }
}
