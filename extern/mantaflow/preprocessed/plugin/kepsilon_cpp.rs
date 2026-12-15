//! Rust port of Mantaflow `plugin/kepsilon.cpp` (preprocessed upstream):
//! k-epsilon turbulence model plugins.
//!
//! Third-party code: Mantaflow fluid solver framework, Apache License 2.0
//! (see `extern/mantaflow/README.blender`). Independent Rust
//! reimplementation of the public behaviour. Generated Python registration
//! (`_W_*`/`PbRegister_*`), TBB `KernelBase` scaffolding, solver-parent
//! `getDt()` lookup, and the external `GetCentered`/`FillInBoundary`/
//! `LaplaceOp`/`GetComponent`/`SetComponent` operators are not ported as
//! such: centred velocity, boundary fill and the Laplacian are computed
//! locally here, and `dt` is explicit.

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/plugin/kepsilon.cpp";
pub const ORIGINAL_LINES: u32 = 578;
pub const STATUS: &str =
    "written-partial: PbRegister/Python wrappers, TBB KernelBase scaffolding, FluidSolver dt lookup, exact GetCentered/FillInBoundary/LaplaceOp boundary semantics unported";

pub type Real = f32;
pub type Vec3 = [Real; 3];

// k-epsilon model constants (upstream values).
pub const KE_CMU: Real = 0.09;
pub const KE_C1: Real = 1.44;
pub const KE_C2: Real = 1.92;
pub const KE_S1: Real = 1.0;
pub const KE_S2: Real = 1.3;
pub const KE_U0: Real = 1.0;
// Limiters.
pub const KE_IMIN: Real = 2e-3;
pub const KE_IMAX: Real = 1.0;
pub const KE_NU_MIN: Real = 1e-3;
pub const KE_NU_MAX: Real = 5.0;

/// Dense grid, x-fastest, standing in for `Grid<T>`.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid<T: Clone> {
    pub size: [usize; 3],
    pub data: Vec<T>,
}

impl<T: Clone> Grid<T> {
    pub fn new(size: [usize; 3], fill: T) -> Self {
        Self { size, data: vec![fill; size[0] * size[1] * size[2]] }
    }
    pub fn is_3d(&self) -> bool {
        self.size[2] > 1
    }
    pub fn index(&self, i: usize, j: usize, k: usize) -> usize {
        (k * self.size[1] + j) * self.size[0] + i
    }
    /// Clamped access, so stencil code can probe neighbours at borders.
    pub fn get_clamped(&self, i: i32, j: i32, k: i32) -> &T {
        let c = |v: i32, n: usize| v.clamp(0, n as i32 - 1) as usize;
        &self.data[self.index(c(i, self.size[0]), c(j, self.size[1]), c(k, self.size[2]))]
    }
}

pub type RealGrid = Grid<Real>;
pub type Vec3Grid = Grid<Vec3>;
/// MAC (staggered face) velocity, stored per cell as upstream `MACGrid`.
pub type MacGrid = Grid<Vec3>;

fn square(x: Real) -> Real {
    x * x
}
fn k_limits() -> (Real, Real) {
    (
        1.5 * square(KE_U0) * square(KE_IMIN),
        1.5 * square(KE_U0) * square(KE_IMAX),
    )
}

/// `KnTurbulenceClamp`: clamp k, then rescale eps so the turbulent
/// viscosity nu = Cmu k^2 / eps stays within [min_nu, max_nu].
pub fn turbulence_clamp(
    kgrid: &mut RealGrid,
    egrid: &mut RealGrid,
    min_k: Real,
    max_k: Real,
    min_nu: Real,
    max_nu: Real,
) {
    for idx in 0..kgrid.data.len().min(egrid.data.len()) {
        let mut eps = egrid.data[idx];
        let ke = kgrid.data[idx].clamp(min_k, max_k);
        let nu = KE_CMU * square(ke) / eps;
        if nu > max_nu {
            eps = KE_CMU * square(ke) / max_nu;
        }
        if nu < min_nu {
            eps = KE_CMU * square(ke) / min_nu;
        }
        kgrid.data[idx] = ke;
        egrid.data[idx] = eps;
    }
}

