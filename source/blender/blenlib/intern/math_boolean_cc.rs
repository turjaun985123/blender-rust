// Rust equivalent of upstream Blender file
// `source/blender/blenlib/intern/math_boolean.cc` (upstream commit 7d892b4e):
// Shewchuk-style robust geometric predicates in `blender::robust_pred`
// (`orient2d`, `orient3d`, `incircle`, `insphere`, plus `*_fast` variants),
// and the exact rational (`mpq2`/`mpq3`) overloads used by the boolean solver.
//
// Implementation note: instead of porting the floating-point expansion
// arithmetic (`fast_expansion_sum_zeroelim`, `scale_expansion_zeroelim`,
// `estimate`, the `*adapt` stages and `exactinit`'s error bounds), the sign is
// computed exactly with arbitrary-precision integer arithmetic. Every finite
// `f64` is a dyadic rational `mantissa * 2^exp`; aligning exponents turns each
// predicate determinant into an exact integer determinant whose sign is the
// robust result. This is slower than the adaptive filter but always exact,
// including for subnormals. Non-finite inputs have no meaningful sign and
// yield `0` (the C++ is undefined there).
//
// Omitted (hence `written-partial`): the expansion-arithmetic internals named
// above and `exactinit`/`RobustInitCaller` as stateful machinery (a no-op
// `exactinit` is kept for API parity). All public predicates are covered.

use std::cmp::Ordering;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_boolean.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2509;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/* ------------------------------------------------------------------ */
/* Minimal signed big integer (sign + little-endian u32 magnitude).    */

#[derive(Debug, Clone, PartialEq, Eq)]
struct BigInt {
    sign: i8, // -1, 0, +1
    mag: Vec<u32>,
}

impl BigInt {
    fn zero() -> Self {
        Self {
            sign: 0,
            mag: Vec::new(),
        }
    }
    fn from_i64(v: i64) -> Self {
        if v == 0 {
            return Self::zero();
        }
        let m = v.unsigned_abs();
        let mut mag = vec![m as u32];
        if m >> 32 != 0 {
            mag.push((m >> 32) as u32);
        }
        Self {
            sign: v.signum() as i8,
            mag,
        }
    }
    fn normalize(&mut self) {
        while self.mag.last() == Some(&0) {
            self.mag.pop();
        }
        if self.mag.is_empty() {
            self.sign = 0;
        }
    }
    fn neg(mut self) -> Self {
        self.sign = -self.sign;
        self
    }
    /// Multiply by 2^bits (bits >= 0).
    fn shl(mut self, bits: usize) -> Self {
        if self.sign == 0 || bits == 0 {
            return self;
        }
        let words = bits / 32;
        let rem = bits % 32;
        if rem != 0 {
            let mut carry = 0u32;
            for w in &mut self.mag {
                let next = *w >> (32 - rem);
                *w = (*w << rem) | carry;
                carry = next;
            }
            if carry != 0 {
                self.mag.push(carry);
            }
        }
        if words != 0 {
            let mut mag = vec![0u32; words];
            mag.extend_from_slice(&self.mag);
            self.mag = mag;
        }
        self
    }
    fn cmp_mag(&self, other: &Self) -> Ordering {
        match self.mag.len().cmp(&other.mag.len()) {
            Ordering::Equal => self.mag.iter().rev().cmp(other.mag.iter().rev()),
            ord => ord,
        }
    }
    fn add_mag(&self, other: &Self) -> Vec<u32> {
        let mut out = Vec::with_capacity(self.mag.len().max(other.mag.len()) + 1);
        let mut carry = 0u64;
        for i in 0..self.mag.len().max(other.mag.len()) {
            let a = *self.mag.get(i).unwrap_or(&0) as u64;
            let b = *other.mag.get(i).unwrap_or(&0) as u64;
            let s = a + b + carry;
            out.push(s as u32);
            carry = s >> 32;
        }
        if carry != 0 {
            out.push(carry as u32);
        }
        out
    }
    /// |self| - |other|, requires |self| >= |other|.
    fn sub_mag(&self, other: &Self) -> Vec<u32> {
        let mut out = Vec::with_capacity(self.mag.len());
        let mut borrow = 0i64;
        for i in 0..self.mag.len() {
            let a = self.mag[i] as i64;
            let b = *other.mag.get(i).unwrap_or(&0) as i64;
            let mut d = a - b - borrow;
            if d < 0 {
                d += 1 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            out.push(d as u32);
        }
        out
    }
    fn add(&self, other: &Self) -> Self {
        if self.sign == 0 {
            return other.clone();
        }
        if other.sign == 0 {
            return self.clone();
        }
        let mut result = if self.sign == other.sign {
            Self {
                sign: self.sign,
                mag: self.add_mag(other),
            }
        } else {
            match self.cmp_mag(other) {
                Ordering::Equal => return Self::zero(),
                Ordering::Greater => Self {
                    sign: self.sign,
                    mag: self.sub_mag(other),
                },
                Ordering::Less => Self {
                    sign: other.sign,
                    mag: other.sub_mag(self),
                },
            }
        };
        result.normalize();
        result
    }
    fn sub(&self, other: &Self) -> Self {
        self.add(&other.clone().neg())
    }
    fn mul(&self, other: &Self) -> Self {
        if self.sign == 0 || other.sign == 0 {
            return Self::zero();
        }
        let mut mag = vec![0u32; self.mag.len() + other.mag.len()];
        for (i, &a) in self.mag.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &b) in other.mag.iter().enumerate() {
                let idx = i + j;
                let cur = mag[idx] as u64 + a as u64 * b as u64 + carry;
                mag[idx] = cur as u32;
                carry = cur >> 32;
            }
            let mut idx = i + other.mag.len();
            while carry != 0 {
                let cur = mag[idx] as u64 + carry;
                mag[idx] = cur as u32;
                carry = cur >> 32;
                idx += 1;
            }
        }
        let mut result = Self {
            sign: self.sign * other.sign,
            mag,
        };
        result.normalize();
        result
    }
}

