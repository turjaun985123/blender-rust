//! Rust port of upstream Blender file `source/blender/blenlib/BLI_quadric.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Quadric error metric: symmetric 4x4 form stored as its 10 unique
//! coefficients, in double precision. The declared operations are
//! implemented here (upstream defines them in `intern/quadric.cc`).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_quadric.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 37;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Coefficients of `a*x + b*y + c*z + d` squared, expanded:
/// diagonal terms `a2..d2` and cross terms `ab, ac, ad, bc, bd, cd`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quadric {
    pub a2: f64,
    pub ab: f64,
    pub ac: f64,
    pub ad: f64,
    pub b2: f64,
    pub bc: f64,
    pub bd: f64,
    pub c2: f64,
    pub cd: f64,
    pub d2: f64,
}

impl Quadric {
    /// All-zero quadric (`BLI_quadric_clear`).
    pub fn cleared() -> Self {
        Self::default()
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Quadric of the plane `v = [a, b, c, d]` (`BLI_quadric_from_plane`):
    /// outer product of the plane coefficients with themselves.
    pub fn from_plane(v: [f64; 4]) -> Self {
        let [a, b, c, d] = v;
        Self {
            a2: a * a, ab: a * b, ac: a * c, ad: a * d,
            b2: b * b, bc: b * c, bd: b * d,
            c2: c * c, cd: c * d,
            d2: d * d,
        }
    }

    /// Linear part `[ad, bd, cd]` (`BLI_quadric_to_vector_v3`).
    pub fn to_vector_v3(&self) -> [f64; 3] {
        [self.ad, self.bd, self.cd]
    }

    fn coeffs_mut(&mut self) -> [&mut f64; 10] {
        [&mut self.a2, &mut self.ab, &mut self.ac, &mut self.ad, &mut self.b2,
         &mut self.bc, &mut self.bd, &mut self.c2, &mut self.cd, &mut self.d2]
    }
    fn coeffs(&self) -> [f64; 10] {
        [self.a2, self.ab, self.ac, self.ad, self.b2,
         self.bc, self.bd, self.c2, self.cd, self.d2]
    }

    /// `self += other` (`BLI_quadric_add_qu_qu`).
    pub fn add_assign(&mut self, other: &Quadric) {
        for (dst, src) in self.coeffs_mut().into_iter().zip(other.coeffs()) {
            *dst += src;
        }
    }
    /// `a + b` (`BLI_quadric_add_qu_ququ`).
    pub fn add(a: &Quadric, b: &Quadric) -> Quadric {
        let mut r = *a;
        r.add_assign(b);
        r
    }
    /// Scale every coefficient (`BLI_quadric_mul`).
    pub fn mul(&mut self, scalar: f64) {
        for c in self.coeffs_mut() {
            *c *= scalar;
        }
    }

    /// Evaluate the quadratic form at point `v` (`BLI_quadric_evaluate`):
    /// for a plane quadric this is the squared (unnormalised) plane distance.
    pub fn evaluate(&self, v: [f64; 3]) -> f64 {
        let [x, y, z] = v;
        self.a2 * x * x + 2.0 * self.ab * x * y + 2.0 * self.ac * x * z + 2.0 * self.ad * x
            + self.b2 * y * y + 2.0 * self.bc * y * z + 2.0 * self.bd * y
            + self.c2 * z * z + 2.0 * self.cd * z
            + self.d2
    }

    /// Point minimising the form (`BLI_quadric_optimize`): solves
    /// `A * v = -[ad, bd, cd]` for the 3x3 tensor `A`. Returns `None`
    /// when `|det(A)| <= epsilon`, exactly the upstream failure case.
    pub fn optimize(&self, epsilon: f64) -> Option<[f64; 3]> {
        let (a2, ab, ac) = (self.a2, self.ab, self.ac);
        let (b2, bc, c2) = (self.b2, self.bc, self.c2);
        let det = a2 * (b2 * c2 - bc * bc) - ab * (ab * c2 - ac * bc)
            + ac * (ab * bc - ac * b2);
        if det.abs() <= epsilon {
            return None;
        }
        let inv = 1.0 / det;
        let m = [
            [(b2 * c2 - bc * bc) * inv, (ac * bc - ab * c2) * inv, (ab * bc - ac * b2) * inv],
            [(bc * ac - ab * c2) * inv, (a2 * c2 - ac * ac) * inv, (ab * ac - a2 * bc) * inv],
            [(ab * bc - b2 * ac) * inv, (ac * ab - a2 * bc) * inv, (a2 * b2 - ab * ab) * inv],
        ];
        let lin = self.to_vector_v3();
        Some(std::array::from_fn(|i| {
            -(m[i][0] * lin[0] + m[i][1] * lin[1] + m[i][2] * lin[2])
        }))
    }
}

impl std::ops::Add for Quadric {
    type Output = Quadric;
    fn add(self, rhs: Quadric) -> Quadric {
        Quadric::add(&self, &rhs)
    }
}
impl std::ops::AddAssign for Quadric {
    fn add_assign(&mut self, rhs: Quadric) {
        Quadric::add_assign(self, &rhs);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plane_evaluate_and_optimize() {
        let q = Quadric::from_plane([1.0, 0.0, 0.0, -2.0]); // plane x = 2
        assert_eq!(q.evaluate([2.0, 5.0, 5.0]), 0.0);
        assert_eq!(q.evaluate([3.0, 0.0, 0.0]), 1.0);
        assert_eq!(q.optimize(1e-12), None); // rank-1 tensor
        let sum = Quadric::from_plane([1.0, 0.0, 0.0, -1.0])
            + Quadric::from_plane([0.0, 1.0, 0.0, -2.0])
            + Quadric::from_plane([0.0, 0.0, 1.0, -3.0]);
        assert_eq!(sum.optimize(1e-12), Some([1.0, 2.0, 3.0]));
        assert_eq!(sum.evaluate([1.0, 2.0, 3.0]), 0.0);
        let mut scaled = sum;
        scaled.mul(2.0);
        assert_eq!(scaled.evaluate([2.0, 2.0, 3.0]), 2.0);
        scaled.clear();
        assert_eq!(scaled, Quadric::cleared());
        assert_eq!(sum.to_vector_v3(), [-1.0, -2.0, -3.0]);
    }
}
