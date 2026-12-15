//! Rust conversion of upstream Blender file
//! `source/blender/blenlib/BLI_math_mpq.hh` (upstream commit 7d892b4e).
//!
//! Upstream, when built `WITH_GMP`, this header pulls in GMP's C++
//! interface (`gmpxx.h`) for the multi-precision rational type
//! `mpq_class` — separate multi-precision integer numerator and
//! denominator, reduced to lowest terms after each arithmetic
//! operation, for places where exact arithmetic results matter — and
//! registers it with the math type traits from `BLI_math_base.hh` via
//! `template<> inline constexpr bool is_math_float_type<mpq_class> = true;`
//! in namespace `blender::math`. Without GMP the header is empty.
//!
//! Here [`Mpq`] is a self-contained exact rational with the same
//! contract (always reduced, positive denominator) and
//! [`IsMathFloatType`] mirrors the `is_math_float_type` trait. The one
//! genuine gap: upstream numerator/denominator are arbitrary
//! precision, while [`Mpq`] is bounded by `i128`; operations that
//! would overflow panic (checked variants return `None`) instead of
//! growing. Binding real GMP is left for the wiring phase, hence
//! `written-partial`.

use core::fmt;
use core::ops::{Add, Div, Mul, Neg, Sub};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_mpq.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 30;

/// Conversion status of this file. Partial: `mpq_class` is arbitrary
/// precision (GMP); [`Mpq`] is exact but `i128`-bounded.
pub const STATUS: &str = "written-partial";

/// Mirror of `blender::math::is_math_float_type<T>` from
/// `BLI_math_base.hh` (`std::is_floating_point_v<T>` by default).
/// The upstream specialization this header exists for is the
/// [`Mpq`] impl below: a rational counts as a math float type.
pub trait IsMathFloatType {
    const IS_MATH_FLOAT_TYPE: bool;
}

impl IsMathFloatType for f32 {
    const IS_MATH_FLOAT_TYPE: bool = true;
}

impl IsMathFloatType for f64 {
    const IS_MATH_FLOAT_TYPE: bool = true;
}

/// Exact rational number, mirroring GMP's `mpq_class`: numerator and
/// denominator kept reduced to lowest terms, denominator positive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Mpq {
    num: i128,
    den: i128,
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

impl Mpq {
    pub const ZERO: Mpq = Mpq { num: 0, den: 1 };
    pub const ONE: Mpq = Mpq { num: 1, den: 1 };

    /// `num / den`, reduced. Panics if `den` is zero.
    pub fn new(num: i128, den: i128) -> Mpq {
        Mpq::try_new(num, den).expect("Mpq: zero denominator or overflow")
    }

    /// Checked [`Mpq::new`]: `None` on zero denominator or when the
    /// reduced value does not fit in `i128`.
    pub fn try_new(num: i128, den: i128) -> Option<Mpq> {
        if den == 0 {
            return None;
        }
        if num == 0 {
            return Some(Mpq::ZERO);
        }
        let g = gcd(num.unsigned_abs(), den.unsigned_abs());
        let g = i128::try_from(g).ok()?;
        let (mut n, mut d) = (num / g, den / g);
        if d < 0 {
            n = n.checked_neg()?;
            d = d.checked_neg()?;
        }
        Some(Mpq { num: n, den: d })
    }

    pub const fn from_int(value: i128) -> Mpq {
        Mpq { num: value, den: 1 }
    }

    pub const fn numerator(self) -> i128 {
        self.num
    }

    pub const fn denominator(self) -> i128 {
        self.den
    }

    pub const fn is_zero(self) -> bool {
        self.num == 0
    }

    /// Nearest `f64` (GMP's `get_d()`).
    pub fn to_f64(self) -> f64 {
        self.num as f64 / self.den as f64
    }

    fn checked_add(self, rhs: Mpq) -> Option<Mpq> {
        let num = self
            .num
            .checked_mul(rhs.den)?
            .checked_add(rhs.num.checked_mul(self.den)?)?;
        let den = self.den.checked_mul(rhs.den)?;
        Mpq::try_new(num, den)
    }

    fn checked_mul(self, rhs: Mpq) -> Option<Mpq> {
        Mpq::try_new(
            self.num.checked_mul(rhs.num)?,
            self.den.checked_mul(rhs.den)?,
        )
    }
}