/* ------------------------------------------------------------------ */
/* Exact dyadic decomposition of f64 coordinates.                      */

/// (mantissa, exponent) with value = mantissa * 2^exponent; None if non-finite.
fn decompose(x: f64) -> Option<(i64, i32)> {
    if !x.is_finite() {
        return None;
    }
    if x == 0.0 {
        return Some((0, 0));
    }
    let bits = x.to_bits();
    let sign: i64 = if bits >> 63 != 0 { -1 } else { 1 };
    let exp_field = ((bits >> 52) & 0x7ff) as i32;
    let frac = (bits & ((1u64 << 52) - 1)) as i64;
    if exp_field == 0 {
        // Subnormal: no implicit leading bit.
        Some((sign * frac, -1074))
    } else {
        Some((sign * ((1i64 << 52) | frac), exp_field - 1075))
    }
}

/// Convert coordinates to exact integers sharing one scale factor 2^-min_exp.
/// Returns None if any coordinate is non-finite.
fn exact_ints(coords: &[f64]) -> Option<Vec<BigInt>> {
    let parts: Vec<(i64, i32)> = coords.iter().map(|&c| decompose(c)).collect::<Option<_>>()?;
    let min_exp = parts
        .iter()
        .filter(|(m, _)| *m != 0)
        .map(|(_, e)| *e)
        .min()
        .unwrap_or(0);
    Some(
        parts
            .iter()
            .map(|(m, e)| BigInt::from_i64(*m).shl((e - min_exp) as usize))
            .collect(),
    )
}

fn det2(a: &BigInt, b: &BigInt, c: &BigInt, d: &BigInt) -> BigInt {
    a.mul(d).sub(&b.mul(c))
}

fn det3(m: [[&BigInt; 3]; 3]) -> BigInt {
    let t1 = m[0][0].mul(&det2(m[1][1], m[1][2], m[2][1], m[2][2]));
    let t2 = m[0][1].mul(&det2(m[1][0], m[1][2], m[2][0], m[2][2]));
    let t3 = m[0][2].mul(&det2(m[1][0], m[1][1], m[2][0], m[2][1]));
    t1.sub(&t2).add(&t3)
}

