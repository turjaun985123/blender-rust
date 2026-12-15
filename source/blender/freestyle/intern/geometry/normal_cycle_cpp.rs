//! normal_cycle.cpp: begin/end, eigen sort by absolute value (OGF).
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/normal_cycle.cpp";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";
pub type Vec3r = [f64; 3];
/// Jacobi eigen for packed 3x3 (same scheme as matrix_util.cpp).
fn eigen3(mat: &[f64; 6]) -> ([Vec3r; 3], [f64; 3]) {
    let idx = |i: usize, j: usize| { let (lo, hi) = if i <= j { (i, j) } else { (j, i) };
        hi * (hi + 1) / 2 + lo };
    let mut a: Vec<Vec<f64>> = (0..3).map(|i|
        (0..3).map(|j| mat[idx(i, j)]).collect()).collect();
    let mut v: Vec<Vec<f64>> = (0..3).map(|i|
        (0..3).map(|j| if i == j { 1.0 } else { 0.0 }).collect()).collect();
    for _ in 0..100 {
        let off = a[0][1].abs() + a[0][2].abs() + a[1][2].abs();
        if off < 1e-12 { break; }
        for l in 0..2 { for m in (l + 1)..3 {
            if a[l][m].abs() < 1e-15 { continue; }
            let delta = a[l][l] - a[m][m];
            let x = if delta == 0.0 { -std::f64::consts::FRAC_PI_4 }
                    else { -((2.0 * a[l][m]) / delta).atan() / 2.0 };
            let (s, c) = (x.sin(), x.cos());
            for i in 0..3 {
                if i != l && i != m {
                    let (ail, aim) = (a[i][l], a[i][m]);
                    a[i][l] = ail * c - aim * s; a[l][i] = a[i][l];
                    a[i][m] = ail * s + aim * c; a[m][i] = a[i][m]; }
                let (vil, vim) = (v[l][i], v[m][i]);
                v[l][i] = c * vil - s * vim;
                v[m][i] = s * vil + c * vim; }
            let (all, amm, alm) = (a[l][l], a[m][m], a[l][m]);
            let xx = 2.0 * alm * s * c;
            a[l][l] = all * c * c + amm * s * s - xx;
            a[m][m] = all * s * s + amm * c * c + xx;
            a[l][m] = 0.0; a[m][l] = 0.0; } } }
    let mut vals = [a[0][0], a[1][1], a[2][2]];
    let mut index = [0usize, 1, 2];
    for i in 0..2 { let (mut x, mut k) = (vals[i], i);
        for j in (i + 1)..3 { if x < vals[j] { k = j; x = vals[j]; } }
        vals[k] = vals[i]; vals[i] = x; index.swap(k, i); }
    let vecs = [ [v[index[0]][0], v[index[0]][1], v[index[0]][2]],
                 [v[index[1]][0], v[index[1]][1], v[index[1]][2]],
                 [v[index[2]][0], v[index[2]][1], v[index[2]][2]] ];
    (vecs, vals) }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NormalCycle { pub axis: [Vec3r; 3], pub eigen_value: [f64; 3],
    pub m: [f64; 6], pub i: [usize; 3] }
impl Default for NormalCycle {
    fn default() -> Self { Self { axis: [[0.0; 3]; 3], eigen_value: [0.0; 3],
        m: [0.0; 6], i: [0, 1, 2] } } }
impl NormalCycle {
    pub fn begin(&mut self) { self.m = [0.0; 6]; }
    pub fn accumulate(&mut self, edge: Vec3r, angle: f64, neigh_area: f64) {
        let norm = (edge[0]*edge[0] + edge[1]*edge[1] + edge[2]*edge[2]).sqrt();
        let s = angle * neigh_area / norm;
        self.m[0] += s*edge[0]*edge[0]; self.m[1] += s*edge[0]*edge[1];
        self.m[2] += s*edge[1]*edge[1]; self.m[3] += s*edge[0]*edge[2];
        self.m[4] += s*edge[1]*edge[2]; self.m[5] += s*edge[2]*edge[2]; }
    pub fn end(&mut self) {
        let (vecs, vals) = eigen3(&self.m);
        self.axis = vecs; self.eigen_value = vals;
        for ax in &mut self.axis {
            let l = (ax[0]*ax[0] + ax[1]*ax[1] + ax[2]*ax[2]).sqrt();
            if l > 0.0 { for c in ax.iter_mut() { *c /= l; } } }
        self.i = [0, 1, 2];
        let (mut l0, mut l1, mut l2) = (vals[0].abs(), vals[1].abs(), vals[2].abs());
        if l1 > l0 { std::mem::swap(&mut l0, &mut l1); self.i.swap(0, 1); }
        if l2 > l1 { std::mem::swap(&mut l1, &mut l2); self.i.swap(1, 2); }
        if l1 > l0 { std::mem::swap(&mut l0, &mut l1); self.i.swap(0, 1); } }
    pub fn eigen_vector(&self, i: usize) -> Vec3r { self.axis[self.i[i]] }
    pub fn eigen_value_at(&self, i: usize) -> f64 { self.eigen_value[self.i[i]] }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut nc = NormalCycle::default();
        nc.begin(); nc.accumulate([1.0, 0.0, 0.0], 3.0, 1.0);
        nc.accumulate([0.0, 1.0, 0.0], 1.0, 1.0);
        nc.end();
        // largest |eigenvalue| first in i-order: kmin slot holds 3
        assert!((nc.eigen_value_at(0) - 3.0).abs() < 1e-9, "{:?}", nc.eigen_value);
        assert!((nc.eigen_value_at(2)).abs() < 1e-9);
        let ax = nc.eigen_vector(0);
        assert!((ax[0].abs() - 1.0).abs() < 1e-9); } }
