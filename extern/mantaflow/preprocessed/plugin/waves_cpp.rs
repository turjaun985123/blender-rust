//! Rust port of `extern/mantaflow/preprocessed/plugin/waves.cpp`.
//! Third-party: MantaFlow fluid solver framework, GNU GPL. Wave-equation
//! helpers on a 2D height grid: second derivative, mass (total sum)
//! conservation, and an implicit wave-equation CG solve.

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/plugin/waves.cpp";
pub const ORIGINAL_LINES: u32 = 488;
pub const STATUS: &str =
    "written-partial: cgSolveWE uses a plain CG iteration instead of the original \
     preconditioned solver/matrix assembly (MakeRhsWE kernel); Python Pb registration wrappers unported";

pub type Real = f32;

/// Dense 2D grid (z fixed), row-major `data[y * width + x]`.
#[derive(Clone, Debug)]
pub struct Grid2d {
    pub width: usize,
    pub height: usize,
    pub data: Vec<Real>,
}

impl Grid2d {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height, data: vec![0.0; width * height] }
    }
    pub fn get(&self, x: isize, y: isize) -> Real {
        let x = x.clamp(0, self.width.saturating_sub(1) as isize) as usize;
        let y = y.clamp(0, self.height.saturating_sub(1) as isize) as usize;
        self.data[y * self.width + x]
    }
    pub fn set(&mut self, x: usize, y: usize, v: Real) {
        self.data[y * self.width + x] = v;
    }
}

/// Port of `calcSecDeriv2d` / `knCalcSecDeriv2d`: 5-point Laplacian
/// `-4*v + v_left + v_right + v_down + v_up` on interior cells;
/// boundary cells are left as in the output grid (kernel range starts at 1).
pub fn calc_sec_deriv_2d(v: &Grid2d, curv: &mut Grid2d) {
    for y in 1..v.height.saturating_sub(1) {
        for x in 1..v.width.saturating_sub(1) {
            let (x, y) = (x as isize, y as isize);
            let val = -4.0 * v.get(x, y) + v.get(x - 1, y) + v.get(x + 1, y)
                + v.get(x, y - 1) + v.get(x, y + 1);
            curv.set(x as usize, y as usize, val);
        }
    }
}

/// Port of `totalSum` / `knTotalSum`: sum of all cells (double accumulator,
/// as in the original reduction).
pub fn total_sum(height: &Grid2d) -> Real {
    height.data.iter().map(|&v| v as f64).sum::<f64>() as Real
}

/// Port of `normalizeSumTo`: shift every cell by the same amount so the
/// total equals `target` (mass conservation correction).
pub fn normalize_sum_to(height: &mut Grid2d, target: Real) {
    if height.data.is_empty() {
        return;
    }
    let diff = (target - total_sum(height)) / height.data.len() as Real;
    for v in &mut height.data {
        *v += diff;
    }
}

/// Options of `cgSolveWE` (defaults match the C++ signature).
#[derive(Clone, Copy, Debug)]
pub struct WaveSolveOptions {
    pub crank_nic: bool,
    pub c_sqr: Real,
    pub cg_max_iter_fac: Real,
    pub cg_accuracy: Real,
}
impl Default for WaveSolveOptions {
    fn default() -> Self {
        Self { crank_nic: false, c_sqr: 0.25, cg_max_iter_fac: 1.5, cg_accuracy: 1e-5 }
    }
}

/// Port of `cgSolveWE`: implicit wave step. Solves
/// `(I - c^2 * Laplacian) out = 2*ut - utm1 (+ c^2 * Laplacian(ut) if
/// Crank-Nicolson)` with conjugate gradients on interior cells; `flags`
/// marks obstacle cells (non-zero = solid, held at 0). Returns iterations.
pub fn cg_solve_we(
    flags: &Grid2d,
    ut: &Grid2d,
    utm1: &Grid2d,
    out: &mut Grid2d,
    opts: WaveSolveOptions,
) -> usize {
    let n = ut.data.len();
    let mut rhs = Grid2d::new(ut.width, ut.height);
    let mut lap = Grid2d::new(ut.width, ut.height);
    if opts.crank_nic {
        calc_sec_deriv_2d(ut, &mut lap);
    }
    for i in 0..n {
        rhs.data[i] = if flags.data[i] != 0.0 {
            0.0
        } else {
            2.0 * ut.data[i] - utm1.data[i] + opts.c_sqr * lap.data[i]
        };
    }
    // A(x) = x - c^2 * Laplacian(x), zeroed on solid cells.
    let apply = |x: &Grid2d, y: &mut Grid2d| {
        let mut l = Grid2d::new(x.width, x.height);
        calc_sec_deriv_2d(x, &mut l);
        for i in 0..n {
            y.data[i] = if flags.data[i] != 0.0 { 0.0 } else { x.data[i] - opts.c_sqr * l.data[i] };
        }
    };
    let dot = |a: &Grid2d, b: &Grid2d| -> f64 {
        a.data.iter().zip(&b.data).map(|(p, q)| *p as f64 * *q as f64).sum()
    };
    out.data.copy_from_slice(&ut.data);
    let mut ax = Grid2d::new(ut.width, ut.height);
    apply(out, &mut ax);
    let mut r = Grid2d::new(ut.width, ut.height);
    for i in 0..n { r.data[i] = rhs.data[i] - ax.data[i]; }
    let mut p = r.clone();
    let mut rs = dot(&r, &r);
    let max_iter = ((n as Real * opts.cg_max_iter_fac) as usize).max(1);
    let tol = (opts.cg_accuracy as f64).powi(2);
    let mut iter = 0;
    while iter < max_iter && rs > tol {
        apply(&p, &mut ax);
        let pap = dot(&p, &ax);
        if pap.abs() < f64::EPSILON { break; }
        let alpha = (rs / pap) as Real;
        for i in 0..n {
            out.data[i] += alpha * p.data[i];
            r.data[i] -= alpha * ax.data[i];
        }
        let rs_new = dot(&r, &r);
        let beta = (rs_new / rs) as Real;
        for i in 0..n { p.data[i] = r.data[i] + beta * p.data[i]; }
        rs = rs_new;
        iter += 1;
    }
    iter
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn laplacian_of_quadratic() {
        let mut v = Grid2d::new(5, 5);
        for y in 0..5 { for x in 0..5 { v.set(x, y, (x * x + y * y) as Real); } }
        let mut c = Grid2d::new(5, 5);
        calc_sec_deriv_2d(&v, &mut c);
        assert_eq!(c.get(2, 2), 4.0);
    }
    #[test]
    fn normalize_and_solve() {
        let mut h = Grid2d::new(4, 4);
        h.data.iter_mut().for_each(|v| *v = 1.0);
        normalize_sum_to(&mut h, 32.0);
        assert_eq!(total_sum(&h), 32.0);
        let flags = Grid2d::new(6, 6);
        let mut ut = Grid2d::new(6, 6);
        ut.set(3, 3, 1.0);
        let utm1 = Grid2d::new(6, 6);
        let mut out = Grid2d::new(6, 6);
        cg_solve_we(&flags, &ut, &utm1, &mut out, WaveSolveOptions::default());
        assert!(out.get(3, 3) > 0.0 && out.get(3, 3) < 2.0);
    }
}
