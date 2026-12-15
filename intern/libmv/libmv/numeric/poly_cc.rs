//! Rust port of upstream Blender file `intern/libmv/libmv/numeric/poly.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/numeric/poly.cc";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written";
// Upstream poly.cc contains only a TODO comment (degree > 3 solvers);
// the cubic solver from poly.h is reproduced for completeness.

/// Real roots of x^3 + a x^2 + b x + c (upstream SolveCubicPolynomial).
pub fn solve_cubic(a: f64, b: f64, c: f64) -> Vec<f64> {
    let q = a*a - 3.0*b;
    let r = 2.0*a*a*a - 9.0*a*b + 27.0*c;
    let big_q = q / 9.0;
    let big_r = r / 54.0;
    let q3 = big_q*big_q*big_q;
    let r2 = big_r*big_r;
    let cr2 = 729.0 * r * r;
    let cq3 = 2916.0 * q * q * q;
    if big_r == 0.0 && big_q == 0.0 {
        return vec![-a/3.0, -a/3.0, -a/3.0];
    }
    if cr2 == cq3 {
        let sqrt_q = big_q.sqrt();
        if big_r > 0.0 {
            return vec![-2.0*sqrt_q - a/3.0, sqrt_q - a/3.0, sqrt_q - a/3.0];
        } else {
            return vec![-sqrt_q - a/3.0, -sqrt_q - a/3.0, 2.0*sqrt_q - a/3.0];
        }
    }
    if cr2 < cq3 {
        let sqrt_q = big_q.sqrt();
        let theta = (big_r / (sqrt_q*sqrt_q*sqrt_q)).clamp(-1.0, 1.0).acos();
        let norm = -2.0 * sqrt_q;
        let mut roots = vec![
            norm * (theta/3.0).cos() - a/3.0,
            norm * ((theta + 2.0*std::f64::consts::PI)/3.0).cos() - a/3.0,
            norm * ((theta - 2.0*std::f64::consts::PI)/3.0).cos() - a/3.0,
        ];
        roots.sort_by(|x, y| x.partial_cmp(y).unwrap());
        return roots;
    }
    let sgn_r = if big_r >= 0.0 { 1.0 } else { -1.0 };
    let big_a = -sgn_r * (big_r.abs() + (r2 - q3).sqrt()).powf(1.0/3.0);
    let big_b = if big_a != 0.0 { big_q / big_a } else { 0.0 };
    vec![big_a + big_b - a/3.0]
}

/// Coefficients form: coeffs[3] x^3 + coeffs[2] x^2 + coeffs[1] x + coeffs[0].
/// Returns number of real roots (0 if leading coefficient is 0), as upstream.
pub fn solve_cubic_polynomial_coeffs(coeffs: &[f64;4]) -> Vec<f64> {
    if coeffs[3] == 0.0 { return Vec::new(); }
    solve_cubic(coeffs[2]/coeffs[3], coeffs[1]/coeffs[3], coeffs[0]/coeffs[3])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn three_real_roots() {
        // (x-1)(x-2)(x-3) = x^3 -6x^2 +11x -6
        let roots = solve_cubic(-6.0, 11.0, -6.0);
        assert_eq!(roots.len(), 3);
        assert!((roots[0]-1.0).abs() < 1e-9);
        assert!((roots[1]-2.0).abs() < 1e-9);
        assert!((roots[2]-3.0).abs() < 1e-9);
    }
    #[test] fn one_real_root() {
        // x^3 + x = x(x^2+1)
        let roots = solve_cubic(0.0, 1.0, 0.0);
        assert_eq!(roots.len(), 1);
        assert!(roots[0].abs() < 1e-9);
    }
    #[test] fn triple_root() {
        let roots = solve_cubic(0.0, 0.0, 0.0);
        assert_eq!(roots.len(), 3);
        assert!(roots.iter().all(|r| r.abs() < 1e-12));
    }
    #[test] fn coeffs_form() {
        let roots = solve_cubic_polynomial_coeffs(&[-6.0, 11.0, -6.0, 1.0]);
        assert_eq!(roots.len(), 3);
        assert!(solve_cubic_polynomial_coeffs(&[1.0,2.0,3.0,0.0]).is_empty());
    }
}