/// Cell-centred velocity from MAC faces (local stand-in for `GetCentered`
/// plus one layer of boundary fill by clamping).
pub fn centered_velocity(vel: &MacGrid) -> Vec3Grid {
    let mut out = Vec3Grid::new(vel.size, [0.0; 3]);
    let [nx, ny, nz] = vel.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let c = vel.data[vel.index(i, j, k)];
                let px = vel.get_clamped(i as i32 + 1, j as i32, k as i32)[0];
                let py = vel.get_clamped(i as i32, j as i32 + 1, k as i32)[1];
                let pz = if vel.is_3d() {
                    vel.get_clamped(i as i32, j as i32, k as i32 + 1)[2]
                } else {
                    c[2]
                };
                let idx = out.index(i, j, k);
                out.data[idx] = [0.5 * (c[0] + px), 0.5 * (c[1] + py), 0.5 * (c[2] + pz)];
            }
        }
    }
    out
}

/// `KnComputeProduction`: production = 2 nu_t |S|^2 from the strain rate
/// of the centred velocity plus MAC diagonal differences.
#[allow(clippy::too_many_arguments)]
pub fn compute_production(
    vel: &MacGrid,
    vel_center: &Vec3Grid,
    ke: &RealGrid,
    eps: &RealGrid,
    prod: &mut RealGrid,
    nu_t: &mut RealGrid,
    strain: Option<&mut RealGrid>,
    pscale: Real,
) {
    let mut strain = strain;
    let [nx, ny, nz] = vel.size;
    let (k_lo, k_hi) = if vel.is_3d() { (1, nz - 1) } else { (0, 1) };
    for k in k_lo..k_hi {
        for j in 1..ny.saturating_sub(1) {
            for i in 1..nx.saturating_sub(1) {
                let idx = vel.index(i, j, k);
                let cur_eps = eps.data[idx];
                if cur_eps <= 0.0 {
                    prod.data[idx] = 0.0;
                    nu_t.data[idx] = 0.0;
                    if let Some(s) = strain.as_deref_mut() {
                        s.data[idx] = 0.0;
                    }
                    continue;
                }
                let cur_nu = KE_CMU * square(ke.data[idx]) / cur_eps;
                let v = vel.data[idx];
                let diag = [
                    vel.get_clamped(i as i32 + 1, j as i32, k as i32)[0] - v[0],
                    vel.get_clamped(i as i32, j as i32 + 1, k as i32)[1] - v[1],
                    vel.get_clamped(i as i32, j as i32, k as i32 + 1)[2] - v[2],
                ];
                let grad = |axis: usize| -> Vec3 {
                    let (mut p, mut m) = ([i as i32, j as i32, k as i32], [i as i32, j as i32, k as i32]);
                    p[axis] += 1;
                    m[axis] -= 1;
                    let a = vel_center.get_clamped(p[0], p[1], p[2]);
                    let b = vel_center.get_clamped(m[0], m[1], m[2]);
                    [0.5 * (a[0] - b[0]), 0.5 * (a[1] - b[1]), 0.5 * (a[2] - b[2])]
                };
                let (ux, uy, uz) = (grad(0), grad(1), grad(2));
                let s12 = 0.5 * (ux[1] + uy[0]);
                let s13 = 0.5 * (ux[2] + uz[0]);
                let s23 = 0.5 * (uy[2] + uz[1]);
                let s2 = square(diag[0])
                    + square(diag[1])
                    + square(diag[2])
                    + 2.0 * (square(s12) + square(s13) + square(s23));
                prod.data[idx] = 2.0 * cur_nu * s2 * pscale;
                nu_t.data[idx] = cur_nu;
                if let Some(s) = strain.as_deref_mut() {
                    s.data[idx] = s2.sqrt();
                }
            }
        }
    }
}

