// Port of upstream Blender file `source/blender/blenlib/tests/BLI_delaunay_2d_test.cc`.
//
// Upstream commit: 7d892b4e. Status: written.
//
// The module wiring of the mirrored tree is not in place yet, so this file
// is self-contained: `subject` holds a minimal local implementation of the
// constrained Delaunay triangulation routine that the tests exercise, and
// `tests` holds the ported test cases. The subject implementation is an
// independent implementation written for these tests (exact rational
// predicates, arrangement splitting of constraint segments, Bowyer-Watson
// Delaunay triangulation, constraint insertion by edge flipping, and the
// output filtering modes), not a line-by-line translation of the original.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_delaunay_2d_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 5097;

/// Conversion status of this file.
pub const STATUS: &str = "written";

#[cfg(test)]
mod subject {
    use std::collections::{HashMap, VecDeque};

    /* ------------------------------------------------------------------ */
    /* Arbitrary precision integers and rationals (exact predicates).      */
    /* ------------------------------------------------------------------ */

    #[derive(Clone, Debug)]
    pub struct BigInt {
        sign: i8, // -1, 0, 1
        mag: Vec<u32>, // little-endian, no trailing zero limbs
    }

    impl BigInt {
        pub fn zero() -> Self {
            BigInt { sign: 0, mag: Vec::new() }
        }
        pub fn one() -> Self {
            BigInt::from_i64(1)
        }
        pub fn from_i64(v: i64) -> Self {
            if v == 0 {
                return BigInt::zero();
            }
            let mut mag = Vec::new();
            let mut m = v.unsigned_abs();
            while m > 0 {
                mag.push((m & 0xffff_ffff) as u32);
                m >>= 32;
            }
            BigInt { sign: if v < 0 { -1 } else { 1 }, mag }
        }
        fn normalized(mut self) -> Self {
            while self.mag.last() == Some(&0) {
                self.mag.pop();
            }
            if self.mag.is_empty() {
                self.sign = 0;
            }
            self
        }
        pub fn is_zero(&self) -> bool {
            self.sign == 0
        }
        pub fn neg(&self) -> Self {
            BigInt { sign: -self.sign, mag: self.mag.clone() }
        }
        fn cmp_mag(&self, other: &Self) -> std::cmp::Ordering {
            use std::cmp::Ordering::*;
            if self.mag.len() != other.mag.len() {
                return self.mag.len().cmp(&other.mag.len());
            }
            for i in (0..self.mag.len()).rev() {
                if self.mag[i] != other.mag[i] {
                    return self.mag[i].cmp(&other.mag[i]);
                }
            }
            Equal
        }
        pub fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            use std::cmp::Ordering::*;
            if self.sign != other.sign {
                return self.sign.cmp(&other.sign);
            }
            match self.sign {
                0 => Equal,
                1 => self.cmp_mag(other),
                _ => other.cmp_mag(self),
            }
        }
        fn add_mag(&self, other: &Self) -> Vec<u32> {
            let mut out = Vec::with_capacity(self.mag.len().max(other.mag.len()) + 1);
            let mut carry: u64 = 0;
            for i in 0..self.mag.len().max(other.mag.len()) {
                let a = *self.mag.get(i).unwrap_or(&0) as u64;
                let b = *other.mag.get(i).unwrap_or(&0) as u64;
                let s = a + b + carry;
                out.push((s & 0xffff_ffff) as u32);
                carry = s >> 32;
            }
            if carry > 0 {
                out.push(carry as u32);
            }
            out
        }
        // Requires |self| >= |other|.
        fn sub_mag(&self, other: &Self) -> Vec<u32> {
            let mut out = Vec::with_capacity(self.mag.len());
            let mut borrow: i64 = 0;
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
        pub fn add(&self, other: &Self) -> Self {
            use std::cmp::Ordering::*;
            if self.sign == 0 {
                return other.clone();
            }
            if other.sign == 0 {
                return self.clone();
            }
            if self.sign == other.sign {
                return BigInt { sign: self.sign, mag: self.add_mag(other) }.normalized();
            }
            match self.cmp_mag(other) {
                Equal => BigInt::zero(),
                Greater => BigInt { sign: self.sign, mag: self.sub_mag(other) }.normalized(),
                Less => BigInt { sign: other.sign, mag: other.sub_mag(self) }.normalized(),
            }
        }
        pub fn sub(&self, other: &Self) -> Self {
            self.add(&other.neg())
        }
        pub fn mul(&self, other: &Self) -> Self {
            if self.sign == 0 || other.sign == 0 {
                return BigInt::zero();
            }
            let mut out = vec![0u32; self.mag.len() + other.mag.len()];
            for i in 0..self.mag.len() {
                let mut carry: u64 = 0;
                for j in 0..other.mag.len() {
                    let idx = i + j;
                    let cur = out[idx] as u64
                        + self.mag[i] as u64 * other.mag[j] as u64
                        + carry;
                    out[idx] = (cur & 0xffff_ffff) as u32;
                    carry = cur >> 32;
                }
                let mut idx = i + other.mag.len();
                while carry > 0 {
                    let cur = out[idx] as u64 + carry;
                    out[idx] = (cur & 0xffff_ffff) as u32;
                    carry = cur >> 32;
                    idx += 1;
                }
            }
            BigInt { sign: self.sign * other.sign, mag: out }.normalized()
        }
        pub fn mul_small(&self, m: u32) -> Self {
            if self.sign == 0 || m == 0 {
                return BigInt::zero();
            }
            let mut out = Vec::with_capacity(self.mag.len() + 1);
            let mut carry: u64 = 0;
            for &limb in &self.mag {
                let cur = limb as u64 * m as u64 + carry;
                out.push((cur & 0xffff_ffff) as u32);
                carry = cur >> 32;
            }
            if carry > 0 {
                out.push(carry as u32);
            }
            BigInt { sign: self.sign, mag: out }.normalized()
        }
        pub fn shl(&self, bits: usize) -> Self {
            if self.sign == 0 {
                return BigInt::zero();
            }
            let limb_shift = bits / 32;
            let bit_shift = bits % 32;
            let mut out = vec![0u32; limb_shift];
            if bit_shift == 0 {
                out.extend_from_slice(&self.mag);
            } else {
                let mut carry: u32 = 0;
                for &limb in &self.mag {
                    out.push((limb << bit_shift) | carry);
                    carry = limb >> (32 - bit_shift);
                }
                if carry > 0 {
                    out.push(carry);
                }
            }
            BigInt { sign: self.sign, mag: out }.normalized()
        }
        pub fn to_f64(&self) -> f64 {
            if self.sign == 0 {
                return 0.0;
            }
            let n = self.mag.len();
            let top = self.mag[n - 1] as f64;
            let next = if n > 1 { self.mag[n - 2] as f64 / 4294967296.0 } else { 0.0 };
            let v = (top + next) * 2f64.powi(32 * (n as i32 - 1));
            if self.sign < 0 { -v } else { v }
        }
        pub fn is_one(&self) -> bool {
            self.sign == 1 && self.mag.len() == 1 && self.mag[0] == 1
        }
        /// Greatest common divisor of the magnitudes (non-negative).
        pub fn gcd_abs(&self, other: &Self) -> Self {
            let mag = mag_gcd(&self.mag, &other.mag);
            if mag.is_empty() {
                BigInt::zero()
            } else {
                BigInt { sign: 1, mag }
            }
        }
        /// Exact division by a positive divisor that is known to divide
        /// `self` (used to reduce rationals by their gcd).
        pub fn div_exact(&self, g: &Self) -> Self {
            if self.sign == 0 {
                return BigInt::zero();
            }
            // Fast path: dividing by a power of two is a shift. This is
            // common here because input coordinates are dyadic.
            let nonzero: Vec<&u32> = g.mag.iter().filter(|&&x| x != 0).collect();
            if nonzero.len() == 1 && nonzero[0].is_power_of_two() {
                let mut mag = self.mag.clone();
                mag_shr_in_place(&mut mag, mag_trailing_zeros(&g.mag));
                return BigInt { sign: self.sign, mag }.normalized();
            }
            let (q, _r) = mag_divmod(&self.mag, &g.mag);
            BigInt { sign: self.sign, mag: q }.normalized()
        }
    }

    fn mag_normalize(m: &mut Vec<u32>) {
        while m.last() == Some(&0) {
            m.pop();
        }
    }

    fn mag_cmp(a: &[u32], b: &[u32]) -> std::cmp::Ordering {
        use std::cmp::Ordering::*;
        let la = a.iter().rposition(|&x| x != 0).map_or(0, |i| i + 1);
        let lb = b.iter().rposition(|&x| x != 0).map_or(0, |i| i + 1);
        if la != lb {
            return la.cmp(&lb);
        }
        for i in (0..la).rev() {
            if a[i] != b[i] {
                return a[i].cmp(&b[i]);
            }
        }
        Equal
    }

    fn mag_trailing_zeros(a: &[u32]) -> usize {
        for (i, &limb) in a.iter().enumerate() {
            if limb != 0 {
                return i * 32 + limb.trailing_zeros() as usize;
            }
        }
        0
    }

    fn mag_shr_in_place(a: &mut Vec<u32>, bits: usize) {
        let limb_shift = bits / 32;
        let bit_shift = bits % 32;
        if limb_shift >= a.len() {
            a.clear();
            return;
        }
        if limb_shift > 0 {
            a.drain(..limb_shift);
        }
        if bit_shift > 0 {
            for i in 0..a.len() {
                let low = a[i] >> bit_shift;
                let high = if i + 1 < a.len() {
                    a[i + 1] << (32 - bit_shift)
                } else {
                    0
                };
                a[i] = low | high;
            }
        }
        mag_normalize(a);
    }

    // Requires a >= b (as magnitudes).
    fn mag_sub_in_place(a: &mut Vec<u32>, b: &[u32]) {
        let mut borrow: i64 = 0;
        for i in 0..a.len() {
            let d = a[i] as i64 - *b.get(i).unwrap_or(&0) as i64 - borrow;
            if d < 0 {
                a[i] = (d + (1i64 << 32)) as u32;
                borrow = 1;
            } else {
                a[i] = d as u32;
                borrow = 0;
            }
        }
        mag_normalize(a);
    }

    /// Binary (Stein) gcd of two magnitudes, in place on limb vectors.
    fn mag_gcd(a: &[u32], b: &[u32]) -> Vec<u32> {
        if mag_cmp(a, &[0]) == std::cmp::Ordering::Equal || a.is_empty() {
            let mut out = b.to_vec();
            mag_normalize(&mut out);
            return out;
        }
        if b.is_empty() || mag_cmp(b, &[0]) == std::cmp::Ordering::Equal {
            let mut out = a.to_vec();
            mag_normalize(&mut out);
            return out;
        }
        let shift = mag_trailing_zeros(a).min(mag_trailing_zeros(b));
        let mut u = a.to_vec();
        let u_tz = mag_trailing_zeros(&u);
        mag_shr_in_place(&mut u, u_tz);
        let mut v = b.to_vec();
        let v_tz = mag_trailing_zeros(&v);
        mag_shr_in_place(&mut v, v_tz);
        loop {
            if u == v {
                break;
            }
            if mag_cmp(&u, &v) == std::cmp::Ordering::Less {
                std::mem::swap(&mut u, &mut v);
            }
            // u > v, both odd, so u - v is even and non-zero.
            mag_sub_in_place(&mut u, &v);
            let tz = mag_trailing_zeros(&u);
            mag_shr_in_place(&mut u, tz);
        }
        // Multiply back the common power of two.
        let mut out = BigInt { sign: 1, mag: u }.shl(shift).mag;
        mag_normalize(&mut out);
        out
    }

    /// Binary long division of magnitudes; returns (quotient, remainder).
    fn mag_divmod(a: &[u32], b: &[u32]) -> (Vec<u32>, Vec<u32>) {
        if b.is_empty() || mag_cmp(b, &[0]) == std::cmp::Ordering::Equal {
            return (Vec::new(), a.to_vec());
        }
        if mag_cmp(a, b) == std::cmp::Ordering::Less {
            let mut r = a.to_vec();
            mag_normalize(&mut r);
            return (Vec::new(), r);
        }
        let top = a.iter().rposition(|&x| x != 0).unwrap_or(0);
        let bit_len = top * 32 + (32 - a[top].leading_zeros() as usize);
        let mut q = vec![0u32; a.len()];
        let mut r: Vec<u32> = Vec::new();
        for i in (0..bit_len).rev() {
            // r = (r << 1) | bit i of a
            let mut carry: u32 = 0;
            for limb in r.iter_mut() {
                let new_carry = *limb >> 31;
                *limb = (*limb << 1) | carry;
                carry = new_carry;
            }
            if carry > 0 {
                r.push(carry);
            }
            if (a[i / 32] >> (i % 32)) & 1 == 1 {
                if r.is_empty() {
                    r.push(1);
                } else {
                    r[0] |= 1;
                }
            }
            if mag_cmp(&r, b) != std::cmp::Ordering::Less {
                mag_sub_in_place(&mut r, b);
                q[i / 32] |= 1u32 << (i % 32);
            }
        }
        mag_normalize(&mut q);
        mag_normalize(&mut r);
        (q, r)
    }

    #[derive(Clone, Debug)]
    pub struct Rat {
        n: BigInt,
        d: BigInt, // always positive
    }