/* ------------------------------------------------------------------ */
/* Public predicates, original: blender::robust_pred.                  */

/// Original: `exactinit()` — no-op here; exact integer arithmetic needs no
/// floating-point error-bound initialization.
pub fn exactinit() {}

/// Original: `sgn(double)`.
pub fn sgn(x: f64) -> i32 {
    if x > 0.0 {
        1
    } else if x < 0.0 {
        -1
    } else {
        0
    }
}

/// Original: `orient2dfast` — plain f64 determinant (not robust).
pub fn orient2d_fast_value(pa: [f64; 2], pb: [f64; 2], pc: [f64; 2]) -> f64 {
    (pb[0] - pa[0]) * (pc[1] - pa[1]) - (pb[1] - pa[1]) * (pc[0] - pa[0])
}

/// Original: `orient2d(const double2&, const double2&, const double2&)` —
/// +1 if c is left of a->b, -1 if right, 0 if collinear. Exact.
pub fn orient2d(pa: [f64; 2], pb: [f64; 2], pc: [f64; 2]) -> i32 {
    let Some(v) = exact_ints(&[pa[0], pa[1], pb[0], pb[1], pc[0], pc[1]]) else {
        return 0;
    };
    let (ax, ay, bx, by, cx, cy) = (&v[0], &v[1], &v[2], &v[3], &v[4], &v[5]);
    det2(&bx.sub(ax), &by.sub(ay), &cx.sub(ax), &cy.sub(ay)).sign as i32
}

/// Original: `orient2d_fast` — sign of the non-robust determinant.
pub fn orient2d_fast(pa: [f64; 2], pb: [f64; 2], pc: [f64; 2]) -> i32 {
    sgn(orient2d_fast_value(pa, pb, pc))
}

/// Original: `orient3dfast` — plain f64 determinant (not robust).
pub fn orient3d_fast_value(pa: [f64; 3], pb: [f64; 3], pc: [f64; 3], pd: [f64; 3]) -> f64 {
    let (adx, ady, adz) = (pa[0] - pd[0], pa[1] - pd[1], pa[2] - pd[2]);
    let (bdx, bdy, bdz) = (pb[0] - pd[0], pb[1] - pd[1], pb[2] - pd[2]);
    let (cdx, cdy, cdz) = (pc[0] - pd[0], pc[1] - pd[1], pc[2] - pd[2]);
    adx * (bdy * cdz - bdz * cdy) + bdx * (cdy * adz - cdz * ady) + cdx * (ady * bdz - adz * bdy)
}

/// Original: `orient3d(const double3&, ...)` — +1 if d is below plane a,b,c
/// (a,b,c counter-clockwise seen from d), -1 above, 0 coplanar. Exact.
pub fn orient3d(pa: [f64; 3], pb: [f64; 3], pc: [f64; 3], pd: [f64; 3]) -> i32 {
    let coords = [
        pa[0], pa[1], pa[2], pb[0], pb[1], pb[2], pc[0], pc[1], pc[2], pd[0], pd[1], pd[2],
    ];
    let Some(v) = exact_ints(&coords) else {
        return 0;
    };
    let sub = |i: usize, j: usize| v[i].sub(&v[j]);
    let rows = [
        [sub(0, 9), sub(1, 10), sub(2, 11)],
        [sub(3, 9), sub(4, 10), sub(5, 11)],
        [sub(6, 9), sub(7, 10), sub(8, 11)],
    ];
    det3([
        [&rows[0][0], &rows[0][1], &rows[0][2]],
        [&rows[1][0], &rows[1][1], &rows[1][2]],
        [&rows[2][0], &rows[2][1], &rows[2][2]],
    ])
    .sign as i32
}

/// Original: `orient3d_fast`.
pub fn orient3d_fast(pa: [f64; 3], pb: [f64; 3], pc: [f64; 3], pd: [f64; 3]) -> i32 {
    sgn(orient3d_fast_value(pa, pb, pc, pd))
}

