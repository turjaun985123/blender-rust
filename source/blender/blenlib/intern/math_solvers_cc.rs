//! Rust port of upstream Blender file `source/blender/blenlib/intern/math_solvers.cc` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/math_solvers.cc";
pub const ORIGINAL_LINES: u32 = 255;
pub const STATUS: &str = "written";

// Eigen/SVD are implemented natively (Jacobi rotations) instead of via Eigen.
pub type Mat3 = [[f32; 3]; 3]; // column-major
fn jacobi_eigen_symmetric(mut a: [[f64; 3]; 3]) -> ([f64; 3], [[f64; 3]; 3]) {
  // a is row-major symmetric; returns (values, eigenvectors as columns row-major v[row][col])
  let mut v = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
  for _ in 0..100 {
    let (mut p, mut q, mut mx) = (0usize, 1usize, 0.0f64);
    for i in 0..3 { for j in i+1..3 { if a[i][j].abs() > mx { mx = a[i][j].abs(); p = i; q = j; } } }
    if mx < 1e-15 { break; }
    let theta = 0.5 * (a[q][q] - a[p][p]).atan2(a[p][q]);
    // rotate so a[p][q] -> 0: use standard angle
    let phi = if a[p][q] == 0.0 { 0.0 } else {
      let tau = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
      let t = tau.signum() / (tau.abs() + (1.0 + tau * tau).sqrt()); t.atan() };
    let _ = theta; let (c, s) = (phi.cos(), phi.sin());
    for k in 0..3 { let (akp, akq) = (a[k][p], a[k][q]);
      a[k][p] = c * akp - s * akq; a[k][q] = s * akp + c * akq; }
    for k in 0..3 { let (apk, aqk) = (a[p][k], a[q][k]);
      a[p][k] = c * apk - s * aqk; a[q][k] = s * apk + c * aqk; }
    for k in 0..3 { let (vkp, vkq) = (v[k][p], v[k][q]);
      v[k][p] = c * vkp - s * vkq; v[k][q] = s * vkp + c * vkq; }
  }
  ([a[0][0], a[1][1], a[2][2]], v)
}
pub fn bli_eigen_solve_selfadjoint_m3(m3: &Mat3) -> Option<([f32; 3], Mat3)> {
  debug_assert!(m3[0][1] == m3[1][0] && m3[0][2] == m3[2][0] && m3[1][2] == m3[2][1]);
  let a = [[m3[0][0] as f64, m3[1][0] as f64, m3[2][0] as f64],
           [m3[0][1] as f64, m3[1][1] as f64, m3[2][1] as f64],
           [m3[0][2] as f64, m3[1][2] as f64, m3[2][2] as f64]];
  let (vals, v) = jacobi_eigen_symmetric(a);
  let mut order = [0usize, 1, 2]; order.sort_by(|&i, &j| vals[i].partial_cmp(&vals[j]).unwrap());
  let mut out_v = [[0.0f32; 3]; 3]; let mut out_vals = [0.0f32; 3];
  for (col, &src) in order.iter().enumerate() { out_vals[col] = vals[src] as f32;
    for row in 0..3 { out_v[col][row] = v[row][src] as f32; } }
  Some((out_vals, out_v))
}
/// SVD `m = U * diag(S) * V^T` (column-major), via eigendecomposition of m^T m.
pub fn bli_svd_m3(m3: &Mat3) -> (Mat3, [f32; 3], Mat3) {
  // AtA row-major
  let mut ata = [[0.0f64; 3]; 3];
  for i in 0..3 { for j in 0..3 { ata[i][j] = (0..3).map(|k| m3[i][k] as f64 * m3[j][k] as f64).sum(); } }
  let (vals, v) = jacobi_eigen_symmetric(ata);
  let mut order = [0usize, 1, 2]; order.sort_by(|&i, &j| vals[j].partial_cmp(&vals[i]).unwrap());
  let mut s = [0.0f32; 3]; let mut vout = [[0.0f32; 3]; 3]; let mut uout = [[0.0f32; 3]; 3];
  for (col, &src) in order.iter().enumerate() {
    s[col] = vals[src].max(0.0).sqrt() as f32;
    for row in 0..3 { vout[col][row] = v[row][src] as f32; }
    if s[col] > 1e-12 { for row in 0..3 {
      uout[col][row] = (0..3).map(|k| m3[k][row] * vout[col][k]).sum::<f32>() / s[col]; } }
  }
  // Fill any zero-singular U columns with an orthonormal complement.
  for col in 0..3 { if s[col] <= 1e-12 {
    for cand in [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]] {
      let mut w = cand;
      for c in 0..3 { if c != col && s[c] > 1e-12 {
        let d: f32 = (0..3).map(|r| w[r] * uout[c][r]).sum();
        for r in 0..3 { w[r] -= d * uout[c][r]; } } }
      let l = (w[0]*w[0]+w[1]*w[1]+w[2]*w[2]).sqrt();
      if l > 0.5 { uout[col] = [w[0]/l, w[1]/l, w[2]/l]; break; }
    } } }
  (uout, s, vout)
}
pub fn bli_tridiagonal_solve(a: &[f32], b: &[f32], c: &[f32], d: &[f32], r_x: &mut [f32]) -> bool {
  let count = r_x.len(); if count < 1 { return false; }
  let (mut c1, mut d1) = (vec![0.0f64; count], vec![0.0f64; count]);
  c1[0] = c[0] as f64 / b[0] as f64; d1[0] = d[0] as f64 / b[0] as f64;
  for i in 1..count { let den = b[i] as f64 - a[i] as f64 * c1[i-1];
    c1[i] = c[i] as f64 / den; d1[i] = (d[i] as f64 - a[i] as f64 * d1[i-1]) / den; }
  let mut x = d1[count-1]; r_x[count-1] = x as f32;
  for i in (0..count-1).rev() { x = d1[i] - c1[i] * x; r_x[i] = x as f32; }
  x.is_finite()
}
pub fn bli_tridiagonal_solve_cyclic(a: &[f32], b: &[f32], c: &[f32], d: &[f32], r_x: &mut [f32]) -> bool {
  let count = r_x.len(); if count < 1 { return false; }
  if count == 1 { r_x[0] = d[0] / (a[0] + b[0] + c[0]); return r_x[0].is_finite(); }
  if count == 2 { return bli_tridiagonal_solve(&[0.0, a[1]+c[1]], b, &[a[0]+c[0], 0.0], d, r_x); }
  let (a0, cn) = (a[0], c[count-1]);
  if a0 == 0.0 && cn == 0.0 { return bli_tridiagonal_solve(a, b, c, d, r_x); }
  let mut b2 = b[..count].to_vec(); b2[0] -= a0; b2[count-1] -= cn;
  let mut tmp = vec![0.0f32; count]; tmp[0] = a0; tmp[count-1] = cn;
  let rhs = tmp.clone();
  let ok = bli_tridiagonal_solve(a, &b2, c, &rhs, &mut tmp)
        && bli_tridiagonal_solve(a, &b2, c, d, r_x);
  if ok { let coeff = (r_x[0] + r_x[count-1]) / (1.0 + tmp[0] + tmp[count-1]);
    for i in 0..count { r_x[i] -= coeff * tmp[i]; } }
  ok
}
fn invert_m3(m: &mut Mat3) -> bool {
  let a = [[m[0][0],m[1][0],m[2][0]],[m[0][1],m[1][1],m[2][1]],[m[0][2],m[1][2],m[2][2]]];
  let det = a[0][0]*(a[1][1]*a[2][2]-a[1][2]*a[2][1])
          - a[0][1]*(a[1][0]*a[2][2]-a[1][2]*a[2][0])
          + a[0][2]*(a[1][0]*a[2][1]-a[1][1]*a[2][0]);
  if det == 0.0 { return false; }
  let inv = [[(a[1][1]*a[2][2]-a[1][2]*a[2][1])/det, (a[0][2]*a[2][1]-a[0][1]*a[2][2])/det,
              (a[0][1]*a[1][2]-a[0][2]*a[1][1])/det],
             [(a[1][2]*a[2][0]-a[1][0]*a[2][2])/det, (a[0][0]*a[2][2]-a[0][2]*a[2][0])/det,
              (a[0][2]*a[1][0]-a[0][0]*a[1][2])/det],
             [(a[1][0]*a[2][1]-a[1][1]*a[2][0])/det, (a[0][1]*a[2][0]-a[0][0]*a[2][1])/det,
              (a[0][0]*a[1][1]-a[0][1]*a[1][0])/det]];
  for col in 0..3 { for row in 0..3 { m[col][row] = inv[row][col]; } }
  true
}
/// Newton solver with backtracking line search, as upstream.
pub fn bli_newton3d_solve<D, J, C>(mut func_delta: D, mut func_jacobian: J,
    mut func_correction: Option<C>, epsilon: f32, max_iterations: i32, trace: bool,
    x_init: [f32; 3]) -> Option<[f32; 3]>