/// `KEpsilonComputeProduction`: clamp, centre velocity, production.
pub fn k_epsilon_compute_production(
    vel: &MacGrid,
    k: &mut RealGrid,
    eps: &mut RealGrid,
    prod: &mut RealGrid,
    nu_t: &mut RealGrid,
    strain: Option<&mut RealGrid>,
    pscale: Real,
) {
    let vcenter = centered_velocity(vel);
    let (min_k, max_k) = k_limits();
    turbulence_clamp(k, eps, min_k, max_k, KE_NU_MIN, KE_NU_MAX);
    compute_production(vel, &vcenter, k, eps, prod, nu_t, strain, pscale);
}

/// `KnAddTurbulenceSource`: explicit source step for k and eps.
pub fn add_turbulence_source(kgrid: &mut RealGrid, egrid: &mut RealGrid, pgrid: &RealGrid, dt: Real) {
    for idx in 0..kgrid.data.len().min(egrid.data.len()).min(pgrid.data.len()) {
        let (eps, prod) = (egrid.data[idx], pgrid.data[idx]);
        let mut ke = kgrid.data[idx];
        if ke <= 0.0 {
            ke = 1e-3; // pre-clamp to avoid nan
        }
        let new_k = ke + dt * (prod - eps);
        let mut new_eps = eps + dt * (prod * KE_C1 - eps * KE_C2) * (eps / ke);
        if new_eps <= 0.0 {
            new_eps = 1e-4;
        }
        kgrid.data[idx] = new_k;
        egrid.data[idx] = new_eps;
    }
}

/// `KEpsilonSources`: source step then clamp.
pub fn k_epsilon_sources(k: &mut RealGrid, eps: &mut RealGrid, prod: &RealGrid, dt: Real) {
    add_turbulence_source(k, eps, prod, dt);
    let (min_k, max_k) = k_limits();
    turbulence_clamp(k, eps, min_k, max_k, KE_NU_MIN, KE_NU_MAX);
}

/// `KEpsilonBcs`: seed k/eps from turbulence intensity and viscosity,
/// either everywhere (`fill_area`) or in obstacle cells only.
/// `is_obstacle` mirrors `FlagGrid::isObstacle` per flat index.
pub fn k_epsilon_bcs(
    is_obstacle: &[bool],
    k: &mut RealGrid,
    eps: &mut RealGrid,
    intensity: Real,
    nu: Real,
    fill_area: bool,
) {
    let vk = 1.5 * square(KE_U0) * square(intensity);
    let ve = KE_CMU * square(vk) / nu;
    for idx in 0..k.data.len().min(eps.data.len()) {
        if fill_area || is_obstacle.get(idx).copied().unwrap_or(false) {
            k.data[idx] = vk;
            eps.data[idx] = ve;
        }
    }
}

/// Discrete Laplacian (local stand-in for `LaplaceOp`), clamped borders.
pub fn laplacian(grid: &RealGrid) -> RealGrid {
    let mut out = RealGrid::new(grid.size, 0.0);
    let [nx, ny, nz] = grid.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let (i, j, k) = (i as i32, j as i32, k as i32);
                let c = *grid.get_clamped(i, j, k);
                let mut sum = grid.get_clamped(i + 1, j, k)
                    + grid.get_clamped(i - 1, j, k)
                    + grid.get_clamped(i, j + 1, k)
                    + grid.get_clamped(i, j - 1, k)
                    - 4.0 * c;
                if grid.is_3d() {
                    sum += grid.get_clamped(i, j, k + 1) + grid.get_clamped(i, j, k - 1) - 2.0 * c;
                }
                let idx = out.index(i as usize, j as usize, k as usize);
                out.data[idx] = sum;
            }
        }
    }
    out
}

