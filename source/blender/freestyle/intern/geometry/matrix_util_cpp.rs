//! matrix_util.cpp: Jacobi eigen-decomposition of symmetric packed matrix.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/matrix_util.cpp";
pub const ORIGINAL_LINES: u32 = 233;
pub const STATUS: &str = "written";
pub const EPS: f64 = 0.00001;
pub const MAX_ITER: usize = 100;
fn packed_index(i: usize, j: usize) -> usize {
    let (lo, hi) = if i <= j { (i, j) } else { (j, i) };
    hi * (hi + 1) / 2 + lo }
/// Returns (eigenvectors row-major per value, eigenvalues decreasing).
/// Jacobi rotations with upstream EPS/MAX_ITER/threshold scheme.
pub fn semi_definite_symmetric_eigen(mat: &[f64], n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut a: Vec<Vec<f64>> = (0..n).map(|i|
        (0..n).map(|j| mat[packed_index(i, j)]).collect()).collect();
    let mut v: Vec<Vec<f64>> = (0..n).map(|i|
        (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect()).collect();
    let nn = n * (n + 1) / 2;
    let mut a_norm = 0.0;
    for i in 0..n { for j in 0..i { a_norm += a[i][j] * a[i][j]; } }
    if a_norm != 0.0 {
        let a_norm_eps = a_norm * EPS;
        let mut thr = a_norm;
        let mut nb_iter = 0;
        while thr > a_norm_eps && nb_iter < MAX_ITER {
            nb_iter += 1;
            let thr_nn = thr / nn as f64;
            for l in 0..n.saturating_sub(1) { for m in (l + 1)..n {
                let a_lm = a[l][m];
                if a_lm * a_lm < thr_nn { continue; }
                let (a_ll, a_mm) = (a[l][l], a[m][m]);
                let delta = a_ll - a_mm;
                let x = if delta == 0.0 { -std::f64::consts::FRAC_PI_4 }
                        else { -((a_lm + a_lm) / delta).atan() / 2.0 };
                let (sinx, cosx) = (x.sin(), x.cos());
                for i in 0..n {
                    if i != l && i != m {
                        let (a_il, a_im) = (a[i][l], a[i][m]);
                        a[i][l] = a_il * cosx - a_im * sinx;
                        a[l][i] = a[i][l];
                        a[i][m] = a_il * sinx + a_im * cosx;
                        a[m][i] = a[i][m]; }
                    let (v_il, v_im) = (v[l][i], v[m][i]);
                    v[l][i] = cosx * v_il - sinx * v_im;
                    v[m][i] = sinx * v_il + cosx * v_im; }
                let mut xx = a_lm * sinx * cosx; xx += xx;
                a[l][l] = a_ll * cosx * cosx + a_mm * sinx * sinx - xx;
                a[m][m] = a_ll * sinx * sinx + a_mm * cosx * cosx + xx;
                a[l][m] = 0.0; a[m][l] = 0.0;
                thr = (thr - a_lm * a_lm).abs(); } } } }
    let mut eigen_val: Vec<f64> = (0..n).map(|i| a[i][i]).collect();
    let mut index: Vec<usize> = (0..n).collect();
    for i in 0..n.saturating_sub(1) {
        let (mut x, mut k) = (eigen_val[i], i);
        for j in (i + 1)..n { if x < eigen_val[j] { k = j; x = eigen_val[j]; } }
        eigen_val[k] = eigen_val[i]; eigen_val[i] = x;
        index.swap(k, i); }
    let mut eigen_vec = Vec::with_capacity(n * n);
    for k in 0..n { eigen_vec.extend_from_slice(&v[index[k]]); }
    (eigen_vec, eigen_val) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() {
        let (vecs, vals) = semi_definite_symmetric_eigen(&[2.0, 0.0, 1.0], 2);
        assert!((vals[0] - 2.0).abs() < 1e-9 && (vals[1] - 1.0).abs() < 1e-9);
        assert_eq!(vecs.len(), 4);
        // [[2,1],[1,2]] packed [2,1,2] -> eigenvalues 3,1
        let (_, vals2) = semi_definite_symmetric_eigen(&[2.0, 1.0, 2.0], 2);
        assert!((vals2[0] - 3.0).abs() < 1e-6, "{vals2:?}");
        assert!((vals2[1] - 1.0).abs() < 1e-6, "{vals2:?}");
        let (_, vals3) = semi_definite_symmetric_eigen(&[0.0; 6], 3);
        assert_eq!(vals3, vec![0.0, 0.0, 0.0]); } }