impl IsMathFloatType for Mpq {
    /// The specialization this upstream header declares.
    const IS_MATH_FLOAT_TYPE: bool = true;
}

impl From<i128> for Mpq {
    fn from(value: i128) -> Mpq {
        Mpq::from_int(value)
    }
}

impl From<i64> for Mpq {
    fn from(value: i64) -> Mpq {
        Mpq::from_int(value as i128)
    }
}

impl From<i32> for Mpq {
    fn from(value: i32) -> Mpq {
        Mpq::from_int(value as i128)
    }
}

impl Default for Mpq {
    fn default() -> Mpq {
        Mpq::ZERO
    }
}

impl Add for Mpq {
    type Output = Mpq;
    fn add(self, rhs: Mpq) -> Mpq {
        self.checked_add(rhs).expect("Mpq addition overflow")
    }
}

impl Sub for Mpq {
    type Output = Mpq;
    fn sub(self, rhs: Mpq) -> Mpq {
        self.checked_add(-rhs).expect("Mpq subtraction overflow")
    }
}

impl Mul for Mpq {
    type Output = Mpq;
    fn mul(self, rhs: Mpq) -> Mpq {
        self.checked_mul(rhs)
            .expect("Mpq multiplication overflow")
    }
}

impl Div for Mpq {
    type Output = Mpq;
    fn div(self, rhs: Mpq) -> Mpq {
        assert!(!rhs.is_zero(), "Mpq division by zero");
        // Reciprocal: try_new normalizes the sign.
        let recip = Mpq::new(rhs.den, rhs.num);
        self.checked_mul(recip).expect("Mpq division overflow")
    }
}

impl Neg for Mpq {
    type Output = Mpq;
    fn neg(self) -> Mpq {
        Mpq {
            num: self.num.checked_neg().expect("Mpq negation overflow"),
            den: self.den,
        }
    }
}

impl PartialOrd for Mpq {
    fn partial_cmp(&self, other: &Mpq) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Mpq {
    fn cmp(&self, other: &Mpq) -> core::cmp::Ordering {
        // Cross-multiply in f64-free exact form; denominators are
        // positive, so the comparison direction is preserved. Falls
        // back to f64 only if the exact products overflow i128.
        match (
            self.num.checked_mul(other.den),
            other.num.checked_mul(self.den),
        ) {
            (Some(a), Some(b)) => a.cmp(&b),
            _ => self
                .to_f64()
                .partial_cmp(&other.to_f64())
                .unwrap_or(core::cmp::Ordering::Equal),
        }
    }
}

/// `num/den`, or just `num` for integers.
impl fmt::Display for Mpq {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trait_registration() {
        assert!(<Mpq as IsMathFloatType>::IS_MATH_FLOAT_TYPE);
        assert!(<f32 as IsMathFloatType>::IS_MATH_FLOAT_TYPE);
    }

    #[test]
    fn reduction_and_sign() {
        assert_eq!(Mpq::new(6, 4), Mpq::new(3, 2));
        assert_eq!(Mpq::new(1, -2).numerator(), -1);
        assert_eq!(Mpq::new(1, -2).denominator(), 2);
        assert_eq!(Mpq::new(0, 7), Mpq::ZERO);
        assert!(Mpq::try_new(1, 0).is_none());
    }

    #[test]
    fn arithmetic_is_exact() {
        let third = Mpq::new(1, 3);
        assert_eq!(third + third + third, Mpq::ONE);
        assert_eq!(Mpq::new(1, 2) - Mpq::new(1, 3), Mpq::new(1, 6));
        assert_eq!(Mpq::new(2, 3) * Mpq::new(3, 4), Mpq::new(1, 2));
        assert_eq!(Mpq::new(1, 2) / Mpq::new(1, 4), Mpq::from_int(2));
        assert_eq!(-Mpq::new(1, 2), Mpq::new(-1, 2));
    }

    #[test]
    fn ordering_and_display() {
        assert!(Mpq::new(1, 3) < Mpq::new(1, 2));
        assert!(Mpq::new(-1, 2) < Mpq::ZERO);
        assert_eq!(Mpq::new(3, 2).to_string(), "3/2");
        assert_eq!(Mpq::from_int(4).to_string(), "4");
        assert_eq!(Mpq::new(1, 4).to_f64(), 0.25);
    }
}