/// `ApplyGradDiff`: res = laplacian(grid) * nu * dt / sigma.
/// Not unconditionally stable upstream either; substepping is the caller's.
pub fn apply_grad_diff(grid: &RealGrid, nu: &RealGrid, dt: Real, sigma: Real) -> RealGrid {
    let mut res = laplacian(grid);
    for idx in 0..res.data.len() {
        res.data[idx] *= nu.data[idx] * dt / sigma;
    }
    res
}

/// `KEpsilonGradientDiffusion`: diffuse k (sigma KE_S1), eps (KE_S2) and
/// optionally each MAC velocity component (sigma_u, default 4.0 upstream).
pub fn k_epsilon_gradient_diffusion(
    k: &mut RealGrid,
    eps: &mut RealGrid,
    nu_t: &RealGrid,
    dt: Real,
    sigma_u: Real,
    vel: Option<&mut MacGrid>,
) {
    let res = apply_grad_diff(k, nu_t, dt, KE_S1);
    for (a, b) in k.data.iter_mut().zip(&res.data) {
        *a += b;
    }
    let res = apply_grad_diff(eps, nu_t, dt, KE_S2);
    for (a, b) in eps.data.iter_mut().zip(&res.data) {
        *a += b;
    }
    if let Some(vel) = vel {
        for comp in 0..3 {
            let mut vc = RealGrid::new(vel.size, 0.0);
            for (dst, src) in vc.data.iter_mut().zip(&vel.data) {
                *dst = src[comp];
            }
            let res = apply_grad_diff(&vc, nu_t, dt, sigma_u);
            for (cell, delta) in vel.data.iter_mut().zip(&res.data) {
                cell[comp] += delta;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_rescales_eps_to_nu_bounds() {
        let mut k = RealGrid::new([1, 1, 1], 1.0);
        let mut eps = RealGrid::new([1, 1, 1], 1e-6); // nu huge
        turbulence_clamp(&mut k, &mut eps, 0.0, 2.0, KE_NU_MIN, KE_NU_MAX);
        let nu = KE_CMU * k.data[0] * k.data[0] / eps.data[0];
        assert!((nu - KE_NU_MAX).abs() < 1e-5);
    }

    #[test]
    fn source_step_moves_k_toward_production() {
        let mut k = RealGrid::new([1, 1, 1], 0.1);
        let mut eps = RealGrid::new([1, 1, 1], 0.05);
        let prod = RealGrid::new([1, 1, 1], 0.2);
        add_turbulence_source(&mut k, &mut eps, &prod, 0.1);
        assert!((k.data[0] - 0.115).abs() < 1e-6);
        assert!(eps.data[0] > 0.05);
    }

    #[test]
    fn bcs_seed_values() {
        let mut k = RealGrid::new([2, 1, 1], 0.0);
        let mut eps = RealGrid::new([2, 1, 1], 0.0);
        k_epsilon_bcs(&[true, false], &mut k, &mut eps, 0.1, 0.01, false);
        assert!((k.data[0] - 0.015).abs() < 1e-7);
        assert_eq!(k.data[1], 0.0);
        assert!(eps.data[0] > 0.0);
    }

    #[test]
    fn uniform_field_has_no_production() {
        let vel = MacGrid::new([4, 4, 1], [1.0, 0.0, 0.0]);
        let mut k = RealGrid::new([4, 4, 1], 0.1);
        let mut eps = RealGrid::new([4, 4, 1], 0.1);
        let (mut prod, mut nu_t) = (RealGrid::new([4, 4, 1], -1.0), RealGrid::new([4, 4, 1], -1.0));
        k_epsilon_compute_production(&vel, &mut k, &mut eps, &mut prod, &mut nu_t, None, 1.0);
        assert!(prod.data[prod.index(2, 2, 0)].abs() < 1e-6);
        assert!(nu_t.data[nu_t.index(2, 2, 0)] > 0.0);
    }
}
