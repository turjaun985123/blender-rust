//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_math_solvers_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (tridiagonal solvers, ported from
//! `intern/math_solvers.cc`) below the header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_math_solvers_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 76;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

pub fn bli_tridiagonal_solve(a: &[f32], b: &[f32], c: &[f32], d: &[f32], r_x: &mut [f32]) -> bool {
    let count = r_x.len();
    if count < 1 {
        return false;
    }
    let mut c1 = vec![0.0f64; count];
    let mut d1 = vec![0.0f64; count];
    let mut c_prev = f64::from(c[0]) / f64::from(b[0]);
    c1[0] = c_prev;
    let mut d_prev = f64::from(d[0]) / f64::from(b[0]);
    d1[0] = d_prev;
    for i in 1..count {
        let denum = f64::from(b[i]) - f64::from(a[i]) * c_prev;
        c_prev = f64::from(c[i]) / denum;
        c1[i] = c_prev;
        d_prev = (f64::from(d[i]) - f64::from(a[i]) * d_prev) / denum;
        d1[i] = d_prev;
    }
    let mut x_prev = d_prev;
    let mut i = count - 1;
    r_x[i] = x_prev as f32;
    while i > 0 {
        i -= 1;
        x_prev = d1[i] - c1[i] * x_prev;
        r_x[i] = x_prev as f32;
    }
    x_prev.is_finite()
}

pub fn bli_tridiagonal_solve_cyclic(a: &[f32], b: &[f32], c: &[f32], d: &[f32], r_x: &mut [f32]) -> bool {
    let count = r_x.len();
    if count < 1 {
        return false;
    }
    if count == 1 {
        r_x[0] = d[0] / (a[0] + b[0] + c[0]);
        return r_x[0].is_finite();
    }
    if count == 2 {
        let a2 = [0.0f32, a[1] + c[1]];
        let c2 = [a[0] + c[0], 0.0f32];
        return bli_tridiagonal_solve(&a2, b, &c2, d, r_x);
    }
    let a0 = a[0];
    let cn = c[count - 1];
    if a0 == 0.0 && cn == 0.0 {
        return bli_tridiagonal_solve(a, b, c, d, r_x);
    }
    let mut tmp = vec![0.0f32; count];
    let mut b2 = b.to_vec();
    b2[0] -= a0;
    b2[count - 1] -= cn;
    tmp[0] = a0;
    tmp[count - 1] = cn;
    // Upstream reuses `tmp` as both RHS and result; use a copy as the RHS here.
    let tmp_rhs = tmp.clone();
    let success = bli_tridiagonal_solve(a, &b2, c, &tmp_rhs, &mut tmp)
        && bli_tridiagonal_solve(a, &b2, c, d, r_x);
    if success {
        let coeff = (r_x[0] + r_x[count - 1]) / (1.0 + tmp[0] + tmp[count - 1]);
        for i in 0..count {
            r_x[i] -= coeff * tmp[i];
        }
    }
    success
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
    fn tridiagonal1() {
        let a = [1.0f32]; // ignored
        let b = [2.0f32];
        let c = [1.0f32]; // ignored
        let d = [4.0f32];
        let mut x = [0.0f32; 1];
        assert!(bli_tridiagonal_solve(&a, &b, &c, &d, &mut x));
        expect_float_eq(x[0], 2.0);
    }

    #[test]
    fn tridiagonal3() {
        let a = [1.0f32, 2.0, 3.0]; // 1 ignored
        let b = [4.0f32, 5.0, 6.0];
        let c = [7.0f32, 8.0, 9.0]; // 9 ignored
        let d = [18.0f32, 36.0, 24.0];
        let mut x = [0.0f32; 3];
        assert!(bli_tridiagonal_solve(&a, &b, &c, &d, &mut x));
        expect_float_eq(x[0], 1.0);
        expect_float_eq(x[1], 2.0);
        expect_float_eq(x[2], 3.0);
    }

    #[test]
    fn cyclic_tridiagonal1() {
        let a = [1.0f32];
        let b = [2.0f32];
        let c = [1.0f32];
        let d = [4.0f32];
        let mut x = [0.0f32; 1];
        assert!(bli_tridiagonal_solve_cyclic(&a, &b, &c, &d, &mut x));
        expect_float_eq(x[0], 1.0);
    }

    #[test]
    fn cyclic_tridiagonal2() {
        let a = [1.0f32, 2.0];
        let b = [3.0f32, 4.0];
        let c = [5.0f32, 6.0];
        let d = [15.0f32, 16.0];
        let mut x = [0.0f32; 2];
        assert!(bli_tridiagonal_solve_cyclic(&a, &b, &c, &d, &mut x));
        expect_float_eq(x[0], 1.0);
        expect_float_eq(x[1], 2.0);
    }

    #[test]
    fn cyclic_tridiagonal3() {
        let a = [1.0f32, 2.0, 3.0];
        let b = [4.0f32, 5.0, 6.0];
        let c = [7.0f32, 8.0, 9.0];
        let d = [21.0f32, 36.0, 33.0];
        let mut x = [0.0f32; 3];
        assert!(bli_tridiagonal_solve_cyclic(&a, &b, &c, &d, &mut x));
        expect_float_eq(x[0], 1.0);
        expect_float_eq(x[1], 2.0);
        expect_float_eq(x[2], 3.0);
    }
}