    impl Rat {
        pub fn zero() -> Self {
            Rat { n: BigInt::zero(), d: BigInt::one() }
        }
        pub fn from_i64(v: i64) -> Self {
            Rat { n: BigInt::from_i64(v), d: BigInt::one() }
        }
        pub fn from_f64(v: f64) -> Self {
            if v == 0.0 || !v.is_finite() {
                return Rat::zero();
            }
            let bits = v.to_bits();
            let sign = if bits >> 63 == 1 { -1i64 } else { 1i64 };
            let exp = ((bits >> 52) & 0x7ff) as i64;
            let frac = bits & ((1u64 << 52) - 1);
            let (mantissa, e) = if exp == 0 {
                (frac, -1074i64)
            } else {
                (frac | (1u64 << 52), exp - 1075)
            };
            // Strip trailing zero bits so the rational is reduced
            // (odd mantissa over a power of two).
            let tz = mantissa.trailing_zeros() as i64;
            let mantissa = mantissa >> tz;
            let e = e + tz;
            // mantissa fits in i64 magnitude (< 2^53)
            let n = BigInt::from_i64(sign * mantissa as i64);
            if e >= 0 {
                Rat { n: n.shl(e as usize), d: BigInt::one() }
            } else {
                Rat { n, d: BigInt::one().shl((-e) as usize) }
            }
        }
        pub fn from_decimal(s: &str) -> Self {
            let s = s.trim();
            let (sign, s) = if let Some(rest) = s.strip_prefix('-') {
                (-1i64, rest)
            } else if let Some(rest) = s.strip_prefix('+') {
                (1i64, rest)
            } else {
                (1i64, s)
            };
            let (mantissa_str, exp10) = match s.find(['e', 'E']) {
                Some(pos) => {
                    let e: i64 = s[pos + 1..].parse().unwrap_or(0);
                    (&s[..pos], e)
                }
                None => (s, 0i64),
            };
            let mut digits = BigInt::zero();
            let mut frac_digits: i64 = 0;
            let mut seen_dot = false;
            for c in mantissa_str.chars() {
                if c == '.' {
                    seen_dot = true;
                } else if let Some(d) = c.to_digit(10) {
                    digits = digits.mul_small(10).add(&BigInt::from_i64(d as i64));
                    if seen_dot {
                        frac_digits += 1;
                    }
                }
            }
            if sign < 0 {
                digits = digits.neg();
            }
            let scale = exp10 - frac_digits;
            if scale >= 0 {
                let mut n = digits;
                for _ in 0..scale {
                    n = n.mul_small(10);
                }
                Rat::reduced(n, BigInt::one())
            } else {
                let mut d = BigInt::one();
                for _ in 0..(-scale) {
                    d = d.mul_small(10);
                }
                Rat::reduced(digits, d)
            }
        }
        /// Build a rational in lowest terms with a positive denominator.
        ///
        /// Reduction is essential, not cosmetic: intersection points are
        /// computed from endpoints that may themselves be earlier
        /// intersection points, so unreduced numerator/denominator bit
        /// lengths multiply at every generation and exact predicates
        /// degenerate into arithmetic on thousand-bit integers. In
        /// lowest terms an intersection of two input segments stays
        /// bounded by the input coordinate size.
        pub fn reduced(n: BigInt, d: BigInt) -> Self {
            if n.is_zero() {
                return Rat::zero();
            }
            let (n, d) = if d.sign < 0 { (n.neg(), d.neg()) } else { (n, d) };
            let g = n.gcd_abs(&d);
            if g.is_one() || g.is_zero() {
                Rat { n, d }
            } else {
                Rat { n: n.div_exact(&g), d: d.div_exact(&g) }
            }
        }
        pub fn add(&self, other: &Self) -> Self {
            Rat::reduced(
                self.n.mul(&other.d).add(&other.n.mul(&self.d)),
                self.d.mul(&other.d),
            )
        }
        pub fn sub(&self, other: &Self) -> Self {
            Rat::reduced(
                self.n.mul(&other.d).sub(&other.n.mul(&self.d)),
                self.d.mul(&other.d),
            )
        }
        pub fn mul(&self, other: &Self) -> Self {
            Rat::reduced(self.n.mul(&other.n), self.d.mul(&other.d))
        }
        pub fn div(&self, other: &Self) -> Self {
            // Caller guarantees other != 0.
            Rat::reduced(self.n.mul(&other.d), self.d.mul(&other.n))
        }
        pub fn neg(&self) -> Self {
            Rat { n: self.n.neg(), d: self.d.clone() }
        }
        pub fn sign(&self) -> i32 {
            self.n.sign as i32
        }
        pub fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.n.mul(&other.d).cmp(&other.n.mul(&self.d))
        }
        pub fn to_f64(&self) -> f64 {
            self.n.to_f64() / self.d.to_f64()
        }
    }

    #[derive(Clone, Debug)]
    pub struct Pt {
        pub x: Rat,
        pub y: Rat,
        pub fx: f64,
        pub fy: f64,
    }

    impl Pt {
        pub fn from_rats(x: Rat, y: Rat) -> Self {
            let fx = x.to_f64();
            let fy = y.to_f64();
            Pt { x, y, fx, fy }
        }
        pub fn from_f64(x: f64, y: f64) -> Self {
            Pt { x: Rat::from_f64(x), y: Rat::from_f64(y), fx: x, fy: y }
        }
        pub fn add(&self, other: &Pt) -> Pt {
            Pt::from_rats(self.x.add(&other.x), self.y.add(&other.y))
        }
        pub fn eq_exact(&self, other: &Pt) -> bool {
            self.x.cmp(&other.x) == std::cmp::Ordering::Equal
                && self.y.cmp(&other.y) == std::cmp::Ordering::Equal
        }
    }

    /// Numerator and (positive) denominator of `u - v` for reduced
    /// rationals, without reducing the result.
    fn diff_num_den(u: &Rat, v: &Rat) -> (BigInt, BigInt) {
        (
            u.n.mul(&v.d).sub(&v.n.mul(&u.d)),
            u.d.mul(&v.d),
        )
    }

    /// Homogeneous integer coordinates `(X, Y, W)` with `x = X / W`,
    /// `y = Y / W` and `W > 0`.
    fn homogeneous(p: &Pt) -> (BigInt, BigInt, BigInt) {
        (
            p.x.n.mul(&p.y.d),
            p.y.n.mul(&p.x.d),
            p.x.d.mul(&p.y.d),
        )
    }

    fn cross3(
        u: &(BigInt, BigInt, BigInt),
        v: &(BigInt, BigInt, BigInt),
    ) -> (BigInt, BigInt, BigInt) {
        (
            u.1.mul(&v.2).sub(&u.2.mul(&v.1)),
            u.2.mul(&v.0).sub(&u.0.mul(&v.2)),
            u.0.mul(&v.1).sub(&u.1.mul(&v.0)),
        )
    }

    /// Exact orientation sign via an integer determinant: with
    /// `dx1 = dx1n/dx1d` etc. (denominators positive), the determinant
    /// `dx1*dy2 - dy1*dx2` has the sign of
    /// `(dx1n*dy2n)*(dy1d*dx2d) - (dy1n*dx2n)*(dx1d*dy2d)`.
    /// No rational arithmetic (and no gcd) is needed.
    fn orient_sign_exact(a: &Pt, b: &Pt, c: &Pt) -> i32 {
        let (dx1n, dx1d) = diff_num_den(&b.x, &a.x);
        let (dy1n, dy1d) = diff_num_den(&b.y, &a.y);
        let (dx2n, dx2d) = diff_num_den(&c.x, &a.x);
        let (dy2n, dy2d) = diff_num_den(&c.y, &a.y);
        let t1 = dx1n.mul(&dy2n);
        let d1 = dx1d.mul(&dy2d);
        let t2 = dy1n.mul(&dx2n);
        let d2 = dy1d.mul(&dx2d);
        t1.mul(&d2).sub(&t2.mul(&d1)).sign as i32
    }

    /// Sign of the orientation determinant: positive when `c` is left of
    /// the directed line `a -> b`.
    pub fn orient_sign(a: &Pt, b: &Pt, c: &Pt) -> i32 {
        let dx1 = b.fx - a.fx;
        let dy1 = b.fy - a.fy;
        let dx2 = c.fx - a.fx;
        let dy2 = c.fy - a.fy;
        let det = dx1 * dy2 - dy1 * dx2;
        let scale = (dx1 * dy2).abs() + (dy1 * dx2).abs();
        let coord = a.fx.abs().max(a.fy.abs()).max(b.fx.abs()).max(b.fy.abs())
            .max(c.fx.abs()).max(c.fy.abs());
        // Filter bound: f64 evaluation error is a few ulps of `scale`
        // (Shewchuk's bound is ~3.3e-16 * scale), and the stored f64
        // coordinates differ from the exact rationals by at most a few
        // ulps of `coord`, perturbing the determinant by at most
        // ~4 * 2^-52 * coord * (|dx1|+|dy1|+|dx2|+|dy2|). The bound
        // below keeps a wide margin over both while staying far tighter
        // than a flat absolute epsilon, so exact evaluation is reserved
        // for genuinely (near-)collinear triples.
        let bound = 1e-14 * scale
            + 1e-14 * coord * (dx1.abs() + dy1.abs() + dx2.abs() + dy2.abs());
        if det > bound {
            1
        } else if det < -bound {
            -1
        } else {
            orient_sign_exact(a, b, c)
        }
    }

    /// Positive when `d` lies strictly inside the circumcircle of the
    /// counter-clockwise triangle `a, b, c`; zero when cocircular.
    pub fn incircle_sign(a: &Pt, b: &Pt, c: &Pt, d: &Pt) -> i32 {
        let adx = a.fx - d.fx;
        let ady = a.fy - d.fy;
        let bdx = b.fx - d.fx;
        let bdy = b.fy - d.fy;
        let cdx = c.fx - d.fx;
        let cdy = c.fy - d.fy;
        let abdet = adx * bdy - bdx * ady;
        let bcdet = bdx * cdy - cdx * bdy;
        let cadet = cdx * ady - adx * cdy;
        let alift = adx * adx + ady * ady;
        let blift = bdx * bdx + bdy * bdy;
        let clift = cdx * cdx + cdy * cdy;
        let det = alift * bcdet + blift * cadet + clift * abdet;
        let scale = (alift * bcdet).abs() + (blift * cadet).abs() + (clift * abdet).abs();
        let coord = a.fx.abs().max(a.fy.abs()).max(b.fx.abs()).max(b.fy.abs())
            .max(c.fx.abs()).max(c.fy.abs()).max(d.fx.abs()).max(d.fy.abs());
        // Filter bound, as in `orient_sign`: f64 evaluation error is
        // ~1e-15 * scale (Shewchuk), and the few-ulp gap between the
        // stored f64 coordinates and the exact rationals perturbs the
        // determinant by O(ulp(coord) * edge^3), bounded here by the
        // lift-sum term with a wide margin.
        let lift_sum = alift + blift + clift;
        let bound = 4e-14 * scale + 1e-13 * coord * lift_sum * lift_sum.sqrt();
        if det > bound {
            return 1;
        }
        if det < -bound {
            return -1;
        }
        // Exact evaluation as an integer determinant. With homogeneous
        // coordinates (X, Y, W) per point and
        // Ua = (Xa*Wd - Xd*Wa, Ya*Wd - Yd*Wa) (so a - d = Ua/(Wa*Wd)),
        // and Ub, Uc likewise, the incircle determinant
        // alift*bcdet + blift*cadet + clift*abdet, multiplied by the
        // positive factor Wa^2*Wb^2*Wc^2*Wd^4, equals
        // Wb*Wc*|Ua|^2*cross(Ub,Uc) + Wc*Wa*|Ub|^2*cross(Uc,Ua)
        //   + Wa*Wb*|Uc|^2*cross(Ua,Ub).
        let (xa, ya, wa) = homogeneous(a);
        let (xb, yb, wb) = homogeneous(b);
        let (xc, yc, wc) = homogeneous(c);
        let (xd, yd, wd) = homogeneous(d);
        let ua = (
            xa.mul(&wd).sub(&xd.mul(&wa)),
            ya.mul(&wd).sub(&yd.mul(&wa)),
        );
        let ub = (
            xb.mul(&wd).sub(&xd.mul(&wb)),
            yb.mul(&wd).sub(&yd.mul(&wb)),
        );
        let uc = (
            xc.mul(&wd).sub(&xd.mul(&wc)),
            yc.mul(&wd).sub(&yd.mul(&wc)),
        );
        let cross = |u: &(BigInt, BigInt), v: &(BigInt, BigInt)| {
            u.0.mul(&v.1).sub(&u.1.mul(&v.0))
        };
        let norm = |u: &(BigInt, BigInt)| u.0.mul(&u.0).add(&u.1.mul(&u.1));
        let term1 = wb.mul(&wc).mul(&norm(&ua)).mul(&cross(&ub, &uc));
        let term2 = wc.mul(&wa).mul(&norm(&ub)).mul(&cross(&uc, &ua));
        let term3 = wa.mul(&wb).mul(&norm(&uc)).mul(&cross(&ua, &ub));
        term1.add(&term2).add(&term3).sign as i32
    }

    /* ------------------------------------------------------------------ */
    /* Public input / output types mirroring the original interface.       */
    /* ------------------------------------------------------------------ */

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Mode {
        Double,
        Mpq,
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub struct OutputType(pub u8);
    pub const CDT_FULL: OutputType = OutputType(0);
    pub const CDT_INSIDE: OutputType = OutputType(1);
    pub const CDT_INSIDE_WITH_HOLES: OutputType = OutputType(2);
    pub const CDT_INSIDE_WITH_HOLES_NONZERO: OutputType = OutputType(3);
    pub const CDT_CONSTRAINTS: OutputType = OutputType(4);
    pub const CDT_CONSTRAINTS_VALID_BMESH: OutputType = OutputType(5);
    pub const CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES: OutputType = OutputType(6);
    pub const CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES_NONZERO: OutputType = OutputType(7);

    pub const CDT_NO_ORIG_IDS: u32 = 0;
    pub const CDT_ORIG_VERTS: u32 = 1 << 0;
    pub const CDT_INTERSECTED_EDGES: u32 = 1 << 1;
    pub const CDT_ORIG_EDGES: u32 = 1 << 2;
    pub const CDT_ORIG_FACES: u32 = 1 << 3;
    pub const CDT_CW_ORIG_FACES: u32 = 1 << 4;
    #[allow(dead_code)]
    pub const CDT_ONLY_ONE_ORIG: u32 = 1 << 5;

    #[derive(Clone)]
    pub struct Input {
        pub vert: Vec<Pt>,
        pub edge: Vec<(i32, i32)>,
        pub face: Vec<Vec<i32>>,
        pub epsilon: f64,
        pub needed_ids: u32,
        pub mode: Mode,
    }

    impl Input {
        pub fn new(mode: Mode) -> Self {
            Input {
                vert: Vec::new(),
                edge: Vec::new(),
                face: Vec::new(),
                epsilon: 0.0,
                needed_ids: CDT_NO_ORIG_IDS,
                mode,
            }
        }
    }

    pub struct Output {
        pub vert: Vec<Pt>,
        pub edge: Vec<(i32, i32)>,
        pub face: Vec<Vec<i32>>,
        pub vert_orig: Vec<Vec<u32>>,
        pub edge_orig: Vec<Vec<u32>>,
        pub face_orig: Vec<Vec<u32>>,
        pub intersected_edges_orig: Vec<(i32, i32)>,
        pub face_edge_offset: u32,
    }

    impl Output {
        fn empty(face_edge_offset: u32) -> Self {
            Output {
                vert: Vec::new(),
                edge: Vec::new(),
                face: Vec::new(),
                vert_orig: Vec::new(),
                edge_orig: Vec::new(),
                face_orig: Vec::new(),
                intersected_edges_orig: Vec::new(),
                face_edge_offset,
            }
        }
    }

    pub fn pt_from_decimal(sx: &str, sy: &str, mode: Mode) -> Pt {
        match mode {
            Mode::Double => {
                let x: f64 = sx.parse().unwrap_or(0.0);
                let y: f64 = sy.parse().unwrap_or(0.0);
                Pt::from_f64(x, y)
            }
            Mode::Mpq => Pt::from_rats(Rat::from_decimal(sx), Rat::from_decimal(sy)),
        }
    }

    /// Parse the test spec format: a header line with vertex, edge and face
    /// counts, then vertex coordinate lines, edge index lines and face
    /// index lines.
    pub fn fill_input_from_string(spec: &str, mode: Mode) -> Input {
        let mut lines = spec.lines();
        let header = lines.next().unwrap_or("");
        let mut hdr = header.split_whitespace();
        let nverts: usize = hdr.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let nedges: usize = hdr.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let nfaces: usize = hdr.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        if nverts == 0 {
            return Input::new(mode);
        }
        let mut input = Input::new(mode);
        for _ in 0..nverts {
            let line = lines.next().unwrap_or("");
            let mut parts = line.split_whitespace();
            let sx = parts.next().unwrap_or("0");
            let sy = parts.next().unwrap_or("0");
            input.vert.push(pt_from_decimal(sx, sy, mode));
        }
        for _ in 0..nedges {
            let line = lines.next().unwrap_or("");
            let mut parts = line.split_whitespace();
            let e0: i32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            let e1: i32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            input.edge.push((e0, e1));
        }
        for _ in 0..nfaces {
            let line = lines.next().unwrap_or("");
            let face: Vec<i32> =
                line.split_whitespace().filter_map(|s| s.parse().ok()).collect();
            input.face.push(face);
        }
        input.needed_ids = CDT_ORIG_VERTS | CDT_ORIG_EDGES | CDT_ORIG_FACES;
        input.epsilon = match mode {
            Mode::Double => 0.00001,
            Mode::Mpq => 0.0,
        };
        input
    }

    /* ------------------------------------------------------------------ */
    /* Arrangement: split constraint segments at intersections.            */
    /* ------------------------------------------------------------------ */

    struct Node {
        pt: Pt,
        orig: Vec<u32>,
        intersected: (i32, i32),
    }

    #[derive(Clone)]
    struct Atomic {
        a: usize,
        b: usize,
        ids: Vec<u32>,
        boundary: i32,
        winding: i32, // face traversals a->b minus b->a
        deleted: bool,
    }

    struct Arrangement {
        nodes: Vec<Node>,
        atomics: Vec<Atomic>,
        atomic_index: HashMap<(usize, usize), usize>,
        // Uniform grid over atomic edges and nodes for candidate lookup.
        cell: f64,
        origin: (f64, f64),
        edge_grid: HashMap<(i64, i64), Vec<usize>>,
        big_edges: Vec<usize>,
        node_grid: HashMap<(i64, i64), Vec<usize>>,
        seen_stamp: Vec<u32>,
        stamp: u32,
    }

    impl Arrangement {
        fn new(nodes: Vec<Node>) -> Self {
            let (mut minx, mut miny) = (f64::INFINITY, f64::INFINITY);
            let (mut maxx, mut maxy) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
            for n in &nodes {
                minx = minx.min(n.pt.fx);
                miny = miny.min(n.pt.fy);
                maxx = maxx.max(n.pt.fx);
                maxy = maxy.max(n.pt.fy);
            }
            if !minx.is_finite() {
                minx = 0.0;
                miny = 0.0;
                maxx = 1.0;
                maxy = 1.0;
            }
            let extent = (maxx - minx).max(maxy - miny).max(1e-9);
            let mut arr = Arrangement {
                nodes,
                atomics: Vec::new(),
                atomic_index: HashMap::new(),
                cell: extent / 128.0,
                origin: (minx, miny),
                edge_grid: HashMap::new(),
                big_edges: Vec::new(),
                node_grid: HashMap::new(),
                seen_stamp: Vec::new(),
                stamp: 0,
            };
            for i in 0..arr.nodes.len() {
                arr.grid_insert_node(i);
            }
            arr
        }

        fn cell_of(&self, x: f64, y: f64) -> (i64, i64) {
            (
                ((x - self.origin.0) / self.cell).floor() as i64,
                ((y - self.origin.1) / self.cell).floor() as i64,
            )
        }

        fn grid_insert_node(&mut self, idx: usize) {
            let c = self.cell_of(self.nodes[idx].pt.fx, self.nodes[idx].pt.fy);
            self.node_grid.entry(c).or_default().push(idx);
        }

        fn grid_insert_edge(&mut self, idx: usize) {
            let (a, b) = (self.atomics[idx].a, self.atomics[idx].b);
            let (ax, ay) = (self.nodes[a].pt.fx, self.nodes[a].pt.fy);
            let (bx, by) = (self.nodes[b].pt.fx, self.nodes[b].pt.fy);
            let c0 = self.cell_of(ax.min(bx), ay.min(by));
            let c1 = self.cell_of(ax.max(bx), ay.max(by));
            let cells = (c1.0 - c0.0 + 1).saturating_mul(c1.1 - c0.1 + 1);
            // Cap grid entries per edge: long edges go to `big_edges`
            // (scanned per query) instead of flooding hundreds of cell
            // lists, which every later query would have to walk past
            // (including after the edge is split and deleted).
            if cells > 64 {
                self.big_edges.push(idx);
                return;
            }
            for cx in c0.0..=c1.0 {
                for cy in c0.1..=c1.1 {
                    self.edge_grid.entry((cx, cy)).or_default().push(idx);
                }
            }
        }

        fn candidate_edges(&mut self, p: &Pt, q: &Pt) -> Vec<usize> {
            self.stamp += 1;
            let stamp = self.stamp;
            if self.seen_stamp.len() < self.atomics.len() {
                self.seen_stamp.resize(self.atomics.len(), 0);
            }
            let mut out = Vec::new();
            let c0 = self.cell_of(p.fx.min(q.fx), p.fy.min(q.fy));
            let c1 = self.cell_of(p.fx.max(q.fx), p.fy.max(q.fy));
            let cells = (c1.0 - c0.0 + 1).saturating_mul(c1.1 - c0.1 + 1);
            if cells > 4096 {
                // Very long segment: fall back to scanning all atomics.
                return (0..self.atomics.len()).filter(|&i| !self.atomics[i].deleted).collect();
            }
            for cx in c0.0..=c1.0 {
                for cy in c0.1..=c1.1 {
                    if let Some(list) = self.edge_grid.get(&(cx, cy)) {
                        for &idx in list {
                            if idx < self.seen_stamp.len() && self.seen_stamp[idx] != stamp {
                                self.seen_stamp[idx] = stamp;
                                if !self.atomics[idx].deleted {
                                    out.push(idx);
                                }
                            }
                        }
                    }
                }
            }
            for &idx in &self.big_edges {
                if idx < self.seen_stamp.len() && self.seen_stamp[idx] != stamp {
                    self.seen_stamp[idx] = stamp;
                    if !self.atomics[idx].deleted {
                        out.push(idx);
                    }
                }
            }
            out
        }

        fn candidate_nodes(&self, p: &Pt, q: &Pt) -> Vec<usize> {
            let c0 = self.cell_of(p.fx.min(q.fx), p.fy.min(q.fy));
            let c1 = self.cell_of(p.fx.max(q.fx), p.fy.max(q.fy));
            let cells = (c1.0 - c0.0 + 1).saturating_mul(c1.1 - c0.1 + 1);
            if cells > 4096 {
                return (0..self.nodes.len()).collect();
            }
            let mut out = Vec::new();
            for cx in c0.0..=c1.0 {
                for cy in c0.1..=c1.1 {
                    if let Some(list) = self.node_grid.get(&(cx, cy)) {
                        out.extend_from_slice(list);
                    }
                }
            }
            out
        }

        fn add_atomic(&mut self, a: usize, b: usize, ids: Vec<u32>, boundary: i32, winding: i32) -> usize {
            let idx = self.atomics.len();
            self.atomics.push(Atomic { a, b, ids, boundary, winding, deleted: false });
            self.atomic_index.insert((a.min(b), a.max(b)), idx);
            if self.seen_stamp.len() < self.atomics.len() {
                self.seen_stamp.resize(self.atomics.len(), 0);
            }
            self.grid_insert_edge(idx);
            idx
        }

        /// Split atomic edge `idx` at the given interior nodes (in order
        /// along a->b). The pieces inherit ids, boundary count and winding.
        fn split_atomic(&mut self, idx: usize, mids: &[usize]) {
            if mids.is_empty() || self.atomics[idx].deleted {
                return;
            }
            let old = self.atomics[idx].clone();
            self.atomics[idx].deleted = true;
            self.atomic_index.remove(&(old.a.min(old.b), old.a.max(old.b)));
            let mut chain = vec![old.a];
            chain.extend_from_slice(mids);
            chain.push(old.b);
            for w in chain.windows(2) {
                if w[0] != w[1] {
                    self.add_atomic(w[0], w[1], old.ids.clone(), old.boundary, old.winding);
                }
            }
        }
    }

    /// Parameter of point `r` (known collinear) along segment `p -> q`,
    /// as an exact rational.
    fn param_along(p: &Pt, q: &Pt, r: &Pt) -> Rat {
        let dx = q.x.sub(&p.x);
        if dx.sign() != 0 {
            r.x.sub(&p.x).div(&dx)
        } else {
            r.y.sub(&p.y).div(&q.y.sub(&p.y))
        }
    }

    fn rat_between_0_1(t: &Rat) -> bool {
        t.sign() > 0 && t.cmp(&Rat::from_i64(1)) == std::cmp::Ordering::Less
    }

    struct SegEvent {
        t: Rat,
        node: Option<usize>,
        new_pt: Option<Pt>,
        crossed: Option<usize>, // atomic index to split at this point
        crossed_first_id: u32,
    }

    /// Insert one constraint segment. Returns the chain of atomic edge
    /// indices along the segment, or `None` for a degenerate segment.
    /// `face_traversal` marks segments that come from an input face
    /// boundary (counted for hole detection).
    fn add_segment(
        arr: &mut Arrangement,
        p_node: usize,
        q_node: usize,
        id: u32,
        face_traversal: bool,
        epsilon: f64,
    ) -> Option<Vec<usize>> {
        if p_node == q_node {
            return None;
        }
        let p = arr.nodes[p_node].pt.clone();
        let q = arr.nodes[q_node].pt.clone();
        if p.eq_exact(&q) {
            return None;
        }
        let mut events: Vec<SegEvent> = Vec::new();
        // Splits of existing atomics at the segment endpoints.
        let mut endpoint_splits: Vec<(usize, usize)> = Vec::new(); // (atomic, node)

        let candidates = arr.candidate_edges(&p, &q);
        for eidx in candidates {
            // Borrow, do not clone: this loop runs over every candidate
            // atomic for every inserted segment.
            let (ea, eb) = (arr.atomics[eidx].a, arr.atomics[eidx].b);
            let a = &arr.nodes[ea].pt;
            let b = &arr.nodes[eb].pt;
            // Bounding box reject (with a small margin).
            if a.fx.max(b.fx) < p.fx.min(q.fx) - 1e-12
                || a.fx.min(b.fx) > p.fx.max(q.fx) + 1e-12
                || a.fy.max(b.fy) < p.fy.min(q.fy) - 1e-12
                || a.fy.min(b.fy) > p.fy.max(q.fy) + 1e-12
            {
                continue;
            }
            let o1 = orient_sign(&p, &q, a);
            let o2 = orient_sign(&p, &q, b);
            let o3 = orient_sign(a, b, &p);
            let o4 = orient_sign(a, b, &q);
            if o1 == 0 && o2 == 0 {
                // Collinear: endpoints of the existing edge lying in the
                // interior of the new segment become split points.
                for &(node, pt) in &[(ea, a), (eb, b)] {
                    if node != p_node && node != q_node {
                        let t = param_along(&p, &q, pt);
                        if rat_between_0_1(&t) {
                            events.push(SegEvent {
                                t,
                                node: Some(node),
                                new_pt: None,
                                crossed: None,
                                crossed_first_id: 0,
                            });
                        }
                    }
                }
                // Segment endpoints lying in the interior of the existing
                // edge split it.
                if o3 == 0 {
                    let t = param_along(a, b, &p);
                    if rat_between_0_1(&t) {
                        endpoint_splits.push((eidx, p_node));
                    }
                }
                if o4 == 0 {
                    let t = param_along(a, b, &q);
                    if rat_between_0_1(&t) {
                        endpoint_splits.push((eidx, q_node));
                    }
                }
                continue;
            }
            let mut handled = false;
            if o1 == 0 {
                let t = param_along(&p, &q, a);
                if rat_between_0_1(&t) {
                    events.push(SegEvent {
                        t,
                        node: Some(ea),
                        new_pt: None,
                        crossed: None,
                        crossed_first_id: 0,
                    });
                    handled = true;
                }
            }
            if o2 == 0 {
                let t = param_along(&p, &q, b);
                if rat_between_0_1(&t) {
                    events.push(SegEvent {
                        t,
                        node: Some(eb),
                        new_pt: None,
                        crossed: None,
                        crossed_first_id: 0,
                    });
                    handled = true;
                }
            }
            if o3 == 0 {
                let t = param_along(a, b, &p);
                if rat_between_0_1(&t) {
                    endpoint_splits.push((eidx, p_node));
                    handled = true;
                }
            }
            if o4 == 0 {
                let t = param_along(a, b, &q);
                if rat_between_0_1(&t) {
                    endpoint_splits.push((eidx, q_node));
                    handled = true;
                }
            }
            if handled {
                continue;
            }
            if o1 * o2 < 0 && o3 * o4 < 0 {
                // Proper crossing. Compute the exact intersection point
                // in homogeneous integer coordinates: the intersection of
                // lines (p x q) and (a x b) is (p x q) x (a x b). This
                // needs only two rational reductions (one per
                // coordinate), and because the endpoints are reduced,
                // the result stays bounded by the input size even when
                // `a`/`b` are themselves earlier intersection points.
                let line1 = cross3(&homogeneous(&p), &homogeneous(&q));
                let line2 = cross3(&homogeneous(a), &homogeneous(b));
                let (ixn, iyn, iw) = cross3(&line1, &line2);
                let ipt = Pt::from_rats(
                    Rat::reduced(ixn, iw.clone()),
                    Rat::reduced(iyn, iw),
                );
                let t = param_along(&p, &q, &ipt);
                let crossed_first_id =
                    arr.atomics[eidx].ids.first().copied().unwrap_or(0);
                // Epsilon snapping to an endpoint, as in the original.
                let snap = |pt: &Pt| -> bool {
                    epsilon > 0.0
                        && (ipt.fx - pt.fx).hypot(ipt.fy - pt.fy) <= epsilon
                };
                if snap(&p) {
                    endpoint_splits.push((eidx, p_node));
                } else if snap(&q) {
                    endpoint_splits.push((eidx, q_node));
                } else if snap(a) {
                    events.push(SegEvent {
                        t: param_along(&p, &q, a),
                        node: Some(ea),
                        new_pt: None,
                        crossed: Some(eidx),
                        crossed_first_id,
                    });
                } else if snap(b) {
                    events.push(SegEvent {
                        t: param_along(&p, &q, b),
                        node: Some(eb),
                        new_pt: None,
                        crossed: Some(eidx),
                        crossed_first_id,
                    });
                } else {
                    events.push(SegEvent {
                        t,
                        node: None,
                        new_pt: Some(ipt),
                        crossed: Some(eidx),
                        crossed_first_id,
                    });
                }
            }
        }

        // Existing nodes lying in the interior of the segment.
        for nidx in arr.candidate_nodes(&p, &q) {
            if nidx == p_node || nidx == q_node {
                continue;
            }
            let r = &arr.nodes[nidx].pt;
            if r.fx < p.fx.min(q.fx) - 1e-12
                || r.fx > p.fx.max(q.fx) + 1e-12
                || r.fy < p.fy.min(q.fy) - 1e-12
                || r.fy > p.fy.max(q.fy) + 1e-12
            {
                continue;
            }
            if orient_sign(&p, &q, r) == 0 {
                let t = param_along(&p, &q, r);
                if rat_between_0_1(&t) {
                    events.push(SegEvent {
                        t,
                        node: Some(nidx),
                        new_pt: None,
                        crossed: None,
                        crossed_first_id: 0,
                    });
                }
            }
        }

        // Sort events along the segment and merge duplicates.
        events.sort_by(|x, y| x.t.cmp(&y.t));
        struct Merged {
            node: Option<usize>,
            new_pt: Option<Pt>,
            crossed: Vec<(usize, u32)>,
        }
        let mut merged: Vec<Merged> = Vec::new();
        for ev in events {
            let mut found: Option<usize> = None;
            for (i, m) in merged.iter().enumerate() {
                let same = match (m.node, ev.node) {
                    (Some(x), Some(y)) => x == y,
                    (Some(x), None) => {
                        ev.new_pt.as_ref().map_or(false, |pt| arr.nodes[x].pt.eq_exact(pt))
                    }
                    (None, Some(y)) => {
                        m.new_pt.as_ref().map_or(false, |pt| arr.nodes[y].pt.eq_exact(pt))
                    }
                    (None, None) => match (&m.new_pt, &ev.new_pt) {
                        (Some(x), Some(y)) => x.eq_exact(y),
                        _ => false,
                    },
                };
                if same {
                    found = Some(i);
                    break;
                }
            }
            match found {
                Some(i) => {
                    if merged[i].node.is_none() && ev.node.is_some() {
                        merged[i].node = ev.node;
                        merged[i].new_pt = None;
                    }
                    if let Some(c) = ev.crossed {
                        merged[i].crossed.push((c, ev.crossed_first_id));
                    }
                }
                None => {
                    let mut m = Merged { node: ev.node, new_pt: ev.new_pt, crossed: Vec::new() };
                    if let Some(c) = ev.crossed {
                        m.crossed.push((c, ev.crossed_first_id));
                    }
                    merged.push(m);
                }
            }
        }

        // Create new nodes in order along the segment.
        let mut chain: Vec<usize> = vec![p_node];
        let mut atomic_splits: Vec<(usize, usize)> = Vec::new(); // (atomic, node)
        for m in merged {
            let node = match m.node {
                Some(n) => n,
                None => {
                    let pt = m.new_pt.expect("event without node or point");
                    let idx = arr.nodes.len();
                    let intersected = match m.crossed.first() {
                        Some(&(_, first_id)) => (first_id as i32, id as i32),
                        None => (-1, -1),
                    };
                    arr.nodes.push(Node { pt, orig: Vec::new(), intersected });
                    arr.grid_insert_node(idx);
                    idx
                }
            };
            for (c, _) in &m.crossed {
                atomic_splits.push((*c, node));
            }
            if chain.last() != Some(&node) {
                chain.push(node);
            }
        }
        chain.push(q_node);
        atomic_splits.extend(endpoint_splits);

        // Split crossed existing atomics. Group split nodes per atomic,
        // ordered along the atomic's direction.
        let mut by_atomic: HashMap<usize, Vec<usize>> = HashMap::new();
        for (eidx, node) in atomic_splits {
            by_atomic.entry(eidx).or_default().push(node);
        }
        for (eidx, mut mids) in by_atomic {
            if arr.atomics[eidx].deleted {
                continue;
            }
            let (ea, eb) = (arr.atomics[eidx].a, arr.atomics[eidx].b);
            let pa = arr.nodes[ea].pt.clone();
            let pb = arr.nodes[eb].pt.clone();
            mids.retain(|&n| n != ea && n != eb);
            mids.sort_by(|&x, &y| {
                let tx = param_along(&pa, &pb, &arr.nodes[x].pt);
                let ty = param_along(&pa, &pb, &arr.nodes[y].pt);
                tx.cmp(&ty)
            });
            mids.dedup();
            arr.split_atomic(eidx, &mids);
        }

        // Add the segment as a chain of atomic edges, merging into
        // existing atomics where the segment overlaps them.
        let mut chain_edges = Vec::new();
        for w in chain.windows(2) {
            let (u, v) = (w[0], w[1]);
            if u == v {
                continue;
            }
            let key = (u.min(v), u.max(v));
            if let Some(&eidx) = arr.atomic_index.get(&key) {
                let e = &mut arr.atomics[eidx];
                if !e.ids.contains(&id) {
                    e.ids.push(id);
                }
                if face_traversal {
                    e.boundary += 1;
                    e.winding += if e.a == u { 1 } else { -1 };
                }
                chain_edges.push(eidx);
            } else {
                let (boundary, winding) = if face_traversal { (1, 1) } else { (0, 0) };
                let eidx = arr.add_atomic(u, v, vec![id], boundary, winding);
                chain_edges.push(eidx);
            }
        }
        Some(chain_edges)
    }

    /* ------------------------------------------------------------------ */
    /* Delaunay triangulation of the node set (Bowyer-Watson).             */
    /* ------------------------------------------------------------------ */

    fn circumcircle_f64(a: &Pt, b: &Pt, c: &Pt) -> (f64, f64, f64) {
        let d = 2.0 * (a.fx * (b.fy - c.fy) + b.fx * (c.fy - a.fy) + c.fx * (a.fy - b.fy));
        if d == 0.0 || !d.is_finite() {
            return (0.0, 0.0, f64::INFINITY);
        }
        let a2 = a.fx * a.fx + a.fy * a.fy;
        let b2 = b.fx * b.fx + b.fy * b.fy;
        let c2 = c.fx * c.fx + c.fy * c.fy;
        let ux = (a2 * (b.fy - c.fy) + b2 * (c.fy - a.fy) + c2 * (a.fy - b.fy)) / d;
        let uy = (a2 * (c.fx - b.fx) + b2 * (a.fx - c.fx) + c2 * (b.fx - a.fx)) / d;
        let r2 = (a.fx - ux) * (a.fx - ux) + (a.fy - uy) * (a.fy - uy);
        (ux, uy, r2)
    }

    /// Triangulate all points; returns counter-clockwise triangles.
    /// Empty when there are fewer than three points or all are collinear.
    fn triangulate(pts: &[Pt]) -> Vec<[usize; 3]> {
        let n = pts.len();
        if n < 3 {
            return Vec::new();
        }
        // Collinearity check against the first two distinct points.
        let mut second: Option<usize> = None;
        for i in 1..n {
            if !pts[i].eq_exact(&pts[0]) {
                second = Some(i);
                break;
            }
        }
        let second = match second {
            Some(s) => s,
            None => return Vec::new(),
        };
        if (0..n).all(|i| orient_sign(&pts[0], &pts[second], &pts[i]) == 0) {
            return Vec::new();
        }

        let (mut minx, mut miny) = (f64::INFINITY, f64::INFINITY);
        let (mut maxx, mut maxy) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in pts {
            minx = minx.min(p.fx);
            miny = miny.min(p.fy);
            maxx = maxx.max(p.fx);
            maxy = maxy.max(p.fy);
        }
        let cx = (minx + maxx) / 2.0;
        let cy = (miny + maxy) / 2.0;
        let r = ((maxx - minx).max(maxy - miny) * 100.0).max(1.0);
        let mut all: Vec<Pt> = pts.to_vec();
        all.push(Pt::from_f64(cx - 20.0 * r, cy - r));
        all.push(Pt::from_f64(cx + 20.0 * r, cy - r));
        all.push(Pt::from_f64(cx, cy + 20.0 * r));
        // Super-triangle is counter-clockwise: (n, n+1, n+2).

        struct Tri {
            v: [usize; 3],
            center: (f64, f64),
            r2: f64,
            alive: bool,
        }
        let make_tri = |all: &[Pt], v: [usize; 3]| -> Tri {
            let (ux, uy, r2) = circumcircle_f64(&all[v[0]], &all[v[1]], &all[v[2]]);
            Tri { v, center: (ux, uy), r2, alive: true }
        };
        let mut tris: Vec<Tri> = vec![make_tri(&all, [n, n + 1, n + 2])];

        for pi in 0..n {
            // Compact dead cavity triangles regularly so the cavity scan
            // below stays proportional to the live triangulation size
            // rather than to every triangle ever created.
            if pi % 256 == 255 {
                tris.retain(|t| t.alive);
            }
            let p = &all[pi];
            // Find the cavity: triangles whose circumcircle contains p.
            let mut cavity: Vec<usize> = Vec::new();
            for (ti, tri) in tris.iter().enumerate() {
                if !tri.alive {
                    continue;
                }
                let inside = if tri.r2.is_finite() {
                    let dx = p.fx - tri.center.0;
                    let dy = p.fy - tri.center.1;
                    let d2 = dx * dx + dy * dy;
                    if d2 < tri.r2 * (1.0 - 1e-12) {
                        true
                    } else if d2 > tri.r2 * (1.0 + 1e-12) {
                        false
                    } else {
                        incircle_sign(&all[tri.v[0]], &all[tri.v[1]], &all[tri.v[2]], p) > 0
                    }
                } else {
                    incircle_sign(&all[tri.v[0]], &all[tri.v[1]], &all[tri.v[2]], p) > 0
                };
                if inside {
                    cavity.push(ti);
                }
            }
            if cavity.is_empty() {
                continue;
            }
            // Boundary edges of the cavity, directed counter-clockwise
            // around it (as they appear in their triangle).
            let mut edge_count: HashMap<(usize, usize), (usize, usize, usize)> = HashMap::new();
            for &ti in &cavity {
                let v = tris[ti].v;
                for k in 0..3 {
                    let (a, b) = (v[k], v[(k + 1) % 3]);
                    let key = (a.min(b), a.max(b));
                    let entry = edge_count.entry(key).or_insert((0, a, b));
                    entry.0 += 1;
                }
                tris[ti].alive = false;
            }
            let mut boundary: Vec<(usize, usize)> = edge_count
                .values()
                .filter(|&&(count, _, _)| count == 1)
                .map(|&(_, a, b)| (a, b))
                .collect();
            boundary.sort();
            for (a, b) in boundary {
                if orient_sign(&all[a], &all[b], p) > 0 {
                    tris.push(make_tri(&all, [a, b, pi]));
                }
            }
        }

        tris.iter()
            .filter(|t| t.alive && t.v.iter().all(|&v| v < n))
            .map(|t| t.v)
            .collect()
    }

    /* ------------------------------------------------------------------ */
    /* Doubly-connected edge list over the triangulation.                  */
    /* ------------------------------------------------------------------ */

    const NONE: usize = usize::MAX;

    #[derive(Clone)]
    struct He {
        vert: usize,
        twin: usize,
        next: usize,
        prev: usize,
        face: usize,
        edge: usize,
    }

    struct DEdge {
        he: [usize; 2],
        ids: Vec<u32>,
        boundary: i32,
        winding: i32, // relative to he[0] direction
        constrained: bool,
        deleted: bool,
    }

    struct DFace {
        he: Option<usize>,
        ids: Vec<u32>,
        hole: bool,
        deleted: bool,
    }

    struct Dcel {
        pts: Vec<Pt>,
        hes: Vec<He>,
        edges: Vec<DEdge>,
        faces: Vec<DFace>,
        outer: usize,
        edge_index: HashMap<(usize, usize), usize>,
        node_he: Vec<Option<usize>>,
        // Half-edges that have ever originated at each vertex (entries
        // may go stale after flips/dissolves and are filtered by the
        // current `vert`/deleted state). Keeps vertex-local searches
        // proportional to the vertex degree instead of all half-edges.
        node_hes: Vec<Vec<usize>>,
        // Whether each vertex is an original input vertex (as opposed
        // to a segment-intersection vertex); used by the cocircular
        // tie-break in `lawson`.
        orig: Vec<bool>,
    }

    impl Dcel {
        fn build(pts: Vec<Pt>, tris: &[[usize; 3]], orig: Vec<bool>) -> Dcel {
            let n = pts.len();
            let mut dcel = Dcel {
                pts,
                hes: Vec::new(),
                edges: Vec::new(),
                faces: Vec::new(),
                outer: 0,
                edge_index: HashMap::new(),
                node_he: vec![None; n],
                node_hes: vec![Vec::new(); n],
                orig,
            };
            // Outer face first so its index is stable.
            dcel.faces.push(DFace { he: None, ids: Vec::new(), hole: false, deleted: false });
            dcel.outer = 0;
            for tri in tris {
                let face = dcel.faces.len();
                dcel.faces.push(DFace { he: None, ids: Vec::new(), hole: false, deleted: false });
                let mut he_ids = [0usize; 3];
                for k in 0..3 {
                    let a = tri[k];
                    let b = tri[(k + 1) % 3];
                    let he = dcel.hes.len();
                    he_ids[k] = he;
                    let key = (a.min(b), a.max(b));
                    let edge = match dcel.edge_index.get(&key) {
                        Some(&e) => e,
                        None => {
                            let e = dcel.edges.len();
                            dcel.edges.push(DEdge {
                                he: [NONE, NONE],
                                ids: Vec::new(),
                                boundary: 0,
                                winding: 0,
                                constrained: false,
                                deleted: false,
                            });
                            dcel.edge_index.insert(key, e);
                            e
                        }
                    };
                    dcel.hes.push(He {
                        vert: a,
                        twin: NONE,
                        next: NONE,
                        prev: NONE,
                        face,
                        edge,
                    });
                    if dcel.edges[edge].he[0] == NONE {
                        dcel.edges[edge].he[0] = he;
                    } else {
                        dcel.edges[edge].he[1] = he;
                        let other = dcel.edges[edge].he[0];
                        dcel.hes[he].twin = other;
                        dcel.hes[other].twin = he;
                    }
                    dcel.node_hes[a].push(he);
                    if dcel.node_he[a].is_none() {
                        dcel.node_he[a] = Some(he);
                    }
                }
                for k in 0..3 {
                    dcel.hes[he_ids[k]].next = he_ids[(k + 1) % 3];
                    dcel.hes[he_ids[k]].prev = he_ids[(k + 2) % 3];
                }
                dcel.faces[face].he = Some(he_ids[0]);
            }
            // Boundary half-edges get twins on the outer face.
            let mut boundary: Vec<usize> = Vec::new();
            for (i, he) in dcel.hes.iter().enumerate() {
                if he.twin == NONE {
                    boundary.push(i);
                }
            }
            // Map: vertex -> boundary half-edge ending at that vertex.
            let mut ending_at: HashMap<usize, usize> = HashMap::new();
            for &h in &boundary {
                let end = dcel.hes[dcel.hes[h].next].vert;
                ending_at.insert(end, h);
            }
            let mut twin_of: HashMap<usize, usize> = HashMap::new();
            for &h in &boundary {
                let end = dcel.hes[dcel.hes[h].next].vert;
                let edge = dcel.hes[h].edge;
                let twin = dcel.hes.len();
                dcel.hes.push(He {
                    vert: end,
                    twin: h,
                    next: NONE,
                    prev: NONE,
                    face: dcel.outer,
                    edge,
                });
                dcel.hes[h].twin = twin;
                dcel.edges[edge].he[1] = twin;
                twin_of.insert(h, twin);
                dcel.node_hes[end].push(twin);
                if dcel.node_he[end].is_none() {
                    dcel.node_he[end] = Some(twin);
                }
            }
            for &h in &boundary {
                let twin = twin_of[&h];
                // Outer loop: twin (end -> start) is followed by the twin of
                // the boundary half-edge that ends at `start`.
                let start = dcel.hes[h].vert;
                if let Some(&prev_boundary) = ending_at.get(&start) {
                    let next_twin = twin_of[&prev_boundary];
                    dcel.hes[twin].next = next_twin;
                    dcel.hes[next_twin].prev = twin;
                }
            }
            if let Some(&first) = boundary.first() {
                dcel.faces[dcel.outer].he = Some(twin_of[&first]);
            }
            dcel
        }

        fn edge_between(&self, a: usize, b: usize) -> Option<usize> {
            self.edge_index.get(&(a.min(b), a.max(b))).copied()
        }

        fn he_end(&self, he: usize) -> usize {
            self.hes[self.hes[he].next].vert
        }

        fn outgoing(&mut self, v: usize) -> Option<usize> {
            if let Some(he) = self.node_he[v] {
                if he != NONE && !self.edges[self.hes[he].edge].deleted && self.hes[he].vert == v {
                    return Some(he);
                }
            }
            // Search this vertex's own half-edges for a live one.
            for i in 0..self.node_hes[v].len() {
                let he = self.node_hes[v][i];
                if self.hes[he].vert == v && !self.edges[self.hes[he].edge].deleted {
                    self.node_he[v] = Some(he);
                    return Some(he);
                }
            }
            self.node_he[v] = None;
            None
        }

        /// Flip an interior edge. Returns false when the quad is not
        /// strictly convex or the edge is on the boundary.
        fn flip(&mut self, e: usize) -> bool {
            let h = self.edges[e].he[0];
            let t = self.edges[e].he[1];
            if h == NONE || t == NONE {
                return false;
            }
            let f_left = self.hes[h].face;
            let f_right = self.hes[t].face;
            if f_left == self.outer || f_right == self.outer {
                return false;
            }
            let a = self.hes[h].vert;
            let b = self.hes[t].vert;
            let h1 = self.hes[h].next; // b -> c
            let h2 = self.hes[h1].next; // c -> a
            let c = self.hes[h2].vert;
            let t1 = self.hes[t].next; // a -> d
            let t2 = self.hes[t1].next; // d -> b
            let d = self.hes[t2].vert;
            if c == d {
                return false;
            }
            // Convexity: a and b on opposite sides of c-d.
            let o1 = orient_sign(&self.pts[c], &self.pts[d], &self.pts[a]);
            let o2 = orient_sign(&self.pts[c], &self.pts[d], &self.pts[b]);
            if o1 * o2 >= 0 {
                return false;
            }
            // New triangles: (d, c, a) using h as d->c, and (c, d, b)
            // using t as c->d. (Orientation follows from convexity and
            // the original counter-clockwise triangles.)
            self.edge_index.remove(&(a.min(b), a.max(b)));
            self.edge_index.insert((c.min(d), c.max(d)), e);
            // h: d -> c, face f_left; loop h -> h2 -> t1 -> h
            self.hes[h].vert = d;
            self.hes[h].next = h2;
            self.hes[h].prev = t1;
            self.hes[h].face = f_left;
            self.hes[h2].next = t1;
            self.hes[h2].prev = h;
            self.hes[h2].face = f_left;
            self.hes[t1].next = h;
            self.hes[t1].prev = h2;
            self.hes[t1].face = f_left;
            // t: c -> d, face f_right; loop t -> t2 -> h1 -> t
            self.hes[t].vert = c;
            self.hes[t].next = t2;
            self.hes[t].prev = h1;
            self.hes[t].face = f_right;
            self.hes[t2].next = h1;
            self.hes[t2].prev = t;
            self.hes[t2].face = f_right;
            self.hes[h1].next = t;
            self.hes[h1].prev = t2;
            self.hes[h1].face = f_right;
            self.faces[f_left].he = Some(h);
            self.faces[f_right].he = Some(t);
            self.node_he[a] = Some(t1);
            self.node_he[b] = Some(h1);
            self.node_he[c] = Some(t);
            self.node_he[d] = Some(h);
            // h now originates at d and t at c.
            self.node_hes[d].push(h);
            self.node_hes[c].push(t);
            true
        }

        /// Whether edge `e` properly crosses segment `a`-`b`.
        fn edge_crosses_segment(&self, a: usize, b: usize, e: usize) -> bool {
            let u = self.hes[self.edges[e].he[0]].vert;
            let v = self.hes[self.edges[e].he[1]].vert;
            let o1 = orient_sign(&self.pts[a], &self.pts[b], &self.pts[u]);
            let o2 = orient_sign(&self.pts[a], &self.pts[b], &self.pts[v]);
            let o3 = orient_sign(&self.pts[u], &self.pts[v], &self.pts[a]);
            let o4 = orient_sign(&self.pts[u], &self.pts[v], &self.pts[b]);
            o1 * o2 < 0 && o3 * o4 < 0
        }

        /// Insert constraint edge (a, b) by flipping crossed edges.
        /// The edge must not already exist.
        fn insert_constraint(&mut self, a: usize, b: usize) -> Option<usize> {
            if let Some(e) = self.edge_between(a, b) {
                return Some(e);
            }
            // Locate a triangle incident to `a` whose wedge contains b.
            let start_he = self.outgoing(a)?;
            let mut sector_face: Option<usize> = None;
            let mut he = start_he;
            // Step bound: the search walks the fan around `a`, so it can
            // legitimately visit each half-edge at most once. The bound
            // turns any corrupted-fan cycle into a clean failure instead
            // of a hang.
            let mut steps = 0usize;
            loop {
                steps += 1;
                if steps > self.hes.len() + 1 {
                    break;
                }
                let face = self.hes[he].face;
                if face != self.outer {
                    let x = self.he_end(he);
                    let tri = [
                        self.hes[he].vert,
                        x,
                        self.hes[self.hes[self.hes[he].next].next].vert,
                    ];
                    if tri.contains(&b) {
                        // Edge a-b is a side of this triangle but was not
                        // found in the index; should not happen.
                        return self.edge_between(a, b);
                    }
                    let o1 = orient_sign(&self.pts[a], &self.pts[x], &self.pts[b]);
                    let o2 = orient_sign(&self.pts[a], &self.pts[b], &self.pts[tri[2]]);
                    if o1 >= 0 && o2 >= 0 {
                        sector_face = Some(face);
                        break;
                    }
                }
                // Next outgoing half-edge around a (counter-clockwise).
                let prev = self.hes[he].prev;
                if prev == NONE {
                    break;
                }
                he = self.hes[prev].twin;
                if he == start_he || he == NONE {
                    break;
                }
            }
            let mut face = sector_face?;
            // Walk from a to b collecting crossed edges. A straight
            // segment enters each triangle at most once, so the number
            // of faces is a hard bound on legitimate steps.
            let mut crossed: Vec<usize> = Vec::new();
            let mut entry_edge = NONE;
            let mut walk_steps = 0usize;
            loop {
                walk_steps += 1;
                if walk_steps > self.faces.len() + 1 {
                    break;
                }
                let fhe = self.faces[face].he?;
                let mut verts = Vec::new();
                let mut cur = fhe;
                loop {
                    verts.push(self.hes[cur].vert);
                    cur = self.hes[cur].next;
                    if cur == fhe || cur == NONE || verts.len() > self.hes.len() {
                        break;
                    }
                }
                if verts.contains(&b) {
                    break;
                }
                let mut advanced = false;
                let mut cur = fhe;
                let mut edge_steps = 0usize;
                loop {
                    edge_steps += 1;
                    if edge_steps > self.hes.len() + 1 {
                        break;
                    }
                    let e = self.hes[cur].edge;
                    if e != entry_edge && self.edge_crosses_segment(a, b, e) {
                        crossed.push(e);
                        entry_edge = e;
                        face = self.hes[self.hes[cur].twin].face;
                        advanced = true;
                        break;
                    }
                    cur = self.hes[cur].next;
                    if cur == fhe || cur == NONE {
                        break;
                    }
                }
                if !advanced || face == self.outer {
                    break;
                }
            }
            // Flip crossed edges until the constraint appears, in
            // rounds: a crossed edge whose quad is not yet convex is
            // retried in the next round, after other flips have changed
            // its quad. A round with no successful flip means the
            // remaining crossed edges can never become flippable (the
            // triangulation state is unchanged), so stop instead of
            // re-queueing them until a large guard expires.
            let mut queue: VecDeque<usize> = crossed.into_iter().collect();
            let mut guard = 0usize;
            'rounds: while !queue.is_empty() {
                if let Some(found) = self.edge_between(a, b) {
                    return Some(found);
                }
                let round_len = queue.len();
                let mut flipped = false;
                for _ in 0..round_len {
                    guard += 1;
                    if guard > 100000 {
                        break 'rounds;
                    }
                    let e = queue.pop_front().expect("round length checked");
                    if self.edges[e].deleted || self.edges[e].constrained {
                        continue;
                    }
                    if !self.edge_crosses_segment(a, b, e) {
                        continue; // No longer crossed.
                    }
                    if self.flip(e) {
                        flipped = true;
                        if let Some(found) = self.edge_between(a, b) {
                            return Some(found);
                        }
                        // The new diagonal may still cross the segment.
                        if self.edge_crosses_segment(a, b, e) {
                            queue.push_back(e);
                        }
                    } else {
                        queue.push_back(e);
                    }
                }
                if !flipped {
                    break;
                }
            }
            self.edge_between(a, b)
        }

        /// Lawson flips for non-constraint edges, restoring the
        /// Delaunay condition subject to the vertex-kind preference
        /// below (which mirrors the original's insertion order and can
        /// override the incircle test; see the flip criterion).
        fn lawson(&mut self) {
            let mut queue: VecDeque<usize> = (0..self.edges.len()).collect();
            let mut in_queue = vec![true; self.edges.len()];
            let mut guard = 0usize;
            while let Some(e) = queue.pop_front() {
                if e < in_queue.len() {
                    in_queue[e] = false;
                }
                guard += 1;
                if guard > 4_000_000 {
                    break;
                }
                if self.edges[e].deleted || self.edges[e].constrained {
                    continue;
                }
                let h = self.edges[e].he[0];
                let t = self.edges[e].he[1];
                if h == NONE || t == NONE {
                    continue;
                }
                if self.hes[h].face == self.outer || self.hes[t].face == self.outer {
                    continue;
                }
                let a = self.hes[h].vert;
                let b = self.hes[t].vert;
                let c = self.hes[self.hes[self.hes[h].next].next].vert;
                let d = self.hes[self.hes[self.hes[t].next].next].vert;
                if c == d {
                    continue;
                }
                let inc = incircle_sign(&self.pts[a], &self.pts[b], &self.pts[c], &self.pts[d]);
                // Flip criterion: vertex-kind rank first, incircle
                // second.
                //
                // The original does not triangulate all vertices at
                // once: it Delaunay-triangulates the input vertices
                // first (`initial_triangulation`), then inserts
                // constraint edges one by one, creating intersection
                // vertices on crossed edges and re-triangulating only
                // the pseudo-polygon cavity each insertion opens
                // (`re_delaunay_triangulate`). Diagonals incident to
                // original vertices are therefore established first
                // (splitting a triangle by an intersection point on
                // one edge creates a spoke from the opposite,
                // usually original, vertex), and a diagonal between
                // two intersection vertices only appears when a
                // cavity re-triangulation creates it. Edges outside
                // the cavity are never rechecked, so the result is
                // not always the true constrained Delaunay
                // triangulation: e.g. in twoface2 the overlap
                // pentagon 9-6-7-8-5 (5 original, the rest
                // intersection vertices) is fanned from the original
                // vertex 5 upstream, even though the fan from the
                // intersection vertex 8 is the Delaunay one (8 lies
                // inside the circumcircles of both (5,9,6) and
                // (5,6,7); the quadruples are not cocircular).
                //
                // This subject instead triangulates original and
                // intersection vertices together (Bowyer-Watson), so
                // it starts from the true Delaunay triangulation and
                // must actively restore the original's preference.
                // The preference is specifically against diagonals
                // between two intersection vertices: those are the
                // ones the original creates last, if at all, while
                // original-original diagonals (initial triangulation)
                // and original-intersection spokes (created when an
                // intersection point splits a triangle) are both
                // established early. So an
                // intersection-intersection diagonal carries a
                // penalty: a flip that removes the penalty is always
                // taken, and a flip that introduces it never is.
                // Between diagonals of equal penalty the usual
                // incircle test decides; cocircular quads then prefer
                // the lower kind rank (original-original over
                // original-intersection over
                // intersection-intersection) and then the
                // negative-slope diagonal over a horizontal /
                // vertical one over a positive-slope one (e.g. the
                // overlap-faces square
                // (0.5,0.5)-(1,0.5)-(1,1)-(0.5,1), whose
                // original-original diagonal is the positive-slope
                // one and wins on penalty before slope is consulted).
                //
                // Termination: the lexicographic potential
                // (number of penalized diagonals, negated Lawson
                // angle vector, sum of kind ranks, sum of slope
                // ranks) strictly decreases with every flip -- a
                // penalty flip lowers the first component, an
                // equal-penalty incircle flip keeps it and improves
                // the angle vector, and an equal-penalty cocircular
                // flip keeps both and lowers the kind-rank sum or,
                // at equal kind rank, the slope-rank sum -- so flips
                // cannot cycle and the hang this subject previously
                // had cannot return through this criterion. (The
                // guard below remains as a backstop.)
                let kind_rank = |u: usize, v: usize| -> i32 {
                    match (self.orig[u], self.orig[v]) {
                        (true, true) => 0,
                        (false, false) => 2,
                        _ => 1,
                    }
                };
                let rank_cur = kind_rank(a, b);
                let rank_new = kind_rank(c, d);
                let penalty_cur = i32::from(rank_cur == 2);
                let penalty_new = i32::from(rank_new == 2);
                let should_flip = if penalty_new < penalty_cur {
                    true
                } else if penalty_new > penalty_cur {
                    false
                } else if inc > 0 {
                    true
                } else if inc == 0 {
                    let cmp_sign = |ord: std::cmp::Ordering| -> i32 {
                        match ord {
                            std::cmp::Ordering::Less => -1,
                            std::cmp::Ordering::Equal => 0,
                            std::cmp::Ordering::Greater => 1,
                        }
                    };
                    let slope_rank = |u: usize, v: usize| -> i32 {
                        let dx = cmp_sign(self.pts[v].x.cmp(&self.pts[u].x));
                        let dy = cmp_sign(self.pts[v].y.cmp(&self.pts[u].y));
                        match dx * dy {
                            s if s < 0 => 0,
                            0 => 1,
                            _ => 2,
                        }
                    };
                    (rank_new, slope_rank(c, d)) < (rank_cur, slope_rank(a, b))
                } else {
                    false
                };
                if should_flip {
                    // Collect neighboring edges before flipping.
                    let neighbors = [
                        self.hes[self.hes[h].next].edge,
                        self.hes[self.hes[self.hes[h].next].next].edge,
                        self.hes[self.hes[t].next].edge,
                        self.hes[self.hes[self.hes[t].next].next].edge,
                    ];
                    if self.flip(e) {
                        for ne in neighbors {
                            if ne >= in_queue.len() {
                                in_queue.resize(ne + 1, false);
                            }
                            if !in_queue[ne] {
                                in_queue[ne] = true;
                                queue.push_back(ne);
                            }
                        }
                    }
                }
            }
        }
    }

    impl Dcel {
        fn vert_touches_face(&mut self, v: usize, face: usize) -> bool {
            // Vertex-local search via the adjacency list; scanning all
            // half-edges here made valid-bmesh dissolving quadratic in
            // the triangulation size.
            self.node_hes[v].iter().any(|&he| {
                self.hes[he].vert == v
                    && self.hes[he].face == face
                    && !self.edges[self.hes[he].edge].deleted
            })
        }

        /// Dissolve an edge, merging the faces on either side. Mirrors the
        /// original splice semantics, including bridge edges whose two
        /// sides belong to the same face.
        fn dissolve(&mut self, e: usize) {
            if self.edges[e].deleted {
                return;
            }
            let mut h = self.edges[e].he[0];
            let mut t = self.edges[e].he[1];
            if h == NONE || t == NONE {
                self.edges[e].deleted = true;
                return;
            }
            if self.hes[t].face == self.outer {
                std::mem::swap(&mut h, &mut t);
            }
            let v1 = self.hes[h].vert;
            let v2 = self.hes[t].vert;
            let v1_isolated = self.hes[t].next == h;
            let v2_isolated = self.hes[h].next == t;
            // Keep face representative half-edges pointing at live edges.
            if self.faces[self.outer].he == Some(h) || self.faces[self.outer].he == Some(t) {
                let nn = self.hes[self.hes[h].next].next;
                self.faces[self.outer].he = if nn == h { None } else { Some(nn) };
            } else {
                let fh = self.hes[h].face;
                if self.faces[fh].he == Some(h) {
                    self.faces[fh].he =
                        Some(if v2_isolated { self.hes[h].prev } else { self.hes[h].next });
                }
                let ft = self.hes[t].face;
                if self.faces[ft].he == Some(t) {
                    self.faces[ft].he =
                        Some(if v1_isolated { self.hes[t].prev } else { self.hes[t].next });
                }
            }
            let f = self.hes[h].next;
            let hh = self.hes[h].prev;
            let i = self.hes[t].next;
            let j = self.hes[t].prev;
            if !v1_isolated {
                self.hes[hh].next = i;
                self.hes[i].prev = hh;
            }
            if !v2_isolated {
                self.hes[j].next = f;
                self.hes[f].prev = j;
            }
            let aface = self.hes[h].face;
            let bface = self.hes[t].face;
            if !v1_isolated && !v2_isolated && aface != bface {
                // Relabel the merged loop portion that came from bface.
                let mut cur = i;
                let mut guard = 0usize;
                while cur != f && cur != NONE && guard <= self.hes.len() {
                    self.hes[cur].face = aface;
                    cur = self.hes[cur].next;
                    guard += 1;
                }
                self.faces[bface].deleted = true;
                if self.outer == bface {
                    self.outer = aface;
                }
            } else if v1_isolated && v2_isolated {
                if aface == self.outer {
                    if self.faces[self.outer].he == Some(h)
                        || self.faces[self.outer].he == Some(t)
                    {
                        self.faces[self.outer].he = None;
                    }
                } else {
                    self.faces[aface].deleted = true;
                }
            }
            self.edges[e].deleted = true;
            self.hes[h].next = NONE;
            self.hes[h].prev = NONE;
            self.hes[t].next = NONE;
            self.hes[t].prev = NONE;
            let key = (v1.min(v2), v1.max(v2));
            if self.edge_index.get(&key) == Some(&e) {
                self.edge_index.remove(&key);
            }
            if self.node_he[v1] == Some(h) || self.node_he[v1] == Some(t) {
                self.node_he[v1] = None;
            }
            if self.node_he[v2] == Some(h) || self.node_he[v2] == Some(t) {
                self.node_he[v2] = None;
            }
        }

        fn face_loop(&self, face: usize) -> Vec<usize> {
            let mut out = Vec::new();
            let start = match self.faces[face].he {
                Some(he) => he,
                None => return out,
            };
            let mut cur = start;
            loop {
                if cur == NONE || self.edges[self.hes[cur].edge].deleted {
                    break;
                }
                out.push(cur);
                cur = self.hes[cur].next;
                if cur == start || out.len() > self.hes.len() {
                    break;
                }
            }
            out
        }
    }

    /* ------------------------------------------------------------------ */
    /* Hole detection (even-odd and non-zero winding).                     */
    /* ------------------------------------------------------------------ */

    fn detect_holes(dcel: &mut Dcel, nonzero: bool) {
        // Regions: connected components of faces across non-constraint
        // edges. The outer face is its own region with index -2 in the
        // original; here regions are numbered from 0 and the outer face
        // is tracked separately.
        let nf = dcel.faces.len();
        let mut region: Vec<i64> = vec![-1; nf];
        region[dcel.outer] = -2;
        let mut boundary_seeds: Vec<(usize, i64)> = Vec::new();
        let mut cur_region: i64 = -1;
        for f_init in 0..nf {
            if f_init == dcel.outer
                || dcel.faces[f_init].deleted
                || dcel.faces[f_init].he.is_none()
                || region[f_init] != -1
            {
                continue;
            }
            cur_region += 1;
            let r = cur_region as usize;
            region[f_init] = cur_region;
            let mut stack = vec![f_init];
            // Even-odd seed state.
            let mut outer_parity: i64 = -1;
            // Non-zero seed state.
            let mut found_constrained_outer = false;
            let mut found_any_outer = false;
            let mut outer_winding: i64 = 0;
            while let Some(f) = stack.pop() {
                for he in dcel.face_loop(f) {
                    let e = dcel.hes[he].edge;
                    if dcel.edges[e].deleted {
                        continue;
                    }
                    let twin = dcel.hes[he].twin;
                    if twin == NONE {
                        continue;
                    }
                    let neighbor = dcel.hes[twin].face;
                    let constrained = dcel.edges[e].constrained;
                    if neighbor == dcel.outer {
                        if nonzero {
                            if constrained && !found_constrained_outer {
                                found_constrained_outer = true;
                                found_any_outer = true;
                                let winding = dcel.edges[e].winding as i64;
                                // Crossing into this region from outside.
                                // he is on the region side; if he is he[0],
                                // the region is on the left of the stored
                                // direction and gains +winding.
                                outer_winding = if dcel.edges[e].he[0] == he {
                                    winding
                                } else {
                                    -winding
                                };
                            } else if !constrained {
                                found_any_outer = true;
                            }
                        } else {
                            let flip = (dcel.edges[e].boundary & 1) as i64;
                            if outer_parity == -1 {
                                outer_parity = flip;
                            } else if outer_parity != flip {
                                outer_parity = 1; // Filled wins on conflict.
                            }
                        }
                    } else if !constrained
                        && !dcel.faces[neighbor].deleted
                        && region[neighbor] == -1
                    {
                        region[neighbor] = cur_region;
                        stack.push(neighbor);
                    }
                }
            }
            if nonzero {
                if found_any_outer {
                    boundary_seeds.push((r, outer_winding));
                }
            } else if outer_parity != -1 {
                boundary_seeds.push((r, outer_parity));
            }
        }
        let num_regions = (cur_region + 1).max(0) as usize;
        if num_regions == 0 {
            return;
        }
        // Region adjacency through constraint edges; first edge wins.
        let mut pair_value: HashMap<(usize, usize), i64> = HashMap::new();
        for e in 0..dcel.edges.len() {
            if dcel.edges[e].deleted || !dcel.edges[e].constrained {
                continue;
            }
            let h0 = dcel.edges[e].he[0];
            let h1 = dcel.edges[e].he[1];
            if h0 == NONE || h1 == NONE {
                continue;
            }
            let r0 = region[dcel.hes[h0].face];
            let r1 = region[dcel.hes[h1].face];
            if r0 < 0 || r1 < 0 || r0 == r1 {
                continue;
            }
            let (r0, r1) = (r0 as usize, r1 as usize);
            if nonzero {
                let winding = dcel.edges[e].winding as i64;
                pair_value.entry((r0, r1)).or_insert(-winding);
                pair_value.entry((r1, r0)).or_insert(winding);
            } else {
                let flip = (dcel.edges[e].boundary & 1) as i64;
                pair_value.entry((r0, r1)).or_insert(flip);
                pair_value.entry((r1, r0)).or_insert(flip);
            }
        }
        const UNSET: i64 = i64::MIN;
        let mut value: Vec<i64> = vec![UNSET; num_regions];
        for (r, seed) in boundary_seeds {
            if value[r] == UNSET {
                value[r] = seed;
            }
        }
        let mut adjacency: Vec<Vec<(usize, i64)>> = vec![Vec::new(); num_regions];
        for ((src, dst), v) in pair_value {
            adjacency[src].push((dst, v));
        }
        let mut stack: Vec<usize> =
            (0..num_regions).filter(|&r| value[r] != UNSET).collect();
        while let Some(r) = stack.pop() {
            let cur = value[r];
            for &(dst, delta) in &adjacency[r] {
                if value[dst] == UNSET {
                    value[dst] = if nonzero { cur + delta } else { cur ^ delta };
                    stack.push(dst);
                }
            }
        }
        for f in 0..nf {
            let r = region[f];
            if r >= 0 {
                dcel.faces[f].hole = if nonzero {
                    value[r as usize] == UNSET || value[r as usize] == 0
                } else {
                    value[r as usize] != 1
                };
            }
        }
    }

    /* ------------------------------------------------------------------ */
    /* Main calculation.                                                   */
    /* ------------------------------------------------------------------ */

    struct FaceLabelInfo {
        // Last non-degenerate boundary segment of the face: start node,
        // target point and encoded edge id, used to find the flood start.
        start_node: usize,
        target: Pt,
        edge_id: u32,
        signed_area_sign: i32,
        id_range: (u32, u32),
    }

    pub fn delaunay_2d_calc(input: &Input, output_type: OutputType) -> Output {
        let nv = input.vert.len();
        let ne = input.edge.len();
        let maxflen = input.face.iter().map(|f| f.len()).max().unwrap_or(0);
        let face_edge_offset = maxflen.max(ne) as u32;
        if nv == 0 {
            return Output::empty(face_edge_offset);
        }

        // Merge exactly coincident input vertices. The representative is
        // the smallest input index; output order follows input order.
        let mut order: Vec<usize> = (0..nv).collect();
        order.sort_by(|&x, &y| {
            input.vert[x]
                .fx
                .partial_cmp(&input.vert[y].fx)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(
                    input.vert[x]
                        .fy
                        .partial_cmp(&input.vert[y].fy)
                        .unwrap_or(std::cmp::Ordering::Equal),
                )
                .then(x.cmp(&y))
        });
        let mut vert_to_node: Vec<usize> = vec![0; nv];
        let mut nodes: Vec<Node> = Vec::new();
        let mut node_of_rep: HashMap<usize, usize> = HashMap::new();
        // First pass in input order decides representatives.
        let mut rep_of: Vec<usize> = vec![0; nv];
        {
            let mut i = 0;
            while i < order.len() {
                let mut j = i + 1;
                // Group with identical f64 coordinates, then split by exact
                // equality within the group.
                while j < order.len()
                    && input.vert[order[j]].fx == input.vert[order[i]].fx
                    && input.vert[order[j]].fy == input.vert[order[i]].fy
                {
                    j += 1;
                }
                let mut reps: Vec<usize> = Vec::new();
                for k in i..j {
                    let idx = order[k];
                    let mut found: Option<usize> = None;
                    for &rep in &reps {
                        if input.vert[idx].eq_exact(&input.vert[rep]) {
                            found = Some(rep);
                            break;
                        }
                    }
                    match found {
                        Some(rep) => rep_of[idx] = rep.min(idx),
                        None => {
                            reps.push(idx);
                            rep_of[idx] = idx;
                        }
                    }
                }
                // Representatives must be the smallest index of each class;
                // the grouping above visits indices in sorted order, which
                // for equal coordinates is input order, so the first seen
                // is already the smallest.
                i = j;
            }
        }
        for i in 0..nv {
            let rep = rep_of[i];
            let node_idx = match node_of_rep.get(&rep) {
                Some(&idx) => idx,
                None => {
                    let idx = nodes.len();
                    nodes.push(Node {
                        pt: input.vert[rep].clone(),
                        orig: vec![rep as u32],
                        intersected: (-1, -1),
                    });
                    node_of_rep.insert(rep, idx);
                    idx
                }
            };
            vert_to_node[i] = node_idx;
            if i != rep {
                nodes[node_idx].orig.push(i as u32);
            }
        }

        let mut arr = Arrangement::new(nodes);

        // Loose edge constraints first.
        for (i, &(iv1, iv2)) in input.edge.iter().enumerate() {
            if iv1 < 0 || iv1 as usize >= nv || iv2 < 0 || iv2 as usize >= nv {
                continue;
            }
            let id = if input.needed_ids & (CDT_ORIG_EDGES | CDT_INTERSECTED_EDGES) != 0 {
                i as u32
            } else {
                0
            };
            add_segment(
                &mut arr,
                vert_to_node[iv1 as usize],
                vert_to_node[iv2 as usize],
                id,
                false,
                input.epsilon,
            );
        }

        // Face constraints.
        let mut face_labels: Vec<Option<FaceLabelInfo>> = Vec::new();
        let mut actual_nf = 0usize;
        for (f, face) in input.face.iter().enumerate() {
            if face.len() <= 2 {
                face_labels.push(None);
                continue;
            }
            let fedge_start = (f as u32 + 1) * face_edge_offset;
            let mut signed_area = Rat::zero();
            let mut last: Option<(usize, Pt, u32)> = None;
            for i in 0..face.len() {
                let iv1 = face[i];
                let iv2 = face[(i + 1) % face.len()];
                if iv1 < 0 || iv1 as usize >= nv || iv2 < 0 || iv2 as usize >= nv {
                    continue;
                }
                actual_nf += 1;
                let v1 = vert_to_node[iv1 as usize];
                let v2 = vert_to_node[iv2 as usize];
                let p1 = arr.nodes[v1].pt.clone();
                let p2 = arr.nodes[v2].pt.clone();
                signed_area = signed_area
                    .add(&p1.x.mul(&p2.y).sub(&p2.x.mul(&p1.y)));
                let face_edge_id = fedge_start + i as u32;
                if add_segment(&mut arr, v1, v2, face_edge_id, true, input.epsilon).is_some() {
                    last = Some((v1, p2, face_edge_id));
                }
            }
            face_labels.push(last.map(|(start_node, target, edge_id)| FaceLabelInfo {
                start_node,
                target,
                edge_id,
                signed_area_sign: signed_area.sign(),
                id_range: (fedge_start, fedge_start + face.len() as u32 - 1),
            }));
        }

        let mut output_type = output_type;
        if actual_nf == 0
            && output_type != CDT_FULL
            && output_type != CDT_INSIDE
            && output_type != CDT_CONSTRAINTS
        {
            output_type = CDT_INSIDE;
        }

        let pts: Vec<Pt> = arr.nodes.iter().map(|n| n.pt.clone()).collect();
        let tris = triangulate(&pts);

        let mut out = Output::empty(face_edge_offset);
        out.vert = pts.clone();
        if input.needed_ids & CDT_ORIG_VERTS != 0 {
            out.vert_orig = arr.nodes.iter().map(|n| n.orig.clone()).collect();
        }
        if input.needed_ids & CDT_INTERSECTED_EDGES != 0 {
            out.intersected_edges_orig = arr.nodes.iter().map(|n| n.intersected).collect();
        }

        if tris.is_empty() {
            // Degenerate point set: no faces. Constraint edges are kept;
            // for the full output also keep the chain of collinear points.
            let mut seen: HashMap<(usize, usize), usize> = HashMap::new();
            let mut edges: Vec<(usize, usize, Vec<u32>)> = Vec::new();
            for atomic in arr.atomics.iter().filter(|a| !a.deleted) {
                let key = (atomic.a.min(atomic.b), atomic.a.max(atomic.b));
                seen.insert(key, edges.len());
                edges.push((atomic.a, atomic.b, atomic.ids.clone()));
            }
            if output_type == CDT_FULL && pts.len() >= 2 {
                // Chain consecutive points along their line (or the single
                // edge for two points).
                let mut idx: Vec<usize> = (0..pts.len()).collect();
                idx.sort_by(|&x, &y| {
                    pts[x]
                        .fx
                        .partial_cmp(&pts[y].fx)
                        .unwrap_or(std::cmp::Ordering::Equal)
                        .then(
                            pts[x]
                                .fy
                                .partial_cmp(&pts[y].fy)
                                .unwrap_or(std::cmp::Ordering::Equal),
                        )
                });
                for w in idx.windows(2) {
                    let key = (w[0].min(w[1]), w[0].max(w[1]));
                    if !seen.contains_key(&key) {
                        seen.insert(key, edges.len());
                        edges.push((w[0], w[1], Vec::new()));
                    }
                }
            }
            out.edge = edges.iter().map(|&(a, b, _)| (a as i32, b as i32)).collect();
            if input.needed_ids & CDT_ORIG_EDGES != 0 {
                out.edge_orig = edges.into_iter().map(|(_, _, ids)| ids).collect();
            }
            return out;
        }

        let orig_flags: Vec<bool> =
            arr.nodes.iter().map(|n| !n.orig.is_empty()).collect();
        let mut dcel = Dcel::build(pts, &tris, orig_flags);

        // Mark / insert constraint edges.
        for atomic in arr.atomics.iter().filter(|a| !a.deleted) {
            if let Some(e) = dcel.insert_constraint(atomic.a, atomic.b) {
                let he0 = dcel.edges[e].he[0];
                let winding = if dcel.hes[he0].vert == atomic.a {
                    atomic.winding
                } else {
                    -atomic.winding
                };
                dcel.edges[e].constrained = true;
                dcel.edges[e].ids = atomic.ids.clone();
                dcel.edges[e].boundary = atomic.boundary;
                dcel.edges[e].winding = winding;
            }
        }
        dcel.lawson();

        // Propagate original face ids.
        let need_orig_face_ids =
            input.needed_ids & CDT_ORIG_FACES != 0 || output_type == CDT_CONSTRAINTS_VALID_BMESH;
        let skip_cw_ids = need_orig_face_ids
            && input.needed_ids & CDT_CW_ORIG_FACES == 0
            && output_type != CDT_CONSTRAINTS_VALID_BMESH
            && output_type != CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES
            && output_type != CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES_NONZERO;
        if need_orig_face_ids {
            for (f, label) in face_labels.iter().enumerate() {
                let label = match label {
                    Some(l) => l,
                    None => continue,
                };
                if skip_cw_ids && label.signed_area_sign < 0 {
                    continue;
                }
                // Find the half-edge of the first sub-segment of the last
                // boundary edge, directed along the boundary traversal.
                let start_he = match dcel.outgoing(label.start_node) {
                    Some(he) => he,
                    None => continue,
                };
                let mut flood_start: Option<usize> = None;
                let mut he = start_he;
                let mut fan_steps = 0usize;
                loop {
                    fan_steps += 1;
                    if fan_steps > dcel.hes.len() + 1 {
                        break;
                    }
                    let e = dcel.hes[he].edge;
                    if dcel.edges[e].ids.contains(&label.edge_id) {
                        let end = dcel.he_end(he);
                        let o = orient_sign(
                            &dcel.pts[label.start_node],
                            &dcel.pts[end],
                            &label.target,
                        );
                        let dot = (dcel.pts[end].fx - dcel.pts[label.start_node].fx)
                            * (label.target.fx - dcel.pts[label.start_node].fx)
                            + (dcel.pts[end].fy - dcel.pts[label.start_node].fy)
                                * (label.target.fy - dcel.pts[label.start_node].fy);
                        if o == 0 && dot > 0.0 {
                            flood_start = Some(dcel.hes[he].face);
                            break;
                        }
                    }
                    let prev = dcel.hes[he].prev;
                    if prev == NONE {
                        break;
                    }
                    he = dcel.hes[prev].twin;
                    if he == start_he || he == NONE {
                        break;
                    }
                }
                let start_face = match flood_start {
                    Some(f) => f,
                    None => continue,
                };
                let id = if input.needed_ids & CDT_ORIG_FACES != 0 { f as u32 } else { 0 };
                let mut visited = vec![false; dcel.faces.len()];
                let mut stack = vec![start_face];
                visited[start_face] = true;
                while let Some(face) = stack.pop() {
                    if !dcel.faces[face].ids.contains(&id) {
                        dcel.faces[face].ids.push(id);
                    }
                    for he in dcel.face_loop(face) {
                        let e = dcel.hes[he].edge;
                        let crosses_boundary = dcel.edges[e]
                            .ids
                            .iter()
                            .any(|&eid| eid >= label.id_range.0 && eid <= label.id_range.1);
                        if crosses_boundary {
                            continue;
                        }
                        let twin = dcel.hes[he].twin;
                        if twin == NONE {
                            continue;
                        }
                        let neighbor = dcel.hes[twin].face;
                        if !visited[neighbor] {
                            visited[neighbor] = true;
                            stack.push(neighbor);
                        }
                    }
                }
            }
        }

        // Hole detection where the output type needs it.
        let evenodd = output_type == CDT_INSIDE_WITH_HOLES
            || output_type == CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES;
        let nonzero = output_type == CDT_INSIDE_WITH_HOLES_NONZERO
            || output_type == CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES_NONZERO;
        if evenodd {
            detect_holes(&mut dcel, false);
        } else if nonzero {
            detect_holes(&mut dcel, true);
        }

        // Faces reachable from the outer face without crossing a
        // constraint edge form the outer region.
        let outer_region: Vec<bool> = {
            let mut visited = vec![false; dcel.faces.len()];
            visited[dcel.outer] = true;
            let mut stack = vec![dcel.outer];
            while let Some(face) = stack.pop() {
                for he in dcel.face_loop(face) {
                    let e = dcel.hes[he].edge;
                    if dcel.edges[e].constrained || dcel.edges[e].deleted {
                        continue;
                    }
                    let twin = dcel.hes[he].twin;
                    if twin == NONE {
                        continue;
                    }
                    let neighbor = dcel.hes[twin].face;
                    if !visited[neighbor] {
                        visited[neighbor] = true;
                        stack.push(neighbor);
                    }
                }
            }
            visited
        };

        // Output filtering per type. `edge_dissolved` marks edges removed
        // by the outer-region sweep in the "inside" family of outputs.
        let mut edge_dissolved = vec![false; dcel.edges.len()];
        let mut face_removed = vec![false; dcel.faces.len()];
        if output_type == CDT_FULL {
        } else if output_type == CDT_CONSTRAINTS {
                for e in 0..dcel.edges.len() {
                    if !dcel.edges[e].deleted && !dcel.edges[e].constrained {
                        dcel.dissolve(e);
                    }
                }
        } else if output_type == CDT_CONSTRAINTS_VALID_BMESH {
            dissolve_leave_valid_bmesh(&mut dcel, false);
        } else if output_type == CDT_INSIDE
            || output_type == CDT_INSIDE_WITH_HOLES
            || output_type == CDT_INSIDE_WITH_HOLES_NONZERO
        {
                for e in 0..dcel.edges.len() {
                    if dcel.edges[e].deleted || dcel.edges[e].constrained {
                        continue;
                    }
                    let f0 = dcel.hes[dcel.edges[e].he[0]].face;
                    let f1 = dcel.hes[dcel.edges[e].he[1]].face;
                    if outer_region[f0] && outer_region[f1] {
                        edge_dissolved[e] = true;
                    }
                }
                for f in 0..dcel.faces.len() {
                    if outer_region[f] {
                        face_removed[f] = true;
                    }
                }
                if output_type != CDT_INSIDE {
                    remove_hole_faces(&dcel, &mut face_removed, &mut edge_dissolved);
                }
        } else {
            // Valid-bmesh with holes (even-odd or non-zero).
                for e in 0..dcel.edges.len() {
                    if dcel.edges[e].deleted || dcel.edges[e].constrained {
                        continue;
                    }
                    let f0 = dcel.hes[dcel.edges[e].he[0]].face;
                    let f1 = dcel.hes[dcel.edges[e].he[1]].face;
                    if outer_region[f0] && outer_region[f1] {
                        edge_dissolved[e] = true;
                    }
                }
                for f in 0..dcel.faces.len() {
                    if outer_region[f] {
                        face_removed[f] = true;
                    }
                }
            dissolve_leave_valid_bmesh(&mut dcel, true);
            remove_hole_faces(&dcel, &mut face_removed, &mut edge_dissolved);
        }

        // Assemble output edges and faces.
        for e in 0..dcel.edges.len() {
            if dcel.edges[e].deleted || edge_dissolved[e] {
                continue;
            }
            let h0 = dcel.edges[e].he[0];
            let h1 = dcel.edges[e].he[1];
            if h0 == NONE || h1 == NONE {
                continue;
            }
            out.edge.push((dcel.hes[h0].vert as i32, dcel.hes[h1].vert as i32));
            if input.needed_ids & CDT_ORIG_EDGES != 0 {
                out.edge_orig.push(dcel.edges[e].ids.clone());
            }
        }
        for f in 0..dcel.faces.len() {
            if f == dcel.outer || dcel.faces[f].deleted || face_removed[f] {
                continue;
            }
            let loop_hes = dcel.face_loop(f);
            if loop_hes.is_empty() {
                continue;
            }
            out.face.push(loop_hes.iter().map(|&he| dcel.hes[he].vert as i32).collect());
            if input.needed_ids & CDT_ORIG_FACES != 0 {
                out.face_orig.push(dcel.faces[f].ids.clone());
            }
        }
        out
    }

    fn remove_hole_faces(
        dcel: &Dcel,
        face_removed: &mut [bool],
        edge_dissolved: &mut [bool],
    ) {
        for f in 0..dcel.faces.len() {
            if dcel.faces[f].deleted || !dcel.faces[f].hole {
                continue;
            }
            face_removed[f] = true;
            // Non-constraint edges of a hole face are removed when the
            // hole side is the edge's first half-edge (mirroring the
            // original invalidation rule).
            for he in dcel.face_loop(f) {
                let e = dcel.hes[he].edge;
                if !dcel.edges[e].constrained && dcel.edges[e].he[0] == he {
                    edge_dissolved[e] = true;
                }
            }
        }
    }

    fn dissolve_leave_valid_bmesh(dcel: &mut Dcel, use_hole_status: bool) {
        let mut dissolvable: Vec<(f64, usize, usize, usize)> = Vec::new();
        for e in 0..dcel.edges.len() {
            if dcel.edges[e].deleted || dcel.edges[e].constrained {
                continue;
            }
            let h0 = dcel.edges[e].he[0];
            let h1 = dcel.edges[e].he[1];
            let v0 = dcel.hes[h0].vert;
            let v1 = dcel.hes[h1].vert;
            let dx = dcel.pts[v0].fx - dcel.pts[v1].fx;
            let dy = dcel.pts[v0].fy - dcel.pts[v1].fy;
            dissolvable.push((dx * dx + dy * dy, v0.min(v1), v0.max(v1), e));
        }
        dissolvable.sort_by(|x, y| {
            x.0.partial_cmp(&y.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(x.1.cmp(&y.1))
                .then(x.2.cmp(&y.2))
        });
        for &(_, _, _, e) in &dissolvable {
            if dcel.edges[e].deleted || dcel.edges[e].constrained {
                continue;
            }
            let se = dcel.edges[e].he[0];
            let fleft = dcel.hes[se].face;
            let fright = dcel.hes[dcel.hes[se].twin].face;
            let is_output = |dcel: &Dcel, f: usize| -> bool {
                if use_hole_status {
                    !dcel.faces[f].hole
                } else {
                    !dcel.faces[f].ids.is_empty()
                }
            };
            let mut dissolve = true;
            if fleft != dcel.outer
                && fright != dcel.outer
                && (is_output(dcel, fleft) || is_output(dcel, fright))
            {
                let se_next_vert = dcel.he_end(se);
                let mut se2 = dcel.hes[se].next;
                let mut loop_steps = 0usize;
                while dissolve && se2 != se && se2 != NONE {
                    loop_steps += 1;
                    if loop_steps > dcel.hes.len() + 1 {
                        dissolve = false;
                        break;
                    }
                    let twin_face = dcel.hes[dcel.hes[se2].twin].face;
                    if twin_face == fright
                        || (dcel.hes[se2].vert != se_next_vert
                            && dcel.vert_touches_face(dcel.hes[se2].vert, fright))
                    {
                        dissolve = false;
                    }
                    se2 = dcel.hes[se2].next;
                }
            }
            if dissolve {
                dcel.dissolve(e);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::subject::*;

    const need_vef_ids: u32 = CDT_ORIG_VERTS | CDT_ORIG_EDGES | CDT_ORIG_FACES;

    const RANDOM_PTS: i32 = 0;
    const RANDOM_SEGS: i32 = 1;
    const RANDOM_POLY: i32 = 2;
    const RANDOM_TILTED_GRID: i32 = 3;
    const RANDOM_CIRCLE: i32 = 4;
    const RANDOM_TRI_BETWEEN_CIRCLES: i32 = 5;

    fn get_orig_index(out_to_orig: &[Vec<u32>], orig_index: i32) -> i32 {
        for (i, origs) in out_to_orig.iter().enumerate() {
            if origs.contains(&(orig_index as u32)) {
                return i as i32;
            }
        }
        -1
    }

    fn get_vertex_by_coord(out: &Output, x: f64, y: f64) -> i32 {
        for (i, v) in out.vert.iter().enumerate() {
            if (v.fx - x).abs() <= 1e-5 && (v.fy - y).abs() <= 1e-5 {
                return i as i32;
            }
        }
        -1
    }

    fn get_output_edge_index(out: &Output, out_index_1: i32, out_index_2: i32) -> i32 {
        for (i, &(a, b)) in out.edge.iter().enumerate() {
            if (a == out_index_1 && b == out_index_2)
                || (a == out_index_2 && b == out_index_1)
            {
                return i as i32;
            }
        }
        -1
    }

    fn output_vert_is_intersection_and_has_edge_input_ids(
        out: &Output,
        out_vert_index: i32,
        in_edge1_index: i32,
        in_edge2_index: i32,
    ) -> bool {
        let i = out_vert_index as usize;
        i < out.vert_orig.len()
            && i < out.intersected_edges_orig.len()
            && out.intersected_edges_orig[i].0 == in_edge1_index
            && out.intersected_edges_orig[i].1 == in_edge2_index
    }

    fn output_edge_has_input_id(out: &Output, out_edge_index: i32, in_edge_index: u32) -> bool {
        let i = out_edge_index as usize;
        i < out.edge_orig.len() && out.edge_orig[i].contains(&in_edge_index)
    }

    fn get_output_face_index(out: &Output, poly: &[i32]) -> i32 {
        let npolyv = poly.len();
        for (f, face) in out.face.iter().enumerate() {
            if face.len() != npolyv {
                continue;
            }
            for cycle_start in 0..npolyv {
                let mut ok = true;
                for k in 0..npolyv {
                    if face[(cycle_start + k) % npolyv] != poly[k] {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    return f as i32;
                }
            }
        }
        -1
    }

    fn get_output_tri_index(out: &Output, a: i32, b: i32, c: i32) -> i32 {
        get_output_face_index(out, &[a, b, c])
    }

    fn output_face_has_input_id(out: &Output, out_face_index: i32, in_face_index: u32) -> bool {
        let i = out_face_index as usize;
        i < out.face_orig.len() && out.face_orig[i].contains(&in_face_index)
    }

    fn expect_coord_near(mode: Mode, testco: &Pt, ref_x: &str, ref_y: &str) {
        match mode {
            Mode::Mpq => {
                // The original exact-arithmetic variant compares the x
                // coordinate twice; that is preserved here.
                assert_eq!(testco.x.cmp(&Rat::from_decimal(ref_x)), std::cmp::Ordering::Equal);
                assert_eq!(testco.x.cmp(&Rat::from_decimal(ref_x)), std::cmp::Ordering::Equal);
                let _ = ref_y;
            }
            Mode::Double => {
                let rx: f64 = ref_x.parse().unwrap();
                let ry: f64 = ref_y.parse().unwrap();
                assert!((testco.fx - rx).abs() <= 1e-5, "{} vs {}", testco.fx, rx);
                assert!((testco.fy - ry).abs() <= 1e-5, "{} vs {}", testco.fy, ry);
            }
        }
    }

    fn empty_test(mode: Mode) {
        let input = Input::new(mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 0);
        assert_eq!(out.edge.len(), 0);
        assert_eq!(out.face.len(), 0);
        assert_eq!(out.vert_orig.len(), 0);
        assert_eq!(out.edge_orig.len(), 0);
        assert_eq!(out.face_orig.len(), 0);
    }

    fn onept_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("onept_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 1);
        assert_eq!(out.edge.len(), 0);
        assert_eq!(out.face.len(), 0);
        if !out.vert.is_empty() {
            expect_coord_near(mode, &out.vert[0], "0", "0");
        }
    }

    fn twopt_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("twopt_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 2);
        assert_eq!(out.edge.len(), 1);
        assert_eq!(out.face.len(), 0);
        let v0_out = get_orig_index(&out.vert_orig, 0);
        let v1_out = get_orig_index(&out.vert_orig, 1);
        assert_ne!(v0_out, -1);
        assert_ne!(v1_out, -1);
        assert_ne!(v0_out, v1_out);
        if !out.vert.is_empty() {
            expect_coord_near(mode, &out.vert[v0_out as usize], "0.0", "-0.75");
            expect_coord_near(mode, &out.vert[v1_out as usize], "0.0", "0.75");
        }
        let e0_out = get_output_edge_index(&out, v0_out, v1_out);
        assert_eq!(e0_out, 0);
    }

    fn threept_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("threept_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 3);
        assert_eq!(out.edge.len(), 3);
        assert_eq!(out.face.len(), 1);
        let v0_out = get_orig_index(&out.vert_orig, 0);
        let v1_out = get_orig_index(&out.vert_orig, 1);
        let v2_out = get_orig_index(&out.vert_orig, 2);
        assert!(v0_out != -1 && v1_out != -1 && v2_out != -1);
        assert!(v0_out != v1_out && v0_out != v2_out && v1_out != v2_out);
        let e0_out = get_output_edge_index(&out, v0_out, v1_out);
        let e1_out = get_output_edge_index(&out, v1_out, v2_out);
        let e2_out = get_output_edge_index(&out, v2_out, v0_out);
        assert!(e0_out != -1 && e1_out != -1 && e2_out != -1);
        assert!(e0_out != e1_out && e0_out != e2_out && e1_out != e2_out);
        let f0_out = get_output_tri_index(&out, v0_out, v2_out, v1_out);
        assert_eq!(f0_out, 0);
    }

    fn mixedpts_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("mixedpts_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 4);
        assert_eq!(out.edge.len(), 6);
        let v0_out = get_orig_index(&out.vert_orig, 0);
        let v1_out = get_orig_index(&out.vert_orig, 1);
        let v2_out = get_orig_index(&out.vert_orig, 2);
        let v3_out = get_orig_index(&out.vert_orig, 3);
        assert!(v0_out != -1 && v1_out != -1 && v2_out != -1 && v3_out != -1);
        let e0_out = get_output_edge_index(&out, v0_out, v1_out);
        let e1_out = get_output_edge_index(&out, v1_out, v2_out);
        let e2_out = get_output_edge_index(&out, v2_out, v3_out);
        assert!(e0_out != -1 && e1_out != -1 && e2_out != -1);
        assert!(output_edge_has_input_id(&out, e0_out, 0));
        assert!(output_edge_has_input_id(&out, e1_out, 1));
        assert!(output_edge_has_input_id(&out, e2_out, 2));
    }

    fn quad0_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("quad0_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 4);
        assert_eq!(out.edge.len(), 5);
        assert_ne!(get_output_edge_index(&out, 1, 3), -1);
    }

    fn quad1_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("quad1_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 4);
        assert_eq!(out.edge.len(), 5);
        assert_ne!(get_output_edge_index(&out, 0, 2), -1);
    }

    fn quad2_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("quad2_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 4);
        assert_eq!(out.edge.len(), 5);
        assert_ne!(get_output_edge_index(&out, 1, 3), -1);
    }

    fn quad3_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("quad3_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 4);
        assert_eq!(out.edge.len(), 5);
        assert_ne!(get_output_edge_index(&out, 0, 2), -1);
    }

    fn quad4_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("quad4_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 4);
        assert_eq!(out.edge.len(), 5);
        assert_ne!(get_output_edge_index(&out, 0, 1), -1);
    }

    fn lineinsquare_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("lineinsquare_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 6);
        assert_eq!(out.face.len(), 6);
        let out2 = delaunay_2d_calc(&input, CDT_CONSTRAINTS);
        assert_eq!(out2.vert.len(), 6);
        assert_eq!(out2.face.len(), 1);
        let out3 = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        assert_eq!(out3.vert.len(), 6);
        assert_eq!(out3.face.len(), 6);
        let out4 = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(out4.vert.len(), 6);
        assert_eq!(out4.face.len(), 2);
    }

    fn lineholeinsquare_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("lineholeinsquare_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 10);
        assert_eq!(out.face.len(), 14);
        let out2 = delaunay_2d_calc(&input, CDT_CONSTRAINTS);
        assert_eq!(out2.vert.len(), 10);
        assert_eq!(out2.face.len(), 2);
        let out3 = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        assert_eq!(out3.vert.len(), 10);
        assert_eq!(out3.face.len(), 12);
        let out4 = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(out4.vert.len(), 10);
        assert_eq!(out4.face.len(), 2);
    }

    fn nestedholes_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("nestedholes_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 12);
        assert_eq!(out.face.len(), 18);
        let out2 = delaunay_2d_calc(&input, CDT_CONSTRAINTS);
        assert_eq!(out2.vert.len(), 12);
        assert_eq!(out2.face.len(), 3);
        let out3 = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        assert_eq!(out3.vert.len(), 12);
        assert_eq!(out3.face.len(), 10);
        {
            let v8 = get_orig_index(&out3.vert_orig, 8);
            let v9 = get_orig_index(&out3.vert_orig, 9);
            let v10 = get_orig_index(&out3.vert_orig, 10);
            let v11 = get_orig_index(&out3.vert_orig, 11);
            assert_ne!(v8, -1);
            assert_ne!(v9, -1);
            assert_ne!(v10, -1);
            assert_ne!(v11, -1);
            let f_inner_a = get_output_tri_index(&out3, v8, v9, v10);
            let f_inner_b = get_output_tri_index(&out3, v8, v10, v11);
            let f_inner_c = get_output_tri_index(&out3, v8, v9, v11);
            let f_inner_d = get_output_tri_index(&out3, v9, v10, v11);
            assert!(
                (f_inner_a != -1 && f_inner_b != -1)
                    || (f_inner_c != -1 && f_inner_d != -1)
            );
            let mut found_face_2 = false;
            for f in 0..out3.face.len() {
                if output_face_has_input_id(&out3, f as i32, 2) {
                    found_face_2 = true;
                    break;
                }
            }
            assert!(found_face_2);
        }
        let out4 = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(out4.vert.len(), 12);
        assert_eq!(out4.face.len(), 3);
    }

    fn even_odd_nested_holes_deep_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("even_odd_nested_holes_deep_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        assert_eq!(out.vert.len(), 20);
        assert_eq!(out.face.len(), 18);
        let mut v_i = [0i32; 4];
        for k in 0..4 {
            v_i[k] = get_orig_index(&out.vert_orig, k as i32 + 16);
            assert_ne!(v_i[k], -1);
        }
        let inner_a = get_output_tri_index(&out, v_i[0], v_i[1], v_i[2]) != -1
            && get_output_tri_index(&out, v_i[0], v_i[2], v_i[3]) != -1;
        let inner_b = get_output_tri_index(&out, v_i[0], v_i[1], v_i[3]) != -1
            && get_output_tri_index(&out, v_i[1], v_i[2], v_i[3]) != -1;
        assert!(inner_a || inner_b);
        let mut found_inner_id = false;
        for f in 0..out.face.len() {
            if output_face_has_input_id(&out, f as i32, 4) {
                found_inner_id = true;
                break;
            }
        }
        assert!(found_inner_id);
        let mut found_ring2_face = false;
        for f in 0..out.face.len() {
            if output_face_has_input_id(&out, f as i32, 1)
                && !output_face_has_input_id(&out, f as i32, 2)
            {
                found_ring2_face = true;
                break;
            }
        }
        assert!(!found_ring2_face);
    }

    fn even_odd_boundary_disagreement_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("even_odd_boundary_disagreement_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        assert_eq!(out.vert.len(), 8);
        assert_eq!(out.face.len(), 6);
        for f in 0..out.face.len() {
            assert!(output_face_has_input_id(&out, f as i32, 0));
            assert!(!output_face_has_input_id(&out, f as i32, 1));
        }
    }

    fn even_odd_coincident_polygons_needed_ids_stable_test(mode: Mode) {
        let spec = spec_of("even_odd_coincident_polygons_needed_ids_stable_test", 0);
        let mut in_with_ids = fill_input_from_string(spec, mode);
        in_with_ids.needed_ids = CDT_ORIG_FACES;
        let out_with_ids = delaunay_2d_calc(&in_with_ids, CDT_INSIDE_WITH_HOLES);
        let mut in_no_ids = fill_input_from_string(spec, mode);
        in_no_ids.needed_ids = CDT_NO_ORIG_IDS;
        let out_no_ids = delaunay_2d_calc(&in_no_ids, CDT_INSIDE_WITH_HOLES);
        assert_eq!(out_with_ids.vert.len(), 8);
        assert_eq!(out_with_ids.face.len(), 10);
        assert_eq!(out_no_ids.vert.len(), out_with_ids.vert.len());
        assert_eq!(out_no_ids.edge.len(), out_with_ids.edge.len());
        assert_eq!(out_no_ids.face.len(), out_with_ids.face.len());
        let out_nonzero = delaunay_2d_calc(&in_with_ids, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_nonzero.vert.len(), 8);
        assert_eq!(out_nonzero.face.len(), 10);
    }

    fn cw_orig_face_ids_test(mode: Mode) {
        let spec = spec_of("cw_orig_face_ids_test", 0);
        let mut in_ccw_ids = fill_input_from_string(spec, mode);
        in_ccw_ids.needed_ids = CDT_ORIG_FACES;
        let out_ccw_ids = delaunay_2d_calc(&in_ccw_ids, CDT_INSIDE_WITH_HOLES);
        let mut in_cw_ids = fill_input_from_string(spec, mode);
        in_cw_ids.needed_ids = CDT_ORIG_FACES | CDT_CW_ORIG_FACES;
        let out_cw_ids = delaunay_2d_calc(&in_cw_ids, CDT_INSIDE_WITH_HOLES);
        assert_eq!(out_ccw_ids.face.len(), 8);
        assert_eq!(out_cw_ids.face.len(), out_ccw_ids.face.len());
        for f in 0..out_ccw_ids.face.len() {
            assert!(output_face_has_input_id(&out_ccw_ids, f as i32, 0));
            assert!(!output_face_has_input_id(&out_ccw_ids, f as i32, 1));
        }
        for f in 0..out_cw_ids.face.len() {
            assert!(output_face_has_input_id(&out_cw_ids, f as i32, 0));
            assert!(output_face_has_input_id(&out_cw_ids, f as i32, 1));
        }
    }

    fn looping_back_2x_test(mode: Mode) {
        let mut input = fill_input_from_string(spec_of("looping_back_2x_test", 0), mode);
        input.needed_ids = CDT_NO_ORIG_IDS;
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(out.vert.len(), 6);
        assert_eq!(out.edge.len(), 6);
        assert_eq!(out.face.len(), 0);
    }

    fn looping_back_3x_test(mode: Mode) {
        let mut input = fill_input_from_string(spec_of("looping_back_3x_test", 0), mode);
        input.needed_ids = CDT_NO_ORIG_IDS;
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(out.vert.len(), 6);
        assert_eq!(out.edge.len(), 6);
        assert_eq!(out.face.len(), 1);
    }

    fn looping_back_hole_2x_test(mode: Mode) {
        let mut input = fill_input_from_string(spec_of("looping_back_hole_2x_test", 0), mode);
        input.needed_ids = CDT_NO_ORIG_IDS;
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(out.vert.len(), 10);
        assert_eq!(out.edge.len(), 12);
        assert_eq!(out.face.len(), 3);
    }

    fn looping_back_hole_3x_test(mode: Mode) {
        let mut input = fill_input_from_string(spec_of("looping_back_hole_3x_test", 0), mode);
        input.needed_ids = CDT_NO_ORIG_IDS;
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(out.vert.len(), 10);
        assert_eq!(out.edge.len(), 12);
        assert_eq!(out.face.len(), 2);
    }

    fn disjoint_polys_in_large_hull_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("disjoint_polys_in_large_hull_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        assert_eq!(out.vert.len(), 6);
        assert_eq!(out.face.len(), 2);
        let mut verts = [0i32; 6];
        for i in 0..6 {
            verts[i] = get_orig_index(&out.vert_orig, i as i32);
            assert_ne!(verts[i], -1);
        }
        let f_a = get_output_tri_index(&out, verts[0], verts[1], verts[2]);
        let f_b = get_output_tri_index(&out, verts[3], verts[4], verts[5]);
        assert_ne!(f_a, -1);
        assert_ne!(f_b, -1);
        assert!(output_face_has_input_id(&out, f_a, 0));
        assert!(output_face_has_input_id(&out, f_b, 1));
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_nonzero.vert.len(), 6);
        assert_eq!(out_nonzero.face.len(), 2);
    }

    fn nonzero_winding_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("nonzero_winding_test", 0), mode);
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        assert_eq!(out_evenodd.vert.len(), 10);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_nonzero.vert.len(), 10);
        assert_eq!(out_evenodd.face.len(), 8);
        assert_eq!(out_nonzero.face.len(), 10);
        let mut in_flipped = input.clone();
        for face in in_flipped.face.iter_mut() {
            face.reverse();
        }
        let out_flipped = delaunay_2d_calc(&in_flipped, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_flipped.vert.len(), out_nonzero.vert.len());
        assert_eq!(out_flipped.face.len(), out_nonzero.face.len());
    }

    fn nonzero_winding_nested_test(mode: Mode) {
        let in_hole =
            fill_input_from_string(spec_of("nonzero_winding_nested_test", 0), mode);
        let out_evenodd_hole = delaunay_2d_calc(&in_hole, CDT_INSIDE_WITH_HOLES);
        assert_eq!(out_evenodd_hole.vert.len(), 8);
        let out_nonzero_hole = delaunay_2d_calc(&in_hole, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_nonzero_hole.vert.len(), 8);
        assert_eq!(out_evenodd_hole.face.len(), 8);
        assert_eq!(out_nonzero_hole.face.len(), out_evenodd_hole.face.len());
        let in_filled =
            fill_input_from_string(spec_of("nonzero_winding_nested_test", 1), mode);
        let out_evenodd_filled = delaunay_2d_calc(&in_filled, CDT_INSIDE_WITH_HOLES);
        assert_eq!(out_evenodd_filled.vert.len(), 8);
        let out_nonzero_filled =
            delaunay_2d_calc(&in_filled, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_nonzero_filled.vert.len(), 8);
        assert_eq!(out_evenodd_filled.face.len(), 8);
        assert_eq!(out_nonzero_filled.face.len(), 10);
    }

    fn nonzero_winding_nested_union_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("nonzero_winding_nested_union_test", 0), mode);
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        assert_eq!(out_evenodd.vert.len(), 18);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_nonzero.vert.len(), 18);
        assert_eq!(out_evenodd.face.len(), 16);
        assert_eq!(out_nonzero.face.len(), 18);
    }

    fn nonzero_winding_multi_face_edge_test(mode: Mode) {
        let input = fill_input_from_string(
            spec_of("nonzero_winding_multi_face_edge_test", 0),
            mode,
        );
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 8);
        assert_eq!(out_nonzero.vert.len(), 8);
        assert_eq!(out_evenodd.face.len(), 4);
        assert_eq!(out_nonzero.face.len(), 6);
        for (out, is_evenodd) in [(&out_evenodd, true), (&out_nonzero, false)] {
            let mut verts = [0i32; 8];
            for i in 0..8 {
                verts[i] = get_orig_index(&out.vert_orig, i as i32);
                assert_ne!(verts[i], -1);
            }
            assert_ne!(get_output_tri_index(out, verts[3], verts[0], verts[1]), -1);
            assert_ne!(get_output_tri_index(out, verts[1], verts[2], verts[3]), -1);
            assert_ne!(get_output_tri_index(out, verts[7], verts[5], verts[4]), -1);
            assert_ne!(get_output_tri_index(out, verts[4], verts[6], verts[7]), -1);
            let f_mid_a = get_output_tri_index(out, verts[5], verts[3], verts[2]);
            let f_mid_b = get_output_tri_index(out, verts[2], verts[4], verts[5]);
            if is_evenodd {
                assert_eq!(f_mid_a, -1);
                assert_eq!(f_mid_b, -1);
            } else {
                assert_ne!(f_mid_a, -1);
                assert_ne!(f_mid_b, -1);
            }
        }
    }

    fn nonzero_winding_multi_face_edge_mixed_test(mode: Mode) {
        let input = fill_input_from_string(
            spec_of("nonzero_winding_multi_face_edge_mixed_test", 0),
            mode,
        );
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 8);
        assert_eq!(out_nonzero.vert.len(), 8);
        assert_eq!(out_evenodd.face.len(), 4);
        assert_eq!(out_nonzero.face.len(), 4);
        for out in [&out_evenodd, &out_nonzero] {
            let mut verts = [0i32; 8];
            for i in 0..8 {
                verts[i] = get_orig_index(&out.vert_orig, i as i32);
                assert_ne!(verts[i], -1);
            }
            assert_ne!(get_output_tri_index(out, verts[3], verts[0], verts[1]), -1);
            assert_ne!(get_output_tri_index(out, verts[1], verts[2], verts[3]), -1);
            assert_ne!(get_output_tri_index(out, verts[7], verts[5], verts[4]), -1);
            assert_ne!(get_output_tri_index(out, verts[4], verts[6], verts[7]), -1);
            assert_eq!(get_output_tri_index(out, verts[5], verts[3], verts[2]), -1);
            assert_eq!(get_output_tri_index(out, verts[2], verts[4], verts[5]), -1);
        }
    }

    fn nonzero_winding_cancel_to_zero_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("nonzero_winding_cancel_to_zero_test", 0), mode);
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 10);
        assert_eq!(out_nonzero.vert.len(), 10);
        assert!(out_evenodd.face.len() < out_nonzero.face.len());
    }

    fn nonzero_winding_high_count_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("nonzero_winding_high_count_test", 0), mode);
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 14);
        assert_eq!(out_nonzero.vert.len(), 14);
        assert!(out_evenodd.face.len() < out_nonzero.face.len());
    }

    fn nonzero_winding_fan_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("nonzero_winding_fan_test", 0), mode);
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 5);
        assert_eq!(out_nonzero.vert.len(), 5);
        assert_eq!(out_evenodd.face.len(), 4);
        assert_eq!(out_nonzero.face.len(), 4);
    }

    fn nonzero_winding_edge_split_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("nonzero_winding_edge_split_test", 0), mode);
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 12);
        assert_eq!(out_nonzero.vert.len(), 12);
        assert!(out_evenodd.face.len() < out_nonzero.face.len());
    }

    fn nonzero_winding_self_intersect_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("nonzero_winding_self_intersect_test", 0), mode);
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 5);
        assert_eq!(out_nonzero.vert.len(), 5);
        assert_eq!(out_evenodd.face.len(), 2);
        assert_eq!(out_nonzero.face.len(), 2);
        let mut verts = [0i32; 4];
        for i in 0..4 {
            verts[i] = get_orig_index(&out_evenodd.vert_orig, i as i32);
            assert_ne!(verts[i], -1);
        }
        let mut v_int = -1;
        for i in 0..out_evenodd.vert.len() as i32 {
            if ![verts[0], verts[1], verts[2], verts[3]].contains(&i) {
                v_int = i;
                break;
            }
        }
        assert_ne!(v_int, -1);
        let mut top_lobe = get_output_tri_index(&out_evenodd, verts[2], verts[1], v_int);
        if top_lobe == -1 {
            top_lobe = get_output_tri_index(&out_evenodd, verts[1], verts[2], v_int);
        }
        let mut bot_lobe = get_output_tri_index(&out_evenodd, verts[3], verts[0], v_int);
        if bot_lobe == -1 {
            bot_lobe = get_output_tri_index(&out_evenodd, verts[0], verts[3], v_int);
        }
        assert_ne!(top_lobe, -1);
        assert_ne!(bot_lobe, -1);
    }

    fn nonzero_winding_deep_nest_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("nonzero_winding_deep_nest_test", 0), mode);
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 20);
        assert_eq!(out_nonzero.vert.len(), 20);
        assert_eq!(out_evenodd.face.len(), out_nonzero.face.len());
    }

    fn nonzero_winding_shared_subsegment_test(mode: Mode) {
        let input = fill_input_from_string(
            spec_of("nonzero_winding_shared_subsegment_test", 0),
            mode,
        );
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert!(out_evenodd.vert.len() >= 12);
        assert!(out_nonzero.vert.len() >= 12);
        assert_ne!(out_evenodd.face.len(), out_nonzero.face.len());
    }

    fn nonzero_winding_island_in_hole_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("nonzero_winding_island_in_hole_test", 0), mode);
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 12);
        assert_eq!(out_nonzero.vert.len(), 12);
        assert_eq!(out_evenodd.face.len(), out_nonzero.face.len());
    }

    fn nonzero_winding_coincident_verts_test(mode: Mode) {
        let input = fill_input_from_string(
            spec_of("nonzero_winding_coincident_verts_test", 0),
            mode,
        );
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 4);
        assert_eq!(out_nonzero.vert.len(), 4);
        assert_eq!(out_evenodd.face.len(), 2);
        assert_eq!(out_nonzero.face.len(), 2);
    }

    fn nonzero_winding_many_crossings_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("nonzero_winding_many_crossings_test", 0), mode);
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 20);
        assert_eq!(out_nonzero.vert.len(), 20);
        assert_eq!(out_evenodd.face.len(), out_nonzero.face.len());
    }

    fn nonzero_winding_negative_only_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("nonzero_winding_negative_only_test", 0), mode);
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 8);
        assert_eq!(out_nonzero.vert.len(), 8);
        assert!(out_evenodd.face.len() < out_nonzero.face.len());
    }

    fn nonzero_winding_tjunction_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("nonzero_winding_tjunction_test", 0), mode);
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 8);
        assert_eq!(out_nonzero.vert.len(), 8);
        assert!(out_evenodd.face.len() < out_nonzero.face.len());
    }

    fn nonzero_winding_exact_shared_edge_test(mode: Mode) {
        let input = fill_input_from_string(
            spec_of("nonzero_winding_exact_shared_edge_test", 0),
            mode,
        );
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 5);
        assert_eq!(out_nonzero.vert.len(), 5);
        assert!(out_evenodd.face.len() < out_nonzero.face.len());
    }

    fn nonzero_winding_concave_outer_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("nonzero_winding_concave_outer_test", 0), mode);
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.face.len(), 4);
        assert_eq!(out_nonzero.face.len(), 4);
    }

    fn crosssegs_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("crosssegs_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 5);
        assert_eq!(out.edge.len(), 8);
        assert_eq!(out.face.len(), 4);
        let v0_out = get_orig_index(&out.vert_orig, 0);
        let v1_out = get_orig_index(&out.vert_orig, 1);
        let v2_out = get_orig_index(&out.vert_orig, 2);
        let v3_out = get_orig_index(&out.vert_orig, 3);
        assert!(v0_out != -1 && v1_out != -1 && v2_out != -1 && v3_out != -1);
        if out.vert.len() == 5 {
            let mut v_intersect = -1;
            for i in 0..5 {
                if ![v0_out, v1_out, v2_out, v3_out].contains(&i) {
                    assert_eq!(v_intersect, -1);
                    v_intersect = i;
                }
            }
            assert_ne!(v_intersect, -1);
            if v_intersect != -1 {
                expect_coord_near(mode, &out.vert[v_intersect as usize], "0", "0");
            }
        }
    }

    fn cutacrosstri_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("cutacrosstri_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 5);
        assert_eq!(out.edge.len(), 7);
        assert_eq!(out.face.len(), 3);
        let v0_out = get_orig_index(&out.vert_orig, 0);
        let v1_out = get_orig_index(&out.vert_orig, 1);
        let v2_out = get_orig_index(&out.vert_orig, 2);
        let v3_out = get_orig_index(&out.vert_orig, 3);
        let v4_out = get_orig_index(&out.vert_orig, 4);
        assert!(v0_out != -1 && v1_out != -1 && v2_out != -1 && v3_out != -1 && v4_out != -1);
        if out.face.len() == 3 {
            let e0_out = get_orig_index(&out.edge_orig, 0);
            assert_ne!(e0_out, -1);
            let fe0_out = get_output_edge_index(&out, v0_out, v1_out);
            assert_ne!(fe0_out, -1);
            let fe1a_out = get_output_edge_index(&out, v1_out, v4_out);
            assert_ne!(fe1a_out, -1);
            let fe1b_out = get_output_edge_index(&out, v4_out, v2_out);
            assert_ne!(fe1b_out, -1);
            if fe1a_out != 0 && fe1b_out != 0 {
                let face0_edge1 = out.face_edge_offset + 1;
                assert_eq!(e0_out, get_orig_index(&out.edge_orig, 0));
                assert!(
                    out.edge_orig[fe1a_out as usize].len() == 1
                        && out.edge_orig[fe1a_out as usize][0] == face0_edge1
                );
                assert!(
                    out.edge_orig[fe1b_out as usize].len() == 1
                        && out.edge_orig[fe1b_out as usize][0] == face0_edge1
                );
            }
            let e_diag = get_output_edge_index(&out, v0_out, v4_out);
            assert_ne!(e_diag, -1);
            if e_diag != -1 {
                assert_eq!(out.edge_orig[e_diag as usize].len(), 0);
            }
        }
    }

    fn diamondcross_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("diamondcross_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 4);
        assert_eq!(out.edge.len(), 5);
        assert_eq!(out.face.len(), 2);
    }

    fn twodiamondscross_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("twodiamondscross_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 8);
        assert_eq!(out.edge.len(), 15);
        assert_eq!(out.face.len(), 8);
        if out.vert.len() == 8 && out.edge.len() == 15 && out.face.len() == 8 {
            let mut v_out = [0i32; 12];
            for i in 0..12 {
                v_out[i] = get_orig_index(&out.vert_orig, i as i32);
                assert_ne!(v_out[i], -1);
            }
            assert_eq!(v_out[0], v_out[4]);
            assert_eq!(v_out[0], v_out[10]);
            assert_eq!(v_out[5], v_out[9]);
            assert_eq!(v_out[7], v_out[11]);
            for i in 0..8 {
                let (e0, e1) = input.edge[i];
                let e_out =
                    get_output_edge_index(&out, v_out[e0 as usize], v_out[e1 as usize]);
                assert_ne!(e_out, -1);
            }
            assert_eq!(get_output_edge_index(&out, v_out[10], v_out[11]), -1);
            let e_cross_1 = get_output_edge_index(&out, v_out[0], v_out[2]);
            let e_cross_2 = get_output_edge_index(&out, v_out[2], v_out[5]);
            let e_cross_3 = get_output_edge_index(&out, v_out[5], v_out[7]);
            assert!(e_cross_1 != -1 && e_cross_2 != -1 && e_cross_3 != -1);
            assert!(output_edge_has_input_id(&out, e_cross_1, 8));
            assert!(output_edge_has_input_id(&out, e_cross_2, 8));
            assert!(output_edge_has_input_id(&out, e_cross_3, 8));
        }
    }

    fn manycross_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("manycross_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 19);
        assert_eq!(out.edge.len(), 46);
        assert_eq!(out.face.len(), 28);
    }

    fn twoface_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("twoface_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 6);
        assert_eq!(out.edge.len(), 9);
        assert_eq!(out.face.len(), 4);
        if out.vert.len() == 6 && out.edge.len() == 9 && out.face.len() == 4 {
            let mut v_out = [0i32; 6];
            for i in 0..6 {
                v_out[i] = get_orig_index(&out.vert_orig, i as i32);
                assert_ne!(v_out[i], -1);
            }
            let f0_out = get_output_tri_index(&out, v_out[0], v_out[1], v_out[2]);
            let f1_out = get_output_tri_index(&out, v_out[3], v_out[4], v_out[5]);
            assert_ne!(f0_out, -1);
            assert_ne!(f1_out, -1);
            let e0_out = get_output_edge_index(&out, v_out[0], v_out[1]);
            let e1_out = get_output_edge_index(&out, v_out[1], v_out[2]);
            let e2_out = get_output_edge_index(&out, v_out[2], v_out[0]);
            assert_ne!(e0_out, -1);
            assert_ne!(e1_out, -1);
            assert_ne!(e2_out, -1);
            assert!(output_edge_has_input_id(&out, e0_out, out.face_edge_offset));
            assert!(output_edge_has_input_id(&out, e1_out, out.face_edge_offset + 1));
            assert!(output_edge_has_input_id(&out, e2_out, out.face_edge_offset + 2));
            assert!(output_face_has_input_id(&out, f0_out, 0));
            assert!(output_face_has_input_id(&out, f1_out, 1));
        }
    }

    fn twoface2_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("twoface2_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_INSIDE);
        assert_eq!(out.vert.len(), 10);
        assert_eq!(out.edge.len(), 18);
        assert_eq!(out.face.len(), 9);
        if out.vert.len() == 10 && out.edge.len() == 18 && out.face.len() == 9 {
            for i in 0..6 {
                assert_eq!(get_orig_index(&out.vert_orig, i), i);
            }
            let v6 = get_vertex_by_coord(&out, 3.0, 3.0);
            assert_ne!(v6, -1);
            let v7 = get_vertex_by_coord(&out, 3.0, 3.75);
            assert_ne!(v7, -1);
            let v8 = get_vertex_by_coord(&out, 0.0, 3.0);
            assert_ne!(v8, -1);
            let v9 = get_vertex_by_coord(&out, 1.0, 1.0);
            assert_ne!(v9, -1);
            let f0 = get_output_tri_index(&out, 0, 9, 5);
            assert_ne!(f0, -1);
            assert!(output_face_has_input_id(&out, f0, 0));
            assert!(!output_face_has_input_id(&out, f0, 1));
            let f1 = get_output_tri_index(&out, 0, 5, 2);
            assert_ne!(f1, -1);
            assert!(output_face_has_input_id(&out, f1, 0));
            assert!(!output_face_has_input_id(&out, f1, 1));
            let f2 = get_output_tri_index(&out, 2, 5, 8);
            assert_ne!(f2, -1);
            assert!(output_face_has_input_id(&out, f2, 0));
            assert!(!output_face_has_input_id(&out, f2, 1));
            let f3 = get_output_tri_index(&out, 6, 1, 7);
            assert_ne!(f3, -1);
            assert!(output_face_has_input_id(&out, f3, 0));
            assert!(!output_face_has_input_id(&out, f3, 1));
            let f4 = get_output_tri_index(&out, 8, 7, 4);
            assert_ne!(f4, -1);
            assert!(!output_face_has_input_id(&out, f4, 0));
            assert!(output_face_has_input_id(&out, f4, 1));
            let f5 = get_output_tri_index(&out, 3, 6, 9);
            assert_ne!(f5, -1);
            assert!(!output_face_has_input_id(&out, f5, 0));
            assert!(output_face_has_input_id(&out, f5, 1));
            let f6 = get_output_tri_index(&out, 5, 9, 6);
            assert_ne!(f6, -1);
            assert!(output_face_has_input_id(&out, f6, 0));
            assert!(output_face_has_input_id(&out, f6, 1));
            let f7 = get_output_tri_index(&out, 5, 6, 7);
            assert_ne!(f7, -1);
            assert!(output_face_has_input_id(&out, f7, 0));
            assert!(output_face_has_input_id(&out, f7, 1));
            let f8 = get_output_tri_index(&out, 5, 7, 8);
            assert_ne!(f8, -1);
            assert!(output_face_has_input_id(&out, f8, 0));
            assert!(output_face_has_input_id(&out, f8, 1));
        }
    }

    fn overlapfaces_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("overlapfaces_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_FULL);
        assert_eq!(out.vert.len(), 14);
        assert_eq!(out.edge.len(), 33);
        assert_eq!(out.face.len(), 20);
        if out.vert.len() == 14 && out.edge.len() == 33 && out.face.len() == 20 {
            let mut v_out = [0i32; 12];
            for i in 0..12 {
                v_out[i] = get_orig_index(&out.vert_orig, i as i32);
                assert_ne!(v_out[i], -1);
            }
            let mut v_int1 = 12usize;
            let mut v_int2 = 13usize;
            let x = out.vert[v_int1].fx - 1.0;
            if x.abs() > input.epsilon {
                v_int1 = 13;
                v_int2 = 12;
            }
            expect_coord_near(mode, &out.vert[v_int1], "1", "0.5");
            expect_coord_near(mode, &out.vert[v_int2], "0.5", "1");
            assert_eq!(out.vert_orig[v_int1].len(), 0);
            assert_eq!(out.vert_orig[v_int2].len(), 0);
            let f0_out =
                get_output_tri_index(&out, v_out[1], v_int1 as i32, v_out[4]);
            assert_ne!(f0_out, -1);
            assert!(output_face_has_input_id(&out, f0_out, 0));
            let f1_out =
                get_output_tri_index(&out, v_out[4], v_int1 as i32, v_out[2]);
            assert_ne!(f1_out, -1);
            assert!(output_face_has_input_id(&out, f1_out, 0));
            assert!(output_face_has_input_id(&out, f1_out, 1));
            let mut f2_out = get_output_tri_index(&out, v_out[8], v_out[9], v_out[10]);
            if f2_out == -1 {
                f2_out = get_output_tri_index(&out, v_out[8], v_out[9], v_out[11]);
            }
            assert_ne!(f2_out, -1);
            assert!(output_face_has_input_id(&out, f2_out, 0));
            assert!(output_face_has_input_id(&out, f2_out, 2));
        }
        let out2 = delaunay_2d_calc(&input, CDT_INSIDE);
        assert_eq!(out2.face.len(), 18);
        let out3 = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        assert_eq!(out3.face.len(), 14);
        let out4 = delaunay_2d_calc(&input, CDT_CONSTRAINTS);
        assert_eq!(out4.face.len(), 4);
        let out5 = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH);
        assert_eq!(out5.face.len(), 5);
        let out6 = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(out6.face.len(), 3);
    }

    fn twosquaresoverlap_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("twosquaresoverlap_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH);
        assert_eq!(out.vert.len(), 10);
        assert_eq!(out.edge.len(), 12);
        assert_eq!(out.face.len(), 3);
    }

    fn twofaceedgeoverlap_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("twofaceedgeoverlap_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS);
        assert_eq!(out.vert.len(), 5);
        assert_eq!(out.edge.len(), 7);
        assert_eq!(out.face.len(), 3);
        if out.vert.len() == 5 && out.edge.len() == 7 && out.face.len() == 3 {
            let v_int = 4;
            let mut v_out = [0i32; 6];
            for i in 0..6 {
                v_out[i] = get_orig_index(&out.vert_orig, i as i32);
                assert_ne!(v_out[i], -1);
                assert_ne!(v_out[i], v_int);
            }
            assert_eq!(v_out[0], v_out[3]);
            assert_eq!(v_out[2], v_out[5]);
            let foff = out.face_edge_offset;
            let e01 = get_output_edge_index(&out, v_out[0], v_out[1]);
            assert!(output_edge_has_input_id(&out, e01, foff + 1));
            let e1i = get_output_edge_index(&out, v_out[1], v_int);
            assert!(output_edge_has_input_id(&out, e1i, foff));
            let ei2 = get_output_edge_index(&out, v_int, v_out[2]);
            assert!(output_edge_has_input_id(&out, ei2, foff));
            let e20 = get_output_edge_index(&out, v_out[2], v_out[0]);
            assert!(output_edge_has_input_id(&out, e20, foff + 2));
            assert!(output_edge_has_input_id(&out, e20, 2 * foff + 2));
            let e24 = get_output_edge_index(&out, v_out[2], v_out[4]);
            assert!(output_edge_has_input_id(&out, e24, 2 * foff));
            let e4i = get_output_edge_index(&out, v_out[4], v_int);
            assert!(output_edge_has_input_id(&out, e4i, 2 * foff + 1));
            let ei0 = get_output_edge_index(&out, v_int, v_out[0]);
            assert!(output_edge_has_input_id(&out, ei0, 2 * foff + 1));
            let f02i = get_output_tri_index(&out, v_out[0], v_out[2], v_int);
            assert_ne!(f02i, -1);
            assert!(output_face_has_input_id(&out, f02i, 0));
            assert!(output_face_has_input_id(&out, f02i, 1));
            let f24i = get_output_tri_index(&out, v_out[2], v_out[4], v_int);
            assert_ne!(f24i, -1);
            assert!(output_face_has_input_id(&out, f24i, 1));
            assert!(!output_face_has_input_id(&out, f24i, 0));
            let f10i = get_output_tri_index(&out, v_out[1], v_out[0], v_int);
            assert_ne!(f10i, -1);
            assert!(output_face_has_input_id(&out, f10i, 0));
            assert!(!output_face_has_input_id(&out, f10i, 1));
        }
    }

    fn triintri_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("triintri_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH);
        assert_eq!(out.vert.len(), 6);
        assert_eq!(out.edge.len(), 8);
        assert_eq!(out.face.len(), 3);
    }

    fn diamondinsquare_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("diamondinsquare_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH);
        assert_eq!(out.vert.len(), 8);
        assert_eq!(out.edge.len(), 10);
        assert_eq!(out.face.len(), 3);
    }

    fn diamondinsquarewire_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("diamondinsquarewire_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS);
        assert_eq!(out.vert.len(), 8);
        assert_eq!(out.edge.len(), 8);
        assert_eq!(out.face.len(), 2);
    }

    fn repeatedge_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("repeatedge_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS);
        assert_eq!(out.edge.len(), 2);
    }

    fn repeattri_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("repeattri_test", 0), mode);
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS);
        assert_eq!(out.edge.len(), 3);
        assert_eq!(out.face.len(), 1);
        assert!(output_face_has_input_id(&out, 0, 0));
        assert!(output_face_has_input_id(&out, 0, 1));
    }

    fn shared_split_boundary_test(mode: Mode) {
        let input =
            fill_input_from_string(spec_of("shared_split_boundary_test", 0), mode);
        let out_evenodd = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        let out_nonzero = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES_NONZERO);
        assert_eq!(out_evenodd.vert.len(), 7);
        assert_eq!(out_nonzero.vert.len(), 7);
        assert_eq!(out_evenodd.face.len(), 6);
        assert_eq!(out_nonzero.face.len(), 6);
    }

    fn square_o_test(mode: Mode) {
        let input = fill_input_from_string(spec_of("square_o_test", 0), mode);
        let out1 = delaunay_2d_calc(&input, CDT_INSIDE_WITH_HOLES);
        assert_eq!(out1.face.len(), 8);
        let out2 = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(out2.face.len(), 2);
    }

    fn fill_curve_letter_b_test(mode: Mode) {
        let mut input =
            fill_input_from_string(spec_of("fill_curve_letter_b_test", 0), mode);
        input.needed_ids = CDT_NO_ORIG_IDS;
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(out.vert.len(), 15);
        assert_eq!(out.edge.len(), 18);
        assert_eq!(out.face.len(), 2);
        for face in input.face.iter_mut() {
            face.reverse();
        }
        let out_reversed =
            delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(out_reversed.vert.len(), 15);
        assert_eq!(out_reversed.edge.len(), 18);
        assert_eq!(out_reversed.face.len(), 2);
    }

    fn fill_curve_degenerate_interior_faces_test(mode: Mode) {
        let grid_size = 10usize;
        let cells_num = grid_size - 1;
        let boundary_num = 4 * grid_size - 4;
        let interior_faces_num = cells_num * cells_num;
        let verts_num = boundary_num + 2 * interior_faces_num;
        let faces_num = 1 + interior_faces_num;
        let min = -0.5f64;
        let max = 0.5f64;
        let step = 1.0 / cells_num as f64;
        let mut verts: Vec<Pt> = Vec::with_capacity(verts_num);
        let mut faces: Vec<Vec<i32>> = vec![Vec::new(); faces_num];
        for i in 0..grid_size {
            verts.push(Pt::from_f64(min, min + i as f64 * step));
        }
        for i in 1..grid_size {
            verts.push(Pt::from_f64(min + i as f64 * step, max));
        }
        for i in 1..grid_size {
            verts.push(Pt::from_f64(max, max - i as f64 * step));
        }
        for i in 1..grid_size - 1 {
            verts.push(Pt::from_f64(max - i as f64 * step, min));
        }
        for i in 0..boundary_num {
            faces[0].push(i as i32);
        }
        let mut face_index = 1usize;
        for x in 0..cells_num {
            for y in 0..cells_num {
                let cx = min + (x as f64 + 0.5) * step;
                let cy = min + (y as f64 + 0.5) * step;
                let first_vert = verts.len();
                verts.push(Pt::from_f64(cx, cy));
                verts.push(Pt::from_f64(cx, cy));
                faces[face_index].push(first_vert as i32);
                faces[face_index].push(first_vert as i32 + 1);
                face_index += 1;
            }
        }
        assert_eq!(verts.len(), verts_num);
        assert_eq!(face_index, faces_num);
        let mut input = Input::new(mode);
        input.vert = verts;
        input.face = faces;
        input.epsilon = 0.00001;
        input.needed_ids = CDT_NO_ORIG_IDS;
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(out.vert.len(), 117);
        assert_eq!(out.edge.len(), 126);
        assert_eq!(out.face.len(), 10);
    }

    fn dissolve_pendant_edge_face_test(mode: Mode) {
        let mut input =
            fill_input_from_string(spec_of("dissolve_pendant_edge_face_test", 0), mode);
        input.needed_ids = CDT_NO_ORIG_IDS;
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(out.vert.len(), 8);
        assert_eq!(out.edge.len(), 10);
        assert_eq!(out.face.len(), 3);
    }

    fn stale_symedge_before_remove_faces_in_holes_test(mode: Mode) {
        let mut input = fill_input_from_string(
            spec_of("stale_symedge_before_remove_faces_in_holes_test", 0),
            mode,
        );
        input.needed_ids = CDT_NO_ORIG_IDS;
        let out = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(out.vert.len(), 12);
        assert_eq!(out.edge.len(), 18);
        assert_eq!(out.face.len(), 6);
    }

    fn fuzz_repro_minimize_test1(mode: Mode) {
        let mut input =
            fill_input_from_string(spec_of("fuzz_repro_minimize_test1", 0), mode);
        input.needed_ids = CDT_ORIG_FACES;
        let _out = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
    }

    fn fuzz_repro_minimize_test2(mode: Mode) {
        let mut input =
            fill_input_from_string(spec_of("fuzz_repro_minimize_test2", 0), mode);
        input.needed_ids = CDT_NO_ORIG_IDS;
        let _out = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
    }

    fn intersection_simple_edge_ids_test(mode: Mode) {
        let mut input =
            fill_input_from_string(spec_of("intersection_simple_edge_ids_test", 0), mode);
        input.needed_ids =
            CDT_ORIG_VERTS | CDT_ORIG_EDGES | CDT_INTERSECTED_EDGES | CDT_ORIG_FACES;
        let result = delaunay_2d_calc(&input, CDT_CONSTRAINTS);
        assert_eq!(result.intersected_edges_orig.len(), 5);
        assert!(output_vert_is_intersection_and_has_edge_input_ids(&result, 4, 0, 1));
    }

    fn intersection_squares_edge_ids_test(mode: Mode) {
        let mut input =
            fill_input_from_string(spec_of("intersection_squares_edge_ids_test", 0), mode);
        input.needed_ids =
            CDT_ORIG_VERTS | CDT_ORIG_EDGES | CDT_INTERSECTED_EDGES | CDT_ORIG_FACES;
        let result = delaunay_2d_calc(&input, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES);
        assert_eq!(result.intersected_edges_orig.len(), 10);
        assert!(output_vert_is_intersection_and_has_edge_input_ids(
            &result,
            8,
            result.face_edge_offset as i32 + 2,
            result.face_edge_offset as i32 + 4,
        ));
        assert!(output_vert_is_intersection_and_has_edge_input_ids(
            &result,
            9,
            result.face_edge_offset as i32 + 1,
            result.face_edge_offset as i32 + 7,
        ));
    }

    fn text_test(
        mode: Mode,
        arc_points_num: usize,
        lets_per_line_num: usize,
        lines_num: usize,
        otype: OutputType,
        needed_ids: u32,
        invert: bool,
    ) {
        // Base letter shape before arc points are inserted; the spec is
        // transcribed from the original test data.
        let b_before_arcs = "13 0 3\n  0.0 0.0\n  1.0 0.0\n  1.0 1.5\n  1.0 3.0\n  0.0 3.0\n  0.2 0.2\n  0.6 0.2\n  0.6 1.4\n  0.2 1.4\n  0.2 1.6\n  0.6 1.6\n  0.6 2.8\n  0.2 2.8\n  3 4 0 1 2\n  6 5 8 7\n  10 9 12 11\n  ";
        let b_in = fill_input_from_string(b_before_arcs, mode);
        let narcs = 4usize;
        let b_npts = b_in.vert.len() + narcs * arc_points_num;
        let b_nfaces = 3usize;
        let mut b_vert: Vec<Pt> = b_in.vert.clone();
        b_vert.resize(b_npts, Pt::from_f64(0.0, 0.0));
        let mut b_face: Vec<Vec<i32>> = b_in.face.clone();
        if arc_points_num > 0 {
            b_face[0].pop();
            for arc in 0..narcs {
                let (arc_origin_vert, arc_terminal_vert, ccw) = match arc {
                    0 => (1usize, 2usize, true),
                    1 => (2, 3, true),
                    2 => (7, 6, false),
                    _ => (11, 10, false),
                };
                let start_co = b_vert[arc_origin_vert].clone();
                let end_co = b_vert[arc_terminal_vert].clone();
                let center_co = Pt::from_rats(
                    start_co.x.add(&end_co.x).mul(&Rat::from_decimal("0.5")),
                    start_co.y.add(&end_co.y).mul(&Rat::from_decimal("0.5")),
                );
                assert_eq!(start_co.fx, end_co.fx);
                let radius = (end_co.fy - center_co.fy).abs();
                let angle_delta = std::f64::consts::PI / (arc_points_num + 1) as f64;
                let start_vert = b_in.vert.len() + arc * arc_points_num;
                let face_idx = if arc <= 1 { 0 } else { arc - 1 };
                for i in 0..arc_points_num {
                    let ang = if ccw {
                        (-std::f64::consts::FRAC_PI_2 + (i + 1) as f64 * angle_delta) as f32
                    } else {
                        (std::f64::consts::FRAC_PI_2 - (i + 1) as f64 * angle_delta) as f32
                    };
                    let delta = Pt::from_f64(
                        radius * ang.cos() as f64,
                        radius * ang.sin() as f64,
                    );
                    b_vert[start_vert + i] = center_co.add(&delta);
                    b_face[face_idx].push((start_vert + i) as i32);
                }
                if arc == 0 {
                    b_face[face_idx].push(arc_terminal_vert as i32);
                }
            }
        }

        let tot_instances = lets_per_line_num * lines_num;
        assert_eq!(b_nfaces, 3);
        let b_tot_face_verts: usize = b_face.iter().map(|f| f.len()).sum();
        let tot_face_verts = tot_instances * b_tot_face_verts + if invert { 4 } else { 0 };
        let tot_faces = tot_instances * b_nfaces + if invert { 1 } else { 0 };
        let mut vert: Vec<Pt> = vec![Pt::from_f64(0.0, 0.0); tot_face_verts];
        let mut face: Vec<Vec<i32>> = Vec::with_capacity(tot_faces);
        let mut cur_x = Rat::zero();
        let mut cur_y = Rat::zero();
        let delta_x = Rat::from_i64(2);
        let delta_y = Rat::from_decimal("3.25");
        let mut instance = 0usize;
        for _line in 0..lines_num {
            for _let in 0..lets_per_line_num {
                let co_offset = Pt::from_rats(cur_x.clone(), cur_y.clone());
                let in_v_offset = instance * b_vert.len();
                for (v, pt) in b_vert.iter().enumerate() {
                    vert[in_v_offset + v] = pt.add(&co_offset);
                }
                for f in 0..b_nfaces {
                    face.push(
                        b_face[f].iter().map(|&i| i + in_v_offset as i32).collect(),
                    );
                }
                cur_x = cur_x.add(&delta_x);
                instance += 1;
            }
            cur_y = cur_y.add(&delta_y);
            cur_x = Rat::zero();
        }
        if invert {
            for f in face.iter_mut().take(tot_faces - 1) {
                f.reverse();
            }
            let margin = Rat::from_decimal("0.25");
            let xmin = margin.neg();
            let ymin = margin.neg();
            let xmax = Rat::from_i64(lets_per_line_num as i64)
                .mul(&delta_x)
                .add(&margin);
            let ymax = Rat::from_i64(lines_num as i64).mul(&delta_y).add(&margin);
            let rect_base = tot_face_verts - 4;
            vert[rect_base] = Pt::from_rats(xmin.clone(), ymin.clone());
            vert[rect_base + 1] = Pt::from_rats(xmax.clone(), ymin);
            vert[rect_base + 2] = Pt::from_rats(xmax, ymax.clone());
            vert[rect_base + 3] = Pt::from_rats(xmin, ymax);
            face.push(vec![
                rect_base as i32,
                rect_base as i32 + 1,
                rect_base as i32 + 2,
                rect_base as i32 + 3,
            ]);
        }

        let mut input = Input::new(mode);
        input.vert = vert;
        input.face = face;
        input.epsilon = b_in.epsilon;
        input.needed_ids = needed_ids;
        let out = delaunay_2d_calc(&input, otype);
        if needed_ids == 0 {
            assert_eq!(out.vert_orig.len(), 0);
            assert_eq!(out.edge_orig.len(), 0);
            assert_eq!(out.face_orig.len(), 0);
        }
    }

    struct Rng {
        x: u64,
    }

    impl Rng {
        fn new(seed: u32) -> Self {
            Rng { x: ((seed as u64) << 16) | 0x330e }
        }
        fn step(&mut self) {
            self.x = (self.x.wrapping_mul(0x5deece66d).wrapping_add(0xb))
                & 0x0000_ffff_ffff_ffff;
        }
        fn get_int32(&mut self) -> i32 {
            self.step();
            (self.x >> 17) as i32
        }
        fn get_double(&mut self) -> f64 {
            self.get_int32() as f64 / 2147483648.0
        }
    }

    fn rand_delaunay_test(
        mode: Mode,
        test_kind: i32,
        start_lg_size: i32,
        max_lg_size: i32,
        reps_per_size: i32,
        param: f64,
        otype: OutputType,
    ) {
        let mut rng = Rng::new(0);
        for lg_size in start_lg_size..=max_lg_size {
            let size = 1usize << lg_size;
            if size == 1 && test_kind != RANDOM_PTS {
                continue;
            }
            for _rep in 0..reps_per_size {
                let (npts, nedges, nfaces) = match test_kind {
                    RANDOM_PTS => (size, 0, 0),
                    RANDOM_SEGS => (size, size - 1, 0),
                    RANDOM_POLY => (size, size, 0),
                    RANDOM_TILTED_GRID => (size * size, 2 * size, 0),
                    RANDOM_CIRCLE => (size, 0, 1),
                    RANDOM_TRI_BETWEEN_CIRCLES => (3 * size, 0, size),
                    _ => return,
                };
                let mut vert: Vec<Pt> = vec![Pt::from_f64(0.0, 0.0); npts];
                let mut edge: Vec<(i32, i32)> = vec![(0, 0); nedges];
                let mut face: Vec<Vec<i32>> = Vec::new();
                match test_kind {
                    RANDOM_PTS | RANDOM_SEGS | RANDOM_POLY => {
                        for i in 0..size {
                            let x = rng.get_double();
                            let y = rng.get_double();
                            vert[i] = Pt::from_f64(x, y);
                            if test_kind != RANDOM_PTS && i > 0 {
                                edge[i - 1] = (i as i32 - 1, i as i32);
                            }
                        }
                        if test_kind == RANDOM_POLY {
                            edge[size - 1] = (size as i32 - 1, 0);
                        }
                    }
                    RANDOM_TILTED_GRID => {
                        for i in 0..size {
                            for j in 0..size {
                                vert[i * size + j] =
                                    Pt::from_f64(i as f64 * param + j as f64, i as f64);
                            }
                        }
                        for i in 0..size {
                            edge[i] = ((i * size) as i32, (i * size + size - 1) as i32);
                            edge[size + i] =
                                (i as i32, ((size - 1) * size + i) as i32);
                        }
                    }
                    RANDOM_CIRCLE => {
                        let start_angle = rng.get_double() * 2.0 * std::f64::consts::PI;
                        let angle_delta = 2.0 * std::f64::consts::PI / size as f64;
                        let mut indices = Vec::with_capacity(size);
                        for i in 0..size {
                            let ang = start_angle + i as f64 * angle_delta;
                            vert[i] = Pt::from_f64(ang.cos(), ang.sin());
                            indices.push(i as i32);
                        }
                        face.push(indices);
                    }
                    RANDOM_TRI_BETWEEN_CIRCLES => {
                        for i in 0..size {
                            let angle1 = rng.get_double() * 2.0 * std::f64::consts::PI;
                            let angle2 = rng.get_double() * 2.0 * std::f64::consts::PI;
                            let angle3 = rng.get_double() * 2.0 * std::f64::consts::PI;
                            let ia = 3 * i;
                            let ib = 3 * i + 1;
                            let ic = 3 * i + 2;
                            vert[ia] = Pt::from_f64(angle1.cos(), angle1.sin());
                            vert[ib] = Pt::from_f64(angle2.cos(), angle2.sin());
                            vert[ic] = Pt::from_f64(
                                param * angle3.cos(),
                                param * angle3.sin(),
                            );
                            let orient =
                                orient_sign(&vert[ia], &vert[ib], &vert[ic]);
                            if orient >= 0 {
                                face.push(vec![ia as i32, ib as i32, ic as i32]);
                            } else {
                                face.push(vec![ia as i32, ic as i32, ib as i32]);
                            }
                        }
                    }
                    _ => return,
                }
                let _ = nfaces;
                let mut input = Input::new(mode);
                input.vert = vert;
                input.edge = edge;
                input.face = face;
                input.needed_ids = need_vef_ids;
                let out = delaunay_2d_calc(&input, otype);
                assert_ne!(out.vert.len(), 0);
            }
        }
    }
    fn spec_of(name: &str, index: usize) -> &'static str {
        match (name, index) {
            ("onept_test", 0) => r#"1 0 0
  0.0 0.0
  "#,
            ("twopt_test", 0) => r#"2 0 0
  0.0 -0.75
  0.0 0.75
  "#,
            ("threept_test", 0) => r#"3 0 0
  -0.1 -0.75
  0.1 0.75
  0.5 0.5
  "#,
            ("mixedpts_test", 0) => r#"4 3 0
  0.0 0.0
  -0.5 -0.5
  -0.4 -0.25
  -0.3 0.8
  0 1
  1 2
  2 3
  "#,
            ("quad0_test", 0) => r#"4 0 0
  0.0 1.0
  1.0 0.0
  2.0 0.1
  2.25 0.5
  "#,
            ("quad1_test", 0) => r#"4 0 0
  0.0 0.0
  0.9 -1.0
  2.0 0.0
  0.9 3.0
  "#,
            ("quad2_test", 0) => r#"4 0 0
  0.5 0.0
  0.15 0.2
  0.3 0.4
  .45 0.35
  "#,
            ("quad3_test", 0) => r#"4 0 0
  0.5 0.0
  0.0 0.0
  0.3 0.4
  .45 0.35
  "#,
            ("quad4_test", 0) => r#"4 0 0
  1.0 1.0
  0.0 0.0
  1.0 -3.0
  0.0 1.0
  "#,
            ("lineinsquare_test", 0) => r#"6 1 1
  -0.5 -0.5
  0.5 -0.5
  -0.5 0.5
  0.5 0.5
  -0.25 0.0
  0.25 0.0
  4 5
  0 1 3 2
  "#,
            ("lineholeinsquare_test", 0) => r#"10 1 2
  -0.5 -0.5
  0.5 -0.5
  -0.5 0.5
  0.5 0.5
  -0.25 0.0
  0.25 0.0
  -0.4 -0.4
  0.4 -0.4
  0.4 -0.3
  -0.4 -0.3
  4 5
  0 1 3 2
  6 7 8 9
  "#,
            ("nestedholes_test", 0) => r#"12 0 3
  -0.5 -0.5
  0.5 -0.5
  -0.5 0.5
  0.5 0.5
  -0.4 -0.4
  0.4 -0.4
  0.4 0.4
  -0.4 0.4
  -0.2 -0.2
  0.2 -0.2
  0.2 0.2
  -0.2 0.2
  0 1 3 2
  4 7 6 5
  8 9 10 11
  "#,
            ("even_odd_nested_holes_deep_test", 0) => r#"20 0 5
  -0.5 -0.5
  0.5 -0.5
  0.5 0.5
  -0.5 0.5
  -0.4 -0.4
  0.4 -0.4
  0.4 0.4
  -0.4 0.4
  -0.3 -0.3
  0.3 -0.3
  0.3 0.3
  -0.3 0.3
  -0.2 -0.2
  0.2 -0.2
  0.2 0.2
  -0.2 0.2
  -0.1 -0.1
  0.1 -0.1
  0.1 0.1
  -0.1 0.1
  0 1 2 3
  4 5 6 7
  8 9 10 11
  12 13 14 15
  16 17 18 19
  "#,
            ("even_odd_boundary_disagreement_test", 0) => r#"8 0 2
  0 0
  4 0
  4 2
  0 2
  1 0
  3 0
  3 1
  1 1
  0 1 2 3
  4 5 6 7
  "#,
            ("even_odd_coincident_polygons_needed_ids_stable_test", 0) => r#"8 0 3
  0.0 0.0
  4.0 0.0
  4.0 4.0
  0.0 4.0
  1.0 1.0
  3.0 1.0
  3.0 3.0
  1.0 3.0
  0 1 2 3
  4 5 6 7
  4 5 6 7
  "#,
            ("cw_orig_face_ids_test", 0) => r#"8 0 2
  0.0 0.0
  4.0 0.0
  4.0 4.0
  0.0 4.0
  1.0 1.0
  1.0 3.0
  3.0 3.0
  3.0 1.0
  0 1 2 3
  4 5 6 7
  "#,
            ("looping_back_2x_test", 0) => r#"6 0 1
  1.0 0.0
  0.5 1.0
  -0.5 1.0
  -1.0 0.0
  -0.5 -1.0
  0.5 -1.0
  0 1 2 3 4 5 0 1 2 3 4 5
  "#,
            ("looping_back_3x_test", 0) => r#"6 0 1
  1.0 0.0
  0.5 1.0
  -0.5 1.0
  -1.0 0.0
  -0.5 -1.0
  0.5 -1.0
  0 1 2 3 4 5 0 1 2 3 4 5 0 1 2 3 4 5
  "#,
            ("looping_back_hole_2x_test", 0) => r#"10 0 2
  -2.0 -2.0
  2.0 -2.0
  2.0 2.0
  -2.0 2.0
  1.0 0.0
  0.5 1.0
  -0.5 1.0
  -1.0 0.0
  -0.5 -1.0
  0.5 -1.0
  0 1 2 3
  4 5 6 7 8 9 4 5 6 7 8 9
  "#,
            ("looping_back_hole_3x_test", 0) => r#"10 0 2
  -2.0 -2.0
  2.0 -2.0
  2.0 2.0
  -2.0 2.0
  1.0 0.0
  0.5 1.0
  -0.5 1.0
  -1.0 0.0
  -0.5 -1.0
  0.5 -1.0
  0 1 2 3
  4 5 6 7 8 9 4 5 6 7 8 9 4 5 6 7 8 9
  "#,
            ("disjoint_polys_in_large_hull_test", 0) => r#"6 0 2
  0.0 0.0
  1.0 0.0
  0.5 1.0
  3.0 0.0
  4.0 0.0
  3.5 1.0
  0 1 2
  3 4 5
  "#,
            ("nonzero_winding_test", 0) => r#"8 0 2
  0.0 0.0
  1.0 0.0
  1.0 1.0
  0.0 1.0
  0.5 0.5
  1.5 0.5
  1.5 1.5
  0.5 1.5
  0 1 2 3
  4 5 6 7
  "#,
            ("nonzero_winding_nested_test", 0) => r#"8 0 2
  0.0 0.0
  2.0 0.0
  2.0 2.0
  0.0 2.0
  0.5 0.5
  0.5 1.5
  1.5 1.5
  1.5 0.5
  0 1 2 3
  4 5 6 7
  "#,
            ("nonzero_winding_nested_test", 1) => r#"8 0 2
  0.0 0.0
  2.0 0.0
  2.0 2.0
  0.0 2.0
  0.5 0.5
  1.5 0.5
  1.5 1.5
  0.5 1.5
  0 1 2 3
  4 5 6 7
  "#,
            ("nonzero_winding_nested_union_test", 0) => r#"16 0 4
  0.0 0.0
  4.0 0.0
  4.0 4.0
  0.0 4.0
  0.5 0.5
  0.5 3.5
  3.5 3.5
  3.5 0.5
  1.0 1.0
  2.5 1.0
  2.5 2.5
  1.0 2.5
  1.5 1.5
  3.0 1.5
  3.0 3.0
  1.5 3.0
  0 1 2 3
  4 5 6 7
  8 9 10 11
  12 13 14 15
  "#,
            ("nonzero_winding_multi_face_edge_test", 0) => r#"8 0 3
  0.0 0.0
  3.0 0.0
  3.0 1.0
  0.0 1.0
  3.0 2.0
  0.0 2.0
  3.0 3.0
  0.0 3.0
  0 1 2 3
  0 1 4 5
  0 1 6 7
  "#,
            ("nonzero_winding_multi_face_edge_mixed_test", 0) => r#"8 0 3
  0.0 0.0
  3.0 0.0
  3.0 1.0
  0.0 1.0
  3.0 2.0
  0.0 2.0
  3.0 3.0
  0.0 3.0
  0 1 2 3
  5 4 1 0
  0 1 6 7
  "#,
            ("nonzero_winding_cancel_to_zero_test", 0) => r#"10 0 4
  0.0 0.0
  3.0 0.0
  3.0 1.0
  0.0 1.0
  3.0 2.0
  0.0 2.0
  3.0 3.0
  0.0 3.0
  3.0 4.0
  0.0 4.0
  0 1 2 3
  0 1 4 5
  7 6 1 0
  9 8 1 0
  "#,
            ("nonzero_winding_high_count_test", 0) => r#"14 0 6
  0.0 0.0
  3.0 0.0
  3.0 1.0
  0.0 1.0
  3.0 2.0
  0.0 2.0
  3.0 3.0
  0.0 3.0
  3.0 4.0
  0.0 4.0
  3.0 5.0
  0.0 5.0
  3.0 6.0
  0.0 6.0
  0 1 2 3
  0 1 4 5
  0 1 6 7
  0 1 8 9
  0 1 10 11
  0 1 12 13
  "#,
            ("nonzero_winding_fan_test", 0) => r#"5 0 4
  0.0 0.0
  2.0 0.0
  0.0 2.0
  -2.0 0.0
  0.0 -2.0
  0 1 2
  0 2 3
  0 3 4
  0 4 1
  "#,
            ("nonzero_winding_edge_split_test", 0) => r#"8 0 2
  0.0 1.0
  2.0 1.0
  2.0 -1.0
  0.0 -1.0
  0.5 2.0
  1.5 2.0
  1.5 -2.0
  0.5 -2.0
  0 1 2 3
  4 5 6 7
  "#,
            ("nonzero_winding_self_intersect_test", 0) => r#"4 0 1
  -1.0 -1.0
  1.0 1.0
  -1.0 1.0
  1.0 -1.0
  0 1 2 3
  "#,
            ("nonzero_winding_deep_nest_test", 0) => r#"20 0 5
  0.0 0.0
  10.0 0.0
  10.0 10.0
  0.0 10.0
  1.0 1.0
  1.0 9.0
  9.0 9.0
  9.0 1.0
  2.0 2.0
  8.0 2.0
  8.0 8.0
  2.0 8.0
  3.0 3.0
  3.0 7.0
  7.0 7.0
  7.0 3.0
  4.0 4.0
  6.0 4.0
  6.0 6.0
  4.0 6.0
  0 1 2 3
  4 5 6 7
  8 9 10 11
  12 13 14 15
  16 17 18 19
  "#,
            ("nonzero_winding_shared_subsegment_test", 0) => r#"12 0 3
  0.0 0.0
  4.0 0.0
  4.0 1.0
  0.0 1.0
  1.0 0.0
  3.0 0.0
  3.0 2.0
  1.0 2.0
  2.0 0.0
  5.0 0.0
  5.0 1.0
  2.0 1.0
  0 1 2 3
  4 5 6 7
  8 9 10 11
  "#,
            ("nonzero_winding_island_in_hole_test", 0) => r#"12 0 3
  0.0 0.0
  6.0 0.0
  6.0 6.0
  0.0 6.0
  1.0 1.0
  1.0 5.0
  5.0 5.0
  5.0 1.0
  2.0 2.0
  4.0 2.0
  4.0 4.0
  2.0 4.0
  0 1 2 3
  4 5 6 7
  8 9 10 11
  "#,
            ("nonzero_winding_coincident_verts_test", 0) => r#"6 0 2
  0.0 0.0
  2.0 0.0
  1.0 1.0
  0.0 0.0
  2.0 0.0
  1.0 -1.0
  0 1 2
  3 4 5
  "#,
            ("nonzero_winding_many_crossings_test", 0) => r#"20 0 5
  0.0 0.0
  1.0 0.0
  1.0 2.0
  0.0 2.0
  2.0 0.0
  2.0 2.0
  3.0 2.0
  3.0 0.0
  4.0 0.0
  5.0 0.0
  5.0 2.0
  4.0 2.0
  6.0 0.0
  6.0 2.0
  7.0 2.0
  7.0 0.0
  8.0 0.0
  9.0 0.0
  9.0 2.0
  8.0 2.0
  0 1 2 3
  4 5 6 7
  8 9 10 11
  12 13 14 15
  16 17 18 19
  "#,
            ("nonzero_winding_negative_only_test", 0) => r#"8 0 3
  0.0 0.0
  3.0 0.0
  3.0 1.0
  0.0 1.0
  3.0 2.0
  0.0 2.0
  3.0 3.0
  0.0 3.0
  3 2 1 0
  5 4 1 0
  7 6 1 0
  "#,
            ("nonzero_winding_tjunction_test", 0) => r#"8 0 2
  0.0 2.0
  4.0 2.0
  4.0 0.0
  0.0 0.0
  1.0 1.0
  3.0 1.0
  3.0 0.0
  1.0 0.0
  0 1 2 3
  4 5 6 7
  "#,
            ("nonzero_winding_exact_shared_edge_test", 0) => r#"5 0 3
  0.0 0.0
  2.0 0.0
  1.0 2.0
  1.0 -2.0
  1.0 1.0
  0 1 2
  0 1 4
  0 1 3
  "#,
            ("nonzero_winding_concave_outer_test", 0) => r#"6 0 1
  0 0
  5 1
  10 0
  7 4
  5 9
  3 4
  0 1 2 3 4 5
  "#,
            ("crosssegs_test", 0) => r#"4 2 0
  -0.5 0.0
  0.5 0.0
  -0.4 -0.5
  0.4 0.5
  0 1
  2 3
  "#,
            ("cutacrosstri_test", 0) => r#"5 1 1
  0.0 0.0
  1.0 0.0
  0.0 1.0
  0.0 0.5
  0.5 0.5
  3 4
  0 1 2
  "#,
            ("diamondcross_test", 0) => r#"7 5 0
  0.0 0.0
  1.0 3.0
  2.0 0.0
  1.0 -3.0
  0.0 0.0
  1.0 -3.0
  1.0 3.0
  0 1
  1 2
  2 3
  3 4
  5 6
  "#,
            ("twodiamondscross_test", 0) => r#"12 9 0
  0.0 0.0
  1.0 2.0
  2.0 0.0
  1.0 -2.0
  0.0 0.0
  3.0 0.0
  4.0 2.0
  5.0 0.0
  4.0 -2.0
  3.0 0.0
  0.0 0.0
  5.0 0.0
  0 1
  1 2
  2 3
  3 4
  5 6
  6 7
  7 8
  8 9
  10 11
  "#,
            ("manycross_test", 0) => r#"27 21 0
  0.0 0.0
  6.0 9.0
  15.0 18.0
  35.0 13.0
  43.0 18.0
  57.0 12.0
  69.0 10.0
  78.0 0.0
  91.0 0.0
  107.0 22.0
  123.0 0.0
  0.0 0.0
  10.0 -14.0
  35.0 -8.0
  43.0 -12.0
  64.0 -13.0
  78.0 0.0
  91.0 0.0
  102.0 -9.0
  116.0 -9.0
  123.0 0.0
  43.0 18.0
  43.0 -12.0
  107.0 22.0
  102.0 -9.0
  0.0 0.0
  123.0 0.0
  0 1
  1 2
  2 3
  3 4
  4 5
  5 6
  6 7
  7 8
  8 9
  9 10
  11 12
  12 13
  13 14
  14 15
  15 16
  17 18
  18 19
  19 20
  21 22
  23 24
  25 26
  "#,
            ("twoface_test", 0) => r#"6 0 2
  0.0 0.0
  1.0 0.0
  0.5 1.0
  1.1 1.0
  1.1 0.0
  1.6 1.0
  0 1 2
  3 4 5
  "#,
            ("twoface2_test", 0) => r#"6 0 2
  0.0 0.0
  4.0 4.0
  -4.0 2.0
  3.0 0.0
  3.0 6.0
  -1.0 2.0
  0 1 2
  3 4 5
  "#,
            ("overlapfaces_test", 0) => r#"12 0 3
  0.0 0.0
  1.0 0.0
  1.0 1.0
  0.0 1.0
  0.5 0.5
  1.5 0.5
  1.5 1.3
  0.5 1.3
  0.1 0.1
  0.3 0.1
  0.3 0.3
  0.1 0.3
  0 1 2 3
  4 5 6 7
  8 9 10 11
  "#,
            ("twosquaresoverlap_test", 0) => r#"8 0 2
  1.0 -1.0
  -1.0 -1.0
  -1.0 1.0
  1.0 1.0
  -1.5 1.5
  0.5 1.5
  0.5 -0.5
  -1.5 -0.5
  7 6 5 4
  3 2 1 0
  "#,
            ("twofaceedgeoverlap_test", 0) => r#"6 0 2
  5.657 0.0
  -1.414 -5.831
  0.0 0.0
  5.657 0.0
  -2.121 -2.915
  0.0 0.0
  2 1 0
  5 4 3
  "#,
            ("triintri_test", 0) => r#"6 0 2
  -5.65685 0.0
  1.41421 -5.83095
  0.0 0.0
  -2.47487 -1.45774
  -0.707107 -2.91548
  -1.06066 -1.45774
  0 1 2
  3 4 5
  "#,
            ("diamondinsquare_test", 0) => r#"8 0 2
  0.0 0.0
  1.0 0.0
  1.0 1.0
  0.0 1.0
  0.14644660940672627 0.5
  0.5 0.14644660940672627
  0.8535533905932737 0.5
  0.5 0.8535533905932737
  0 1 2 3
  4 5 6 7
  "#,
            ("diamondinsquarewire_test", 0) => r#"8 8 0
  0.0 0.0
  1.0 0.0
  1.0 1.0
  0.0 1.0
  0.14644660940672627 0.5
  0.5 0.14644660940672627
  0.8535533905932737 0.5
  0.5 0.8535533905932737
  0 1
  1 2
  2 3
  3 0
  4 5
  5 6
  6 7
  7 4
  "#,
            ("repeatedge_test", 0) => r#"5 3 0
  0.0 0.0
  0.0 1.0
  1.0 1.1
  0.5 -0.5
  0.5 2.5
  0 1
  2 3
  2 3
  "#,
            ("repeattri_test", 0) => r#"3 0 2
  0.0 0.0
  1.0 0.0
  0.5 1.0
  0 1 2
  0 1 2
  "#,
            ("shared_split_boundary_test", 0) => r#"7 0 2
  0.0 0.0
  1.0 0.0
  1.0 0.5
  1.0 1.0
  0.0 1.0
  2.0 0.0
  2.0 1.0
  0 1 2 3 4
  1 5 6 3 2
  "#,
            ("square_o_test", 0) => r#"8 0 2
  0.0 0.0
  1.0 0.0
  1.0 1.0
  0.0 1.0
  0.2 0.2
  0.2 0.8
  0.8 0.8
  0.8 0.2
  0 1 2 3
  4 5 6 7
  "#,
            ("fill_curve_letter_b_test", 0) => r#"15 0 3
  0.0 1.0
  0.4 1.0
  0.55 0.75
  0.45 0.5
  0.6 0.25
  0.4 0.0
  0.0 0.0
  0.15 0.6
  0.4 0.6
  0.4 0.9
  0.15 0.9
  0.15 0.1
  0.45 0.1
  0.45 0.4
  0.15 0.4
  0 1 2 3 4 5 6
  7 8 9 10
  11 12 13 14
  "#,
            ("dissolve_pendant_edge_face_test", 0) => r#"8 0 1
  -0.5 0.3
  -0.5 0.4
  -0.1 0.5
  0.5 0.2
  0.5 -0.4
  0.5 -0.5
  0.44 -0.2
  0.44 -0.1
  0 1 2 3 4 5
  "#,
            ("stale_symedge_before_remove_faces_in_holes_test", 0) => r#"9 0 1
  0.7 1.0
  -1.0 -0.66667
  0.7 -1.0
  -1.0 1.0
  1.0 1.0
  -1.0 -0.66667
  0.3 -0.3
  0.0 -0.3
  0.0 0.0
  0 1 2 3 4 5 6
  "#,
            ("fuzz_repro_minimize_test1", 0) => r#"9 0 1
  0.16514 -0.823874
  0.349776 0.174872
  -0.528584 0.489292
  0.916708 0.728511
  -0.85114 0.07962
  -0.23437 -0.996308
  0.433229 -0.892684
  -0.957911 0.517122
  0.257921 0.862028
  0 1 0 3 4
  "#,
            ("fuzz_repro_minimize_test2", 0) => r#"9 0 1
  -0.255233 0.780605
  0.789803 0.974262
  -0.78598 -0.701386
  0.871088 0.566743
  0.752273 -0.476301
  -0.747342 0.0773856
  -0.3056 -0.229194
  -0.260009 -0.0515187
  0.459831 0.861793
  0 1 2 3 4
  "#,
            ("intersection_simple_edge_ids_test", 0) => r#"4 2 0
  0.0 0.0
  2.0 2.0
  0.0 2.0
  2.0 0.0
  0 1
  2 3
  "#,
            ("intersection_squares_edge_ids_test", 0) => r#"8 0 2
  0.0 0.0
  1.0 0.0
  1.0 1.0
  0.0 1.0
  0.2 0.2
  0.2 1.2
  1.2 1.2
  1.2 0.2
  0 1 2 3
  4 5 6 7
  "#,
            _ => panic!("unknown spec {name} {index}"),
        }
    }
    #[test]
    fn delaunay_d_empty() {
        empty_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_one_pt() {
        onept_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_two_pt() {
        twopt_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_three_pt() {
        threept_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_mixed_pts() {
        mixedpts_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_quad0() {
        quad0_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_quad1() {
        quad1_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_quad2() {
        quad2_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_quad3() {
        quad3_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_quad4() {
        quad4_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_line_in_square() {
        lineinsquare_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_line_hole_in_square() {
        lineholeinsquare_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_nested_holes() {
        nestedholes_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_even_odd_nested_holes_deep() {
        even_odd_nested_holes_deep_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_even_odd_boundary_disagreement() {
        even_odd_boundary_disagreement_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_even_odd_coincident_polygons_need_ids_stable() {
        even_odd_coincident_polygons_needed_ids_stable_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_cw_orig_face_ids() {
        cw_orig_face_ids_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding() {
        nonzero_winding_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_nested() {
        nonzero_winding_nested_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_nested_union() {
        nonzero_winding_nested_union_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_multi_face_edge() {
        nonzero_winding_multi_face_edge_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_multi_face_edge_mixed() {
        nonzero_winding_multi_face_edge_mixed_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_cancel_to_zero() {
        nonzero_winding_cancel_to_zero_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_high_count() {
        nonzero_winding_high_count_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_fan() {
        nonzero_winding_fan_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_edge_split() {
        nonzero_winding_edge_split_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_self_intersect() {
        nonzero_winding_self_intersect_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_deep_nest() {
        nonzero_winding_deep_nest_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_shared_subsegment() {
        nonzero_winding_shared_subsegment_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_island_in_hole() {
        nonzero_winding_island_in_hole_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_coincident_verts() {
        nonzero_winding_coincident_verts_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_many_crossings() {
        nonzero_winding_many_crossings_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_negative_only() {
        nonzero_winding_negative_only_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_t_junction() {
        nonzero_winding_tjunction_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_exact_shared_edge() {
        nonzero_winding_exact_shared_edge_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_non_zero_winding_concave_outer() {
        nonzero_winding_concave_outer_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_cross_segs() {
        crosssegs_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_cut_across_tri() {
        cutacrosstri_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_diamond_cross() {
        diamondcross_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_two_diamonds_cross() {
        twodiamondscross_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_many_cross() {
        manycross_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_two_face() {
        twoface_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_two_face2() {
        twoface2_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_overlap_faces() {
        overlapfaces_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_two_squares_overlap() {
        twosquaresoverlap_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_two_face_edge_overlap() {
        twofaceedgeoverlap_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_tri_in_tri() {
        triintri_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_diamond_in_square() {
        diamondinsquare_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_diamond_in_square_wire() {
        diamondinsquarewire_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_looping_back2x() {
        looping_back_2x_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_looping_back3x() {
        looping_back_3x_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_looping_back_hole2x() {
        looping_back_hole_2x_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_looping_back_hole3x() {
        looping_back_hole_3x_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_disjoint_polys_in_large_hull() {
        disjoint_polys_in_large_hull_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_repeat_edge() {
        repeatedge_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_repeat_tri() {
        repeattri_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_shared_split_boundary() {
        shared_split_boundary_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_square_o() {
        square_o_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_fill_curve_letter_b() {
        fill_curve_letter_b_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_fill_curve_degenerate_interior_faces() {
        fill_curve_degenerate_interior_faces_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_dissolve_pendant_edge_face() {
        dissolve_pendant_edge_face_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_stale_symedge_before_remove_faces_in_holes() {
        stale_symedge_before_remove_faces_in_holes_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_fuzz_repro_minimize1() {
        fuzz_repro_minimize_test1(Mode::Double);
    }

    #[test]
    fn delaunay_d_fuzz_repro_minimize2() {
        fuzz_repro_minimize_test2(Mode::Double);
    }

    #[test]
    fn delaunay_d_intersection_simple_edge_ids() {
        intersection_simple_edge_ids_test(Mode::Double);
    }

    #[test]
    fn delaunay_d_intersection_squares_edge_ids() {
        intersection_squares_edge_ids_test(Mode::Double);
    }

    #[test]
    fn delaunay_m_empty() {
        empty_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_one_pt() {
        onept_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_two_pt() {
        twopt_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_three_pt() {
        threept_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_mixed_pts() {
        mixedpts_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_quad0() {
        quad0_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_quad1() {
        quad1_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_quad2() {
        quad2_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_quad3() {
        quad3_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_quad4() {
        quad4_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_line_in_square() {
        lineinsquare_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_disjoint_polys_in_large_hull() {
        disjoint_polys_in_large_hull_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_line_hole_in_square() {
        lineholeinsquare_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_nested_holes() {
        nestedholes_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_even_odd_nested_holes_deep() {
        even_odd_nested_holes_deep_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_even_odd_boundary_disagreement() {
        even_odd_boundary_disagreement_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_even_odd_coincident_polygons_need_ids_stable() {
        even_odd_coincident_polygons_needed_ids_stable_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_cw_orig_face_ids() {
        cw_orig_face_ids_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding() {
        nonzero_winding_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_nested() {
        nonzero_winding_nested_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_nested_union() {
        nonzero_winding_nested_union_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_multi_face_edge() {
        nonzero_winding_multi_face_edge_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_multi_face_edge_mixed() {
        nonzero_winding_multi_face_edge_mixed_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_cancel_to_zero() {
        nonzero_winding_cancel_to_zero_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_high_count() {
        nonzero_winding_high_count_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_fan() {
        nonzero_winding_fan_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_edge_split() {
        nonzero_winding_edge_split_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_self_intersect() {
        nonzero_winding_self_intersect_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_deep_nest() {
        nonzero_winding_deep_nest_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_shared_subsegment() {
        nonzero_winding_shared_subsegment_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_island_in_hole() {
        nonzero_winding_island_in_hole_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_coincident_verts() {
        nonzero_winding_coincident_verts_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_many_crossings() {
        nonzero_winding_many_crossings_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_negative_only() {
        nonzero_winding_negative_only_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_t_junction() {
        nonzero_winding_tjunction_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_exact_shared_edge() {
        nonzero_winding_exact_shared_edge_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_non_zero_winding_concave_outer() {
        nonzero_winding_concave_outer_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_cross_segs() {
        crosssegs_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_cut_across_tri() {
        cutacrosstri_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_diamond_cross() {
        diamondcross_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_two_diamonds_cross() {
        twodiamondscross_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_many_cross() {
        manycross_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_two_face() {
        twoface_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_two_face2() {
        twoface2_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_overlap_faces() {
        overlapfaces_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_two_squares_overlap() {
        twosquaresoverlap_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_two_face_edge_overlap() {
        twofaceedgeoverlap_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_tri_in_tri() {
        triintri_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_diamond_in_square() {
        diamondinsquare_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_diamond_in_square_wire() {
        diamondinsquarewire_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_looping_back2x() {
        looping_back_2x_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_looping_back3x() {
        looping_back_3x_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_looping_back_hole2x() {
        looping_back_hole_2x_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_looping_back_hole3x() {
        looping_back_hole_3x_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_repeat_edge() {
        repeatedge_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_repeat_tri() {
        repeattri_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_shared_split_boundary() {
        shared_split_boundary_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_intersection_simple_edge_ids() {
        intersection_simple_edge_ids_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_intersection_squares_edge_ids() {
        intersection_squares_edge_ids_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_m_fill_curve_letter_b() {
        fill_curve_letter_b_test(Mode::Mpq);
    }

    #[test]
    fn delaunay_d_text_b1() {
        text_test(Mode::Double, 1, 1, 1, CDT_INSIDE_WITH_HOLES, need_vef_ids, false);
    }

    #[test]
    fn delaunay_d_text_b10() {
        text_test(Mode::Double, 10, 1, 1, CDT_INSIDE_WITH_HOLES, need_vef_ids, false);
    }

    #[test]
    fn delaunay_d_text_b10_noids() {
        text_test(Mode::Double, 10, 1, 1, CDT_INSIDE_WITH_HOLES, CDT_NO_ORIG_IDS, false);
    }

    #[test]
    fn delaunay_d_text_b10_inside() {
        text_test(Mode::Double, 10, 1, 1, CDT_INSIDE, need_vef_ids, false);
    }

    #[test]
    fn delaunay_d_text_b10_inside_noids() {
        text_test(Mode::Double, 10, 1, 1, CDT_INSIDE, CDT_NO_ORIG_IDS, false);
    }

    #[test]
    fn delaunay_d_text_b10_constraints() {
        text_test(Mode::Double, 10, 1, 1, CDT_CONSTRAINTS, need_vef_ids, false);
    }

    #[test]
    fn delaunay_d_text_b10_constraints_noids() {
        text_test(Mode::Double, 10, 1, 1, CDT_CONSTRAINTS, CDT_NO_ORIG_IDS, false);
    }

    #[test]
    fn delaunay_d_text_b10_constraints_valid_bmesh() {
        text_test(Mode::Double, 10, 1, 1, CDT_CONSTRAINTS_VALID_BMESH, need_vef_ids, false);
    }

    #[test]
    fn delaunay_d_text_b10_constraints_valid_bmesh_noids() {
        text_test(Mode::Double, 10, 1, 1, CDT_CONSTRAINTS_VALID_BMESH, CDT_NO_ORIG_IDS, false);
    }

    #[test]
    fn delaunay_d_text_b10_constraints_valid_bmesh_with_holes() {
        text_test(Mode::Double, 10, 1, 1, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES, need_vef_ids, false);
    }

    #[test]
    fn delaunay_d_text_b10_constraints_valid_bmesh_with_holes_noids() {
        text_test(Mode::Double, 10, 1, 1, CDT_CONSTRAINTS_VALID_BMESH_WITH_HOLES, CDT_NO_ORIG_IDS, false);
    }

    #[test]
    fn delaunay_d_text_b200() {
        text_test(Mode::Double, 200, 1, 1, CDT_INSIDE_WITH_HOLES, need_vef_ids, false);
    }

    #[test]
    fn delaunay_d_text_b10_10_10() {
        text_test(Mode::Double, 10, 10, 10, CDT_INSIDE_WITH_HOLES, need_vef_ids, false);
    }

    #[test]
    fn delaunay_d_text_b10_10_10_noids() {
        text_test(Mode::Double, 10, 10, 10, CDT_INSIDE_WITH_HOLES, CDT_NO_ORIG_IDS, false);
    }

    #[test]
    fn delaunay_d_text_b1_inverted() {
        text_test(Mode::Double, 1, 1, 1, CDT_INSIDE_WITH_HOLES, need_vef_ids, true);
    }

    #[test]
    fn delaunay_d_text_b10_inverted() {
        text_test(Mode::Double, 10, 1, 1, CDT_INSIDE_WITH_HOLES, need_vef_ids, true);
    }

    #[test]
    fn delaunay_d_text_b10_inverted_nonzero() {
        text_test(Mode::Double, 10, 1, 1, CDT_INSIDE_WITH_HOLES_NONZERO, need_vef_ids, true);
    }

    #[test]
    fn delaunay_d_text_b10_10_10_inverted_noids() {
        text_test(Mode::Double, 10, 10, 10, CDT_INSIDE_WITH_HOLES, CDT_NO_ORIG_IDS, true);
    }

    #[test]
    fn delaunay_d_text_b10_20_20_inverted() {
        text_test(Mode::Double, 10, 20, 20, CDT_INSIDE_WITH_HOLES, CDT_NO_ORIG_IDS, true);
    }

    #[test]
    fn delaunay_m_text_b10() {
        text_test(Mode::Mpq, 10, 1, 1, CDT_INSIDE_WITH_HOLES, need_vef_ids, false);
    }

    #[test]
    fn delaunay_m_text_b200() {
        text_test(Mode::Mpq, 200, 1, 1, CDT_INSIDE_WITH_HOLES, need_vef_ids, false);
    }

    #[test]
    fn delaunay_m_text_b10_10_10() {
        text_test(Mode::Mpq, 10, 10, 10, CDT_INSIDE_WITH_HOLES, need_vef_ids, false);
    }

    #[test]
    fn delaunay_m_text_b10_10_10_noids() {
        text_test(Mode::Mpq, 10, 10, 10, CDT_INSIDE_WITH_HOLES, CDT_NO_ORIG_IDS, false);
    }

    #[test]
    fn delaunay_d_random_pts() {
        rand_delaunay_test(Mode::Double, RANDOM_PTS, 0, 7, 1, 0.0, CDT_FULL);
    }

    #[test]
    fn delaunay_d_random_segs() {
        rand_delaunay_test(Mode::Double, RANDOM_SEGS, 1, 7, 1, 0.0, CDT_FULL);
    }

    #[test]
    fn delaunay_d_random_poly() {
        rand_delaunay_test(Mode::Double, RANDOM_POLY, 1, 7, 1, 0.0, CDT_FULL);
    }

    #[test]
    fn delaunay_d_random_poly_constraints() {
        rand_delaunay_test(Mode::Double, RANDOM_POLY, 1, 7, 1, 0.0, CDT_CONSTRAINTS);
    }

    #[test]
    fn delaunay_d_random_poly_valid_bmesh() {
        rand_delaunay_test(Mode::Double, RANDOM_POLY, 1, 7, 1, 0.0, CDT_CONSTRAINTS_VALID_BMESH);
    }

    #[test]
    fn delaunay_d_grid() {
        rand_delaunay_test(Mode::Double, RANDOM_TILTED_GRID, 1, 6, 1, 0.0, CDT_FULL);
    }

    #[test]
    fn delaunay_d_tilted_grid_a() {
        rand_delaunay_test(Mode::Double, RANDOM_TILTED_GRID, 1, 6, 1, 1.0, CDT_FULL);
    }

    #[test]
    fn delaunay_d_tilted_grid_b() {
        rand_delaunay_test(Mode::Double, RANDOM_TILTED_GRID, 1, 6, 1, 0.01, CDT_FULL);
    }

    #[test]
    fn delaunay_d_random_circle() {
        rand_delaunay_test(Mode::Double, RANDOM_CIRCLE, 1, 7, 1, 0.0, CDT_FULL);
    }

    #[test]
    fn delaunay_d_random_tris_circle() {
        rand_delaunay_test(Mode::Double, RANDOM_TRI_BETWEEN_CIRCLES, 1, 6, 1, 0.25, CDT_FULL);
    }

    #[test]
    fn delaunay_d_random_tris_circle_b() {
        rand_delaunay_test(Mode::Double, RANDOM_TRI_BETWEEN_CIRCLES, 1, 6, 1, 1e-4, CDT_FULL);
    }

    #[test]
    fn delaunay_m_random_pts() {
        rand_delaunay_test(Mode::Mpq, RANDOM_PTS, 0, 7, 1, 0.0, CDT_FULL);
    }

    #[test]
    fn delaunay_m_random_segs() {
        rand_delaunay_test(Mode::Mpq, RANDOM_SEGS, 1, 7, 1, 0.0, CDT_FULL);
    }

    #[test]
    fn delaunay_m_random_poly() {
        rand_delaunay_test(Mode::Mpq, RANDOM_POLY, 1, 7, 1, 0.0, CDT_FULL);
    }

    #[test]
    fn delaunay_d_random_poly_inside() {
        rand_delaunay_test(Mode::Double, RANDOM_POLY, 1, 7, 1, 0.0, CDT_INSIDE);
    }

    #[test]
    fn delaunay_m_random_poly_inside() {
        rand_delaunay_test(Mode::Mpq, RANDOM_POLY, 1, 7, 1, 0.0, CDT_INSIDE);
    }

    #[test]
    fn delaunay_m_random_poly_constraints() {
        rand_delaunay_test(Mode::Mpq, RANDOM_POLY, 1, 7, 1, 0.0, CDT_CONSTRAINTS);
    }

    #[test]
    fn delaunay_m_random_poly_valid_bmesh() {
        rand_delaunay_test(Mode::Mpq, RANDOM_POLY, 1, 7, 1, 0.0, CDT_CONSTRAINTS_VALID_BMESH);
    }

    #[test]
    fn delaunay_m_grid() {
        rand_delaunay_test(Mode::Mpq, RANDOM_TILTED_GRID, 1, 6, 1, 0.0, CDT_FULL);
    }

    #[test]
    fn delaunay_m_tilted_grid_a() {
        rand_delaunay_test(Mode::Mpq, RANDOM_TILTED_GRID, 1, 6, 1, 1.0, CDT_FULL);
    }

    #[test]
    fn delaunay_m_tilted_grid_b() {
        rand_delaunay_test(Mode::Mpq, RANDOM_TILTED_GRID, 1, 6, 1, 0.01, CDT_FULL);
    }

    #[test]
    fn delaunay_m_random_circle() {
        rand_delaunay_test(Mode::Mpq, RANDOM_CIRCLE, 1, 7, 1, 0.0, CDT_FULL);
    }

    #[test]
    fn delaunay_m_random_tris_circle() {
        rand_delaunay_test(Mode::Mpq, RANDOM_TRI_BETWEEN_CIRCLES, 1, 6, 1, 0.25, CDT_FULL);
    }

    #[test]
    fn delaunay_m_random_tris_circle_b() {
        rand_delaunay_test(Mode::Double, RANDOM_TRI_BETWEEN_CIRCLES, 1, 6, 1, 1e-4, CDT_FULL);
    }
}
