//! Rust port of upstream Blender file `source/blender/blenlib/intern/quadric.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/quadric.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 163;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Quadric error metrics: a symmetric 4x4 form stored as 10 doubles,
//! used for mesh simplification. Internal math is `f64` for precision
//! even where callers use floats, as upstream notes.

/// Quadric coefficients for plane `(a, b, c, d)` outer products.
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

/// Number of `f64` coefficients (`QUADRIC_FLT_TOT`).
pub const QUADRIC_FLT_TOT: usize = 10;

impl Quadric {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    /// Quadric of a plane `v = (a, b, c, d)` (`BLI_quadric_from_plane`).
    pub fn from_plane(v: [f64; 4]) -> Self {
        Self {
            a2: v[0] * v[0],
            b2: v[1] * v[1],
            c2: v[2] * v[2],
            ab: v[0] * v[1],
            ac: v[0] * v[2],
            bc: v[1] * v[2],
            ad: v[0] * v[3],
            bd: v[1] * v[3],
            cd: v[2] * v[3],
            d2: v[3] * v[3],
        }
    }
    pub fn as_array(&self) -> [f64; QUADRIC_FLT_TOT] {
        [self.a2, self.ab, self.ac, self.ad, self.b2, self.bc, self.bd, self.c2, self.cd, self.d2]
    }
    pub fn from_array(a: [f64; QUADRIC_FLT_TOT]) -> Self {
        Self {
            a2: a[0],
            ab: a[1],
            ac: a[2],
            ad: a[3],
            b2: a[4],
            bc: a[5],
            bd: a[6],
            c2: a[7],
            cd: a[8],
            d2: a[9],
        }
    }
    /// `BLI_quadric_add_qu_qu`.
    pub fn add_assign(&mut self, other: &Quadric) {
        let (a, b) = (self.as_array(), other.as_array());
        let mut out = [0.0; QUADRIC_FLT_TOT];
        for i in 0..QUADRIC_FLT_TOT {
            out[i] = a[i] + b[i];
        }
        *self = Self::from_array(out);
    }
    /// `BLI_quadric_add_qu_ququ`.
    pub fn add(a: &Quadric, b: &Quadric) -> Quadric {
        let mut out = *a;
        out.add_assign(b);
        out
    }
    /// `BLI_quadric_mul`.
    pub fn mul(&mut self, scalar: f64) {
        let mut a = self.as_array();
        for v in a.iter_mut() {
            *v *= scalar;
        }
        *self = Self::from_array(a);
    }
    /// Linear part `(ad, bd, cd)` (`BLI_quadric_to_vector_v3`).
    pub fn to_vector_v3(&self) -> [f64; 3] {
        [self.ad, self.bd, self.cd]
    }
    /// Evaluate the quadric at point `v` (`BLI_quadric_evaluate`):
    /// squared distance to the summed planes for plane quadrics.
    pub fn evaluate(&self, v: [f64; 3]) -> f64 {
        let (v00, v01, v02) = (v[0] * v[0], v[0] * v[1], v[0] * v[2]);
        let (v11, v12) = (v[1] * v[1], v[1] * v[2]);
        let v22 = v[2] * v[2];
        self.a2 * v00
            + self.ab * 2.0 * v01
            + self.ac * 2.0 * v02
            + self.ad * 2.0 * v[0]
            + self.b2 * v11
            + self.bc * 2.0 * v12
            + self.bd * 2.0 * v[1]
            + self.c2 * v22
            + self.cd * 2.0 * v[2]
            + self.d2
    }
    /// Inverse of the 3x3 tensor part, when `|det| > epsilon`.
    /// Returned row-major as `m[row][col]` matching upstream's `m[3][3]`
    /// indexing in `quadric_to_tensor_m3_inverse`.
    fn tensor_m3_inverse(&self, epsilon: f64) -> Option<[[f64; 3]; 3]> {
        let det = self.a2 * (self.b2 * self.c2 - self.bc * self.bc)
            - self.ab * (self.ab * self.c2 - self.ac * self.bc)
            + self.ac * (self.ab * self.bc - self.ac * self.b2);
        if det.abs() <= epsilon {
            return None;
        }
        let invdet = 1.0 / det;
        Some([
            [
                (self.b2 * self.c2 - self.bc * self.bc) * invdet,
                (self.ac * self.bc - self.ab * self.c2) * invdet,
                (self.ab * self.bc - self.ac * self.b2) * invdet,
            ],
            [
                (self.bc * self.ac - self.ab * self.c2) * invdet,
                (self.a2 * self.c2 - self.ac * self.ac) * invdet,
                (self.ab * self.ac - self.a2 * self.bc) * invdet,
            ],
            [
                (self.ab * self.bc - self.b2 * self.ac) * invdet,
                (self.ac * self.ab - self.a2 * self.bc) * invdet,
                (self.a2 * self.b2 - self.ab * self.ab) * invdet,
            ],
        ])
    }
    /// Optimal point minimizing the quadric (`BLI_quadric_optimize`),
    /// `None` when the tensor is (near-)singular.
    pub fn optimize(&self, epsilon: f64) -> Option<[f64; 3]> {
        let m = self.tensor_m3_inverse(epsilon)?;
        let v = self.to_vector_v3();
        // mul_m3_v3_db with upstream's m[col][row] storage, then negate:
        // out[row] = -(m[0][row]*v0 + m[1][row]*v1 + m[2][row]*v2), where
        // the array above is indexed [col][row] as upstream writes it.
        Some([
            -(m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2]),
            -(m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2]),
            -(m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2]),
        ])
    }
}

// Free-function wrappers mirroring the upstream names.
pub fn bli_quadric_from_plane(q: &mut Quadric, v: [f64; 4]) {
    *q = Quadric::from_plane(v);
}
pub fn bli_quadric_clear(q: &mut Quadric) {
    q.clear();
}
pub fn bli_quadric_add_qu_qu(a: &mut Quadric, b: &Quadric) {
    a.add_assign(b);
}
pub fn bli_quadric_add_qu_ququ(r: &mut Quadric, a: &Quadric, b: &Quadric) {
    *r = Quadric::add(a, b);
}
pub fn bli_quadric_mul(a: &mut Quadric, scalar: f64) {
    a.mul(scalar);
}
pub fn bli_quadric_evaluate(q: &Quadric, v: [f64; 3]) -> f64 {
    q.evaluate(v)
}
pub fn bli_quadric_optimize(q: &Quadric, epsilon: f64) -> Option<[f64; 3]> {
    q.optimize(epsilon)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plane_distance_and_optimum() {
        // Planes x=1, y=2, z=3: optimum at (1,2,3), error 0 there.
        let mut q = Quadric::default();
        for plane in [[1.0, 0.0, 0.0, -1.0], [0.0, 1.0, 0.0, -2.0], [0.0, 0.0, 1.0, -3.0]] {
            q.add_assign(&Quadric::from_plane(plane));
        }
        assert!(q.evaluate([1.0, 2.0, 3.0]).abs() < 1e-12);
        assert!((q.evaluate([0.0, 0.0, 0.0]) - 14.0).abs() < 1e-12);
        let opt = q.optimize(1e-12).unwrap();
        for (got, want) in opt.iter().zip([1.0, 2.0, 3.0]) {
            assert!((got - want).abs() < 1e-12);
        }
        // Single plane: singular tensor, no unique optimum.
        let single = Quadric::from_plane([0.0, 0.0, 1.0, 0.0]);
        assert!(single.optimize(1e-12).is_none());
        assert_eq!(single.evaluate([5.0, 5.0, 2.0]), 4.0);
    }
}