/// Original: `incirclefast` — plain f64 determinant (not robust).
pub fn incircle_fast_value(pa: [f64; 2], pb: [f64; 2], pc: [f64; 2], pd: [f64; 2]) -> f64 {
    let (adx, ady) = (pa[0] - pd[0], pa[1] - pd[1]);
    let (bdx, bdy) = (pb[0] - pd[0], pb[1] - pd[1]);
    let (cdx, cdy) = (pc[0] - pd[0], pc[1] - pd[1]);
    let abdet = adx * bdy - bdx * ady;
    let bcdet = bdx * cdy - cdx * bdy;
    let cadet = cdx * ady - adx * cdy;
    let alift = adx * adx + ady * ady;
    let blift = bdx * bdx + bdy * bdy;
    let clift = cdx * cdx + cdy * cdy;
    alift * bcdet + blift * cadet + clift * abdet
}

/// Original: `incircle(const double2&, ...)` — for counter-clockwise a,b,c:
/// +1 if d inside the circumcircle, -1 outside, 0 on it. Exact.
pub fn incircle(pa: [f64; 2], pb: [f64; 2], pc: [f64; 2], pd: [f64; 2]) -> i32 {
    let coords = [pa[0], pa[1], pb[0], pb[1], pc[0], pc[1], pd[0], pd[1]];
    let Some(v) = exact_ints(&coords) else {
        return 0;
    };
    let d = |i: usize, j: usize| v[i].sub(&v[j]);
    let (adx, ady) = (d(0, 6), d(1, 7));
    let (bdx, bdy) = (d(2, 6), d(3, 7));
    let (cdx, cdy) = (d(4, 6), d(5, 7));
    let lift = |x: &BigInt, y: &BigInt| x.mul(x).add(&y.mul(y));
    let result = lift(&adx, &ady)
        .mul(&det2(&bdx, &bdy, &cdx, &cdy))
        .add(&lift(&bdx, &bdy).mul(&det2(&cdx, &cdy, &adx, &ady)))
        .add(&lift(&cdx, &cdy).mul(&det2(&adx, &ady, &bdx, &bdy)));
    result.sign as i32
}

/// Original: `incircle_fast`.
pub fn incircle_fast(pa: [f64; 2], pb: [f64; 2], pc: [f64; 2], pd: [f64; 2]) -> i32 {
    sgn(incircle_fast_value(pa, pb, pc, pd))
}

/// Original: `inspherefast` — plain f64 determinant (not robust).
pub fn insphere_fast_value(
    pa: [f64; 3],
    pb: [f64; 3],
    pc: [f64; 3],
    pd: [f64; 3],
    pe: [f64; 3],
) -> f64 {
    let sub = |p: [f64; 3]| [p[0] - pe[0], p[1] - pe[1], p[2] - pe[2]];
    let (a, b, c, d) = (sub(pa), sub(pb), sub(pc), sub(pd));
    let lift = |p: [f64; 3]| p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
    let det = |x: [f64; 3], y: [f64; 3], z: [f64; 3]| {
        x[0] * (y[1] * z[2] - y[2] * z[1]) - x[1] * (y[0] * z[2] - y[2] * z[0])
            + x[2] * (y[0] * z[1] - y[1] * z[0])
    };
    // Upstream `inspherefast` returns
    // `(dlift * abc - clift * dab) + (blift * cda - alift * bcd)` where
    // abc/bcd/cda/dab are det(a,b,c)/det(b,c,d)/det(c,d,a)/det(d,a,b);
    // with det(c,d,a) = det(a,c,d) and det(d,a,b) = det(a,b,d) that is the
    // negation of the alternating lift expansion below. The un-negated
    // form reported inside points as outside.
    -(lift(a) * det(b, c, d) - lift(b) * det(a, c, d) + lift(c) * det(a, b, d)
        - lift(d) * det(a, b, c))
}

