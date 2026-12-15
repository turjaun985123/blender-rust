//! Rust port of upstream Blender file `intern/libmv/libmv/numeric/dogleg_test.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/numeric/dogleg_test.cc";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written";
// Port of the upstream dogleg tests.

/// Solve A x = b by Gauss-Jordan elimination with partial pivoting.
pub fn solve_linear(a_in: &[Vec<f64>], b_in: &[f64]) -> Option<Vec<f64>> {
    let n = b_in.len();
    if n == 0 || a_in.len() != n { return None; }
    let mut a: Vec<Vec<f64>> = a_in.to_vec();
    let mut b: Vec<f64> = b_in.to_vec();
    for col in 0..n {
        let mut piv = col;
        for r in col+1..n { if a[r][col].abs() > a[piv][col].abs() { piv = r; } }
        if a[piv][col].abs() < 1e-300 { return None; }
        a.swap(col, piv); b.swap(col, piv);
        let d = a[col][col];
        for j in col..n { a[col][j] /= d; }
        b[col] /= d;
        for r in 0..n {
            if r != col && a[r][col] != 0.0 {
                let f = a[r][col];
                for j in col..n { let v = a[col][j]*f; a[r][j] -= v; }
                b[r] -= b[col]*f;
            }
        }
    }
    Some(b)
}
/// Cyclic-Jacobi eigendecomposition of a symmetric matrix.
/// Returns (eigenvalues, eigenvectors as columns) sorted ascending.
pub fn jacobi_eigen_symmetric(a_in: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = a_in.len();
    let mut a = a_in.to_vec();
    let mut v = vec![vec![0.0; n]; n];
    for i in 0..n { v[i][i] = 1.0; }
    for _sweep in 0..100 {
        let mut off = 0.0;
        for p in 0..n { for q in p+1..n { off += a[p][q]*a[p][q]; } }
        if off.sqrt() < 1e-15 { break; }
        for p in 0..n { for q in p+1..n {
            if a[p][q].abs() < 1e-300 { continue; }
            let theta = 0.5 * (a[q][q]-a[p][p]) / a[p][q];
            let t = theta.signum() / (theta.abs() + (theta*theta+1.0).sqrt());
            let c = 1.0 / (t*t+1.0).sqrt();
            let s = t * c;
            for k in 0..n {
                let (akp, akq) = (a[k][p], a[k][q]);
                a[k][p] = c*akp - s*akq;
                a[k][q] = s*akp + c*akq;
            }
            for k in 0..n {
                let (apk, aqk) = (a[p][k], a[q][k]);
                a[p][k] = c*apk - s*aqk;
                a[q][k] = s*apk + c*aqk;
            }
            for k in 0..n {
                let (vkp, vkq) = (v[k][p], v[k][q]);
                v[k][p] = c*vkp - s*vkq;
                v[k][q] = s*vkp + c*vkq;
            }
        } }
    }
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_by(|&i, &j| a[i][i].partial_cmp(&a[j][j]).unwrap_or(std::cmp::Ordering::Equal));
    let evals: Vec<f64> = idx.iter().map(|&i| a[i][i]).collect();
    let evecs: Vec<Vec<f64>> = idx.iter().map(|&i| (0..n).map(|k| v[k][i]).collect()).collect();
    (evals, evecs)
}
fn ata(rows: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = rows.first().map_or(0, |r| r.len());
    let mut m = vec![vec![0.0; n]; n];
    for r in rows { for i in 0..n { for j in 0..n { m[i][j] += r[i]*r[j]; } } }
    m
}
/// Unit vector minimizing ||A x|| (smallest singular vector of A).
pub fn nullspace(rows: &[Vec<f64>]) -> Vec<f64> {
    let (_e, v) = jacobi_eigen_symmetric(&ata(rows));
    v.into_iter().next().unwrap_or_default()
}
/// Two smallest singular vectors of A (for the 7-point solver).
pub fn nullspace2(rows: &[Vec<f64>]) -> (Vec<f64>, Vec<f64>) {
    let (_e, v) = jacobi_eigen_symmetric(&ata(rows));
    let mut it = v.into_iter();
    (it.next().unwrap_or_default(), it.next().unwrap_or_default())
}
/// SVD of a 3x3 matrix via eigendecomposition of A^T A: A = U diag(s) V^T.
pub fn svd3(a: &Mat3) -> (Mat3, [f64;3], Mat3) {
    let rows: Vec<Vec<f64>> = a.iter().map(|r| r.to_vec()).collect();
    let (evals, evecs) = jacobi_eigen_symmetric(&ata(&rows));
    // ascending -> take descending order 2,1,0
    let order = [2usize, 1, 0];
    let mut s = [0.0;3];
    let mut v = [[0.0;3];3];
    let mut u = [[0.0;3];3];
    for (k, &oi) in order.iter().enumerate() {
        s[k] = evals[oi].max(0.0).sqrt();
        for i in 0..3 { v[i][k] = evecs[oi][i]; }
        if s[k] > 1e-14 {
            let av = mat3_vec(a, &[evecs[oi][0], evecs[oi][1], evecs[oi][2]]);
            for i in 0..3 { u[i][k] = av[i] / s[k]; }
        }
    }
    // Complete U's third column if rank deficient (rank-2 enforcement case).
    if s[2] <= 1e-14 {
        let c0 = [u[0][0],u[1][0],u[2][0]];
        let c1 = [u[0][1],u[1][1],u[2][1]];
        let c2 = cross(&c0, &c1);
        for i in 0..3 { u[i][2] = c2[i]; }
    }
    (u, s, v)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SolverStatus { Running, GradientThreshold, RelativeStepThreshold,
                        ErrorThreshold, MaxIterations, Failure }
#[derive(Clone, Copy, Debug)]
pub struct SolverResults {
    pub status: SolverStatus,
    pub iterations: usize,
    pub final_error: f64,
}
pub fn numeric_jacobian<F: Fn(&[f64]) -> Vec<f64>>(f: &F, x: &[f64],
                                                   fx: &[f64]) -> Vec<Vec<f64>> {
    let m = fx.len(); let n = x.len();
    let mut j = vec![vec![0.0; n]; m];
    let mut xp = x.to_vec();
    for c in 0..n {
        let h = (x[c].abs() * 1e-5).max(1e-8);
        xp[c] = x[c] + h;
        let fp = f(&xp);
        xp[c] = x[c] - h;
        let fm = f(&xp);
        xp[c] = x[c];
        for r in 0..m { j[r][c] = (fp[r]-fm[r]) / (2.0*h); }
    }
    j
}
fn normal_equations(j: &[Vec<f64>], r: &[f64]) -> (Vec<Vec<f64>>, Vec<f64>) {
    let n = j.first().map_or(0, |row| row.len());
    let mut jtj = vec![vec![0.0; n]; n];
    let mut jtr = vec![0.0; n];
    for i in 0..j.len() { for a in 0..n {
        jtr[a] += j[i][a]*r[i];
        for b in 0..n { jtj[a][b] += j[i][a]*j[i][b]; }
    } }
    (jtj, jtr)
}

/// Parameters with upstream defaults: all thresholds 1e-16,
/// max_iterations 500.
#[derive(Clone, Copy, Debug)]
pub struct DoglegParameters {
    pub gradient_threshold: f64,
    pub relative_step_threshold: f64,
    pub error_threshold: f64,
    pub max_iterations: usize,
}
impl Default for DoglegParameters {
    fn default() -> Self {
        Self { gradient_threshold: 1e-16, relative_step_threshold: 1e-16,
               error_threshold: 1e-16, max_iterations: 500 }
    }
}
/// Dogleg trust-region least squares (Powell), numeric Jacobian.
pub struct Dogleg<F> { pub function: F }
impl<F: Fn(&[f64]) -> Vec<f64>> Dogleg<F> {
    pub fn new(function: F) -> Self { Self { function } }
    pub fn minimize(&self, x: &mut Vec<f64>,
                    params: &DoglegParameters) -> SolverResults {
        let mut r = (self.function)(x);
        let mut cost: f64 = r.iter().map(|v| v*v).sum();
        let mut radius = 1.0f64;
        let mut status = SolverStatus::MaxIterations;
        let mut iterations = 0usize;
        for it in 0..params.max_iterations {
            iterations = it + 1;
            if r.iter().all(|v| v.abs() < params.error_threshold) {
                status = SolverStatus::ErrorThreshold; break;
            }
            let j = numeric_jacobian(&self.function, x, &r);
            let (jtj, jtr) = normal_equations(&j, &r);
            if jtr.iter().all(|g| g.abs() < params.gradient_threshold) {
                status = SolverStatus::GradientThreshold; break;
            }
            // Gauss-Newton step
            let neg: Vec<f64> = jtr.iter().map(|v| -v).collect();
            let gn = solve_linear(&jtj, &neg);
            // Cauchy (steepest descent) step: alpha = ||g||^2 / ||J g||^2
            let g = &jtr;
            let mut jg = vec![0.0; j.len()];
            for i in 0..j.len() {
                jg[i] = j[i].iter().zip(g.iter()).map(|(a,b)| a*b).sum();
            }
            let g2: f64 = g.iter().map(|v| v*v).sum();
            let jg2: f64 = jg.iter().map(|v| v*v).sum();
            let alpha = if jg2 > 0.0 { g2 / jg2 } else { 0.0 };
            let cauchy: Vec<f64> = g.iter().map(|v| -alpha*v).collect();
            let norm = |v: &[f64]| v.iter().map(|a| a*a).sum::<f64>().sqrt();
            let step: Vec<f64> = match &gn {
                Some(gn) if norm(gn) <= radius => gn.clone(),
                _ if norm(&cauchy) >= radius => {
                    let s = radius / norm(&cauchy).max(1e-300);
                    cauchy.iter().map(|v| v*s).collect()
                }
                Some(gn) => {
                    // dogleg segment cauchy -> gn, intersect trust radius
                    let d: Vec<f64> = gn.iter().zip(cauchy.iter())
                        .map(|(a,b)| a-b).collect();
                    let a2: f64 = d.iter().map(|v| v*v).sum();
                    let b2: f64 = 2.0 * cauchy.iter().zip(d.iter())
                        .map(|(a,b)| a*b).sum::<f64>();
                    let c2: f64 = cauchy.iter().map(|v| v*v).sum::<f64>()
                        - radius*radius;
                    let disc = (b2*b2 - 4.0*a2*c2).max(0.0).sqrt();
                    let tau = if a2 > 0.0 { (-b2 + disc) / (2.0*a2) } else { 0.0 };
                    cauchy.iter().zip(d.iter()).map(|(a,b)| a + tau*b).collect()
                }
                None => cauchy.clone(),
            };
            let trial: Vec<f64> = x.iter().zip(step.iter()).map(|(a,b)| a+b).collect();
            let rt = (self.function)(&trial);
            let ct: f64 = rt.iter().map(|v| v*v).sum();
            // predicted reduction of the linear model
            let mut pred = 0.0;
            for i in 0..j.len() {
                let lin: f64 = j[i].iter().zip(step.iter()).map(|(a,b)| a*b).sum();
                pred += r[i]*r[i] - (r[i]+lin)*(r[i]+lin);
            }
            let rho = if pred > 0.0 { (cost - ct) / pred } else { 0.0 };
            if ct < cost {
                let rel = norm(&step) / norm(x).max(1e-300);
                *x = trial; r = rt; cost = ct;
                if rho > 0.75 && norm(&step) > 0.9*radius {
                    radius = radius.max(3.0 * norm(&step));
                }
                if rel <= params.relative_step_threshold {
                    status = SolverStatus::RelativeStepThreshold; break;
                }
            } else {
                radius /= 2.0;
                if radius < 1e-16 { status = SolverStatus::Failure; break; }
            }
        }
        SolverResults { status, iterations, final_error: cost.sqrt() }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults() {
        let p = DoglegParameters::default();
        assert_eq!(p.gradient_threshold, 1e-16);
        assert_eq!(p.relative_step_threshold, 1e-16);
        assert_eq!(p.error_threshold, 1e-16);
        assert_eq!(p.max_iterations, 500);
    }
    #[test] fn rosenbrock() {
        let solver = Dogleg::new(|x: &[f64]| vec![
            10.0*(x[1]-x[0]*x[0]), 1.0-x[0]]);
        let mut x = vec![-1.0, 1.0];
        let res = solver.minimize(&mut x, &DoglegParameters::default());
        assert!((x[0]-1.0).abs() < 1e-6, "{:?} {:?}", x, res.status);
        assert!((x[1]-1.0).abs() < 1e-6);
    }
    #[test] fn linear_least_squares() {
        let solver = Dogleg::new(|x: &[f64]| vec![x[0]-3.0, 2.0*x[1]+4.0]);
        let mut x = vec![0.0, 0.0];
        solver.minimize(&mut x, &DoglegParameters::default());
        assert!((x[0]-3.0).abs() < 1e-9 && (x[1]+2.0).abs() < 1e-9);
    }
}