where D: FnMut(&[f32; 3]) -> [f32; 3], J: FnMut(&[f32; 3]) -> Mat3,
      C: FnMut(&[f32; 3], &mut [f32; 3], &mut [f32; 3]) -> bool {
  let eps2 = epsilon * epsilon; let mut x = x_init;
  let mut fdelta = func_delta(&x);
  let len2 = |v: [f32;3]| v[0]*v[0]+v[1]*v[1]+v[2]*v[2];
  let mut fdeltav = len2(fdelta);
  if trace { println!("START ({}, {}, {}) {} {}", x[0], x[1], x[2], fdeltav, eps2); }
  let mut i = 0;
  while i == 0 || (i < max_iterations && fdeltav > eps2) {
    let mut jac = func_jacobian(&x);
    if !invert_m3(&mut jac) { return None; }
    let mut step = [0.0f32; 3];
    for row in 0..3 { step[row] = (0..3).map(|col| jac[col][row] * fdelta[col]).sum(); }
    let mut x_next = [x[0]-step[0], x[1]-step[1], x[2]-step[2]];
    if let Some(corr) = func_correction.as_mut() {
      if !corr(&x, &mut step, &mut x_next) { return None; } }
    fdelta = func_delta(&x_next); let mut next = len2(fdelta);
    while next > fdeltav && next > eps2 {
      let (g0, g1) = (fdeltav.sqrt(), next.sqrt());
      let g01 = -g0 / len2(step).sqrt();
      let det = 2.0 * (g1 - g0 - g01);
      let l = if det == 0.0 { 0.1 } else { (-g01 / det).max(0.1) };
      for v in step.iter_mut() { *v *= l; }
      x_next = [x[0]-step[0], x[1]-step[1], x[2]-step[2]];
      fdelta = func_delta(&x_next); next = len2(fdelta);
    }
    x = x_next; fdeltav = next; i += 1;
    if trace { println!("{} ? ({}, {}, {}) {}", i, x[0], x[1], x[2], fdeltav); }
  }
  if fdeltav <= eps2 { Some(x) } else { None }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn solvers() { let mut x=[0.0;3];
   assert!(bli_tridiagonal_solve(&[0.,-1.,-1.],&[2.,2.,2.],&[-1.,-1.,0.],&[1.,0.,1.],&mut x));
   assert!((x[0]-1.0).abs()<1e-5 && (x[1]-1.0).abs()<1e-5);
   let (vals,_)=bli_eigen_solve_selfadjoint_m3(&[[2.,0.,0.],[0.,3.,0.],[0.,0.,1.]]).unwrap();
   assert_eq!(vals,[1.0,2.0,3.0]);
   let r=bli_newton3d_solve(|x| [x[0]-2.0,x[1]+1.0,x[2]],
     |_| [[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]], None::<fn(&[f32;3],&mut [f32;3],&mut [f32;3])->bool>,
     1e-6, 10, false, [0.,0.,0.]).unwrap();
   assert!((r[0]-2.0).abs()<1e-5); } }