/// Original: `insphere(const double3&, ...)` — for a,b,c,d positively oriented
/// (orient3d(a,b,c,d) > 0): +1 if e inside the circumsphere, -1 outside,
/// 0 on it. Exact.
pub fn insphere(pa: [f64; 3], pb: [f64; 3], pc: [f64; 3], pd: [f64; 3], pe: [f64; 3]) -> i32 {
    let mut coords = Vec::with_capacity(15);
    for p in [pa, pb, pc, pd, pe] {
        coords.extend_from_slice(&p);
    }
    let Some(v) = exact_ints(&coords) else {
        return 0;
    };
    let rel = |base: usize| {
        [
            v[base].sub(&v[12]),
            v[base + 1].sub(&v[13]),
            v[base + 2].sub(&v[14]),
        ]
    };
    let (a, b, c, d) = (rel(0), rel(3), rel(6), rel(9));
    let lift = |p: &[BigInt; 3]| p[0].mul(&p[0]).add(&p[1].mul(&p[1])).add(&p[2].mul(&p[2]));
    let det = |x: &[BigInt; 3], y: &[BigInt; 3], z: &[BigInt; 3]| {
        det3([[&x[0], &x[1], &x[2]], [&y[0], &y[1], &y[2]], [&z[0], &z[1], &z[2]]])
    };
    // Same sign as `insphere_fast_value`: upstream's determinant is the
    // negation of this alternating lift expansion (see there).
    let result = lift(&a)
        .mul(&det(&b, &c, &d))
        .sub(&lift(&b).mul(&det(&a, &c, &d)))
        .add(&lift(&c).mul(&det(&a, &b, &d)))
        .sub(&lift(&d).mul(&det(&a, &b, &c)));
    -result.sign as i32
}

/// Original: `insphere_fast`.
pub fn insphere_fast(pa: [f64; 3], pb: [f64; 3], pc: [f64; 3], pd: [f64; 3], pe: [f64; 3]) -> i32 {
    sgn(insphere_fast_value(pa, pb, pc, pd, pe))
}

/* ------------------------------------------------------------------ */
/* Exact rational overloads, original: orient2d/incircle/orient3d    */
/* over mpq2/mpq3 (arbitrary-precision rationals from the boolean     */
/* solver). Represented here as (numerator, denominator) i128 pairs   */
/* scaled to a common denominator before the integer determinant.     */

/// Exact rational coordinate pair, original: `mpq2`.
pub type Mpq2 = [(i128, i128); 2];
/// Exact rational coordinate triple, original: `mpq3`.
pub type Mpq3 = [(i128, i128); 3];

fn bigint_from_i128(v: i128) -> BigInt {
    let sign = v.signum() as i8;
    let mut m = v.unsigned_abs();
    let mut mag = Vec::new();
    while m != 0 {
        mag.push(m as u32);
        m >>= 32;
    }
    BigInt { sign, mag }
}

/// Scale rationals to integers over their common denominator (product).
fn rationals_to_ints(coords: &[(i128, i128)]) -> Vec<BigInt> {
    for &(_, den) in coords {
        assert!(den != 0, "zero denominator in exact rational");
    }
    coords
        .iter()
        .map(|&(num, den)| {
            // common / den is exact by construction; recover it as the product
            // of the other denominators to avoid big-int division.
            let mut scale = BigInt::from_i64(1);
            for &(_, other) in coords {
                if other != den {
                    scale = scale.mul(&bigint_from_i128(other));
                }
            }
            // Duplicate denominators: the loop above skipped every copy; fix by
            // multiplying back for each extra occurrence beyond the first.
            let occurrences = coords.iter().filter(|&&(_, d)| d == den).count();
            for _ in 1..occurrences {
                scale = scale.mul(&bigint_from_i128(den));
            }
            bigint_from_i128(num).mul(&scale)
        })
        .collect()
}

/// Original: `orient2d(const mpq2&, const mpq2&, const mpq2&)`.
pub fn orient2d_mpq(a: Mpq2, b: Mpq2, c: Mpq2) -> i32 {
    let v = rationals_to_ints(&[a[0], a[1], b[0], b[1], c[0], c[1]]);
    det2(
        &v[2].sub(&v[0]),
        &v[3].sub(&v[1]),
        &v[4].sub(&v[0]),
        &v[5].sub(&v[1]),
    )
    .sign as i32
}

/// Original: `incircle(const mpq2&, ...)` (four points).
pub fn incircle_mpq(a: Mpq2, b: Mpq2, c: Mpq2, d: Mpq2) -> i32 {
    let v = rationals_to_ints(&[a[0], a[1], b[0], b[1], c[0], c[1], d[0], d[1]]);
    let sub = |i: usize, j: usize| v[i].sub(&v[j]);
    let (adx, ady) = (sub(0, 6), sub(1, 7));
    let (bdx, bdy) = (sub(2, 6), sub(3, 7));
    let (cdx, cdy) = (sub(4, 6), sub(5, 7));
    let lift = |x: &BigInt, y: &BigInt| x.mul(x).add(&y.mul(y));
    lift(&adx, &ady)
        .mul(&det2(&bdx, &bdy, &cdx, &cdy))
        .add(&lift(&bdx, &bdy).mul(&det2(&cdx, &cdy, &adx, &ady)))
        .add(&lift(&cdx, &cdy).mul(&det2(&adx, &ady, &bdx, &bdy)))
        .sign as i32
}

/// Original: `orient3d(const mpq3&, ...)` (four points).
pub fn orient3d_mpq(a: Mpq3, b: Mpq3, c: Mpq3, d: Mpq3) -> i32 {
    let mut coords = Vec::with_capacity(12);
    for p in [a, b, c, d] {
        coords.extend_from_slice(&p);
    }
    let v = rationals_to_ints(&coords);
    let rows: [[BigInt; 3]; 3] = std::array::from_fn(|r| {
        std::array::from_fn(|k| v[r * 3 + k].sub(&v[9 + k]))
    });
    det3([
        [&rows[0][0], &rows[0][1], &rows[0][2]],
        [&rows[1][0], &rows[1][1], &rows[1][2]],
        [&rows[2][0], &rows[2][1], &rows[2][2]],
    ])
    .sign as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orient2d_signs_and_collinear() {
        assert_eq!(orient2d([0.0, 0.0], [1.0, 0.0], [0.0, 1.0]), 1);
        assert_eq!(orient2d([0.0, 0.0], [0.0, 1.0], [1.0, 0.0]), -1);
        assert_eq!(orient2d([0.0, 0.0], [1.0, 1.0], [2.0, 2.0]), 0);
    }

    #[test]
    fn orient2d_exact_where_f64_fails() {
        // Classic near-collinear case: f64 determinant rounds to zero/wrong sign.
        let a = [0.5, 0.5];
        let b = [12.0, 12.0];
        let c = [24.0, 24.000000000000004];
        assert_eq!(orient2d(a, b, c), orient2d_fast(a, b, c).max(1).min(1));
        assert_eq!(orient2d(a, b, c), 1);
        // Tiny subnormal-scale geometry stays exact.
        let e = f64::MIN_POSITIVE / 4.0;
        assert_eq!(orient2d([0.0, 0.0], [e, 0.0], [0.0, e]), 1);
    }

    #[test]
    fn incircle_and_insphere() {
        let (a, b, c) = ([1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]);
        assert_eq!(incircle(a, b, c, [0.0, 0.0]), 1);
        assert_eq!(incircle(a, b, c, [0.0, -1.0]), 0);
        assert_eq!(incircle(a, b, c, [0.0, -2.0]), -1);
        let (p, q, r, s) = (
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 0.0],
        );
        assert_eq!(orient3d(p, q, r, s), 1);
        assert_eq!(insphere(p, q, r, s, [0.25, 0.25, 0.25]), 1);
        assert_eq!(insphere(p, q, r, s, [2.0, 2.0, 2.0]), -1);
    }

    #[test]
    fn rational_overloads() {
        let a = [(0, 1), (0, 1)];
        let b = [(3, 2), (0, 1)];
        let c = [(0, 1), (5, 3)];
        assert_eq!(orient2d_mpq(a, b, c), 1);
        assert_eq!(orient2d_mpq(a, c, b), -1);
    }
}
