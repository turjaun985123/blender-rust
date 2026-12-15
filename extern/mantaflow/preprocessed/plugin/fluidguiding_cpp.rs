//! Rust port of Mantaflow `plugin/fluidguiding.cpp` (preprocessed
//! upstream): primal-dual (ADMM) fluid guiding with separable Gaussian
//! blur.
//!
//! Third-party code: Mantaflow fluid solver framework, Apache License 2.0
//! (see `extern/mantaflow/README.blender`). Independent Rust
//! reimplementation of the public behaviour. Generated Python
//! registration (`_W_*`/`PbRegister_*`) and TBB `KernelBase` scaffolding
//! are not ported. The upstream globals (`gBlurPrecomputed`,
//! `gBlurKernelRadius`, `gBlurKernel`) become an explicit
//! [`BlurPrecomp`] value, and the pressure projection reused from
//! `pressure.cpp` is a caller-supplied closure.

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/plugin/fluidguiding.cpp";
pub const ORIGINAL_LINES: u32 = 801;
pub const STATUS: &str =
    "written-partial: PbRegister/Python wrappers, TBB KernelBase scaffolding unported; blur globals replaced by explicit state, pressure solve is a callback";

pub type Real = f32;
pub type Vec3 = [Real; 3];

pub const TYPE_OBSTACLE: i32 = 2;

/// Dense grid, x-fastest, standing in for `Grid<T>`/`MACGrid`/`FlagGrid`.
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
}

pub type MacGrid = Grid<Vec3>;
pub type RealGrid = Grid<Real>;
pub type FlagGrid = Grid<i32>;

impl MacGrid {
    pub fn max_abs(&self) -> Real {
        self.data
            .iter()
            .flat_map(|v| v.iter())
            .fold(0.0, |m, x| m.max(x.abs()))
    }
    fn combine(&mut self, other: &MacGrid, f: impl Fn(Vec3, Vec3) -> Vec3) {
        for (a, b) in self.data.iter_mut().zip(&other.data) {
            *a = f(*a, *b);
        }
    }
    pub fn add(&mut self, other: &MacGrid) {
        self.combine(other, |a, b| [a[0] + b[0], a[1] + b[1], a[2] + b[2]]);
    }
    pub fn sub(&mut self, other: &MacGrid) {
        self.combine(other, |a, b| [a[0] - b[0], a[1] - b[1], a[2] - b[2]]);
    }
    pub fn add_scaled(&mut self, other: &MacGrid, s: Real) {
        self.combine(other, |a, b| [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]]);
    }
    pub fn mult(&mut self, other: &MacGrid) {
        self.combine(other, |a, b| [a[0] * b[0], a[1] * b[1], a[2] * b[2]]);
    }
    pub fn mult_const(&mut self, s: Real) {
        for v in &mut self.data {
            *v = [v[0] * s, v[1] * s, v[2] * s];
        }
    }
}

fn is_obstacle(flags: &FlagGrid, i: usize, j: usize, k: usize) -> bool {
    flags.data[flags.index(i, j, k)] & TYPE_OBSTACLE != 0
}

/// `get1DGaussianBlurKernel`: upstream builds it from a 2-D Gaussian
/// sampled along a row (x fixed at -(n-1)/2), then normalises to sum 1.
/// That quirk is preserved.
pub fn gaussian_blur_kernel_1d(n: usize, sigma: i32) -> Vec<Real> {
    let sigma = sigma as Real;
    let x = -((n - 1) as Real) * 0.5;
    let mut g: Vec<Real> = (0..n)
        .map(|j| {
            let y = j as Real - (n - 1) as Real * 0.5;
            1.0 / (2.0 * std::f32::consts::PI * sigma * sigma)
                * (-(x * x + y * y) / (2.0 * sigma * sigma)).exp()
        })
        .collect();
    let sum: Real = g.iter().sum();
    if sum != 0.0 {
        for v in &mut g {
            *v /= sum;
        }
    }
    g
}

/// `apply1DKernelDirX/Y/Z`: convolve along one axis, kernel flipped,
/// out-of-range taps skipped (not renormalised), accumulating into a
/// zeroed output.
pub fn apply_1d_kernel_dir(input: &MacGrid, kernel: &[Real], axis: usize) -> MacGrid {
    let mut out = MacGrid::new(input.size, [0.0; 3]);
    let kn = kernel.len();
    let centre = (kn / 2) as i32;
    let [nx, ny, nz] = input.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let coord = [i as i32, j as i32, k as i32];
                let mut acc = [0.0; 3];
                for m in 0..kn {
                    let mut src = coord;
                    src[axis] = coord[axis] - centre + m as i32;
                    if src[axis] < 0 {
                        continue;
                    }
                    if src[axis] >= input.size[axis] as i32 {
                        break;
                    }
                    let v = input.data[input.index(src[0] as usize, src[1] as usize, src[2] as usize)];
                    let w = kernel[kn - 1 - m];
                    acc = [acc[0] + v[0] * w, acc[1] + v[1] * w, acc[2] + v[2] * w];
                }
                let idx = out.index(i, j, k);
                out.data[idx] = acc;
            }
        }
    }
    out
}

/// `applySeparableKernel2D/3D`: blur axis by axis, then restore the
/// original velocity in obstacle cells and their +x/+y(/+z) neighbours.
pub fn apply_separable_kernel(grid: &mut MacGrid, flags: &FlagGrid, kernel: &[Real]) {
    let orig = grid.clone();
    let axes = if grid.is_3d() { 3 } else { 2 };
    let mut cur = grid.clone();
    for axis in 0..axes {
        cur = apply_1d_kernel_dir(&cur, kernel, axis);
    }
    *grid = cur;
    let [nx, ny, nz] = grid.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let near_obstacle = is_obstacle(flags, i, j, k)
                    || (i > 0 && is_obstacle(flags, i - 1, j, k))
                    || (j > 0 && is_obstacle(flags, i, j - 1, k))
                    || (grid.is_3d() && k > 0 && is_obstacle(flags, i, j, k - 1));
                if near_obstacle {
                    let idx = grid.index(i, j, k);
                    grid.data[idx] = orig.data[idx];
                }
            }
        }
    }
}

/// Stopping-criterion norms/tolerances (`getRNorm` etc.).
pub fn r_norm(x: &MacGrid, z: &MacGrid) -> Real {
    let mut r = x.clone();
    r.sub(z);
    r.max_abs()
}
pub fn s_norm(rho: Real, z: &MacGrid, z_prev: &MacGrid) -> Real {
    let mut s = z_prev.clone();
    s.sub(z);
    s.mult_const(rho);
    s.max_abs()
}
pub fn eps_pri(eps_abs: Real, eps_rel: Real, x: &MacGrid, z: &MacGrid) -> Real {
    let dim: Real = if x.is_3d() { 3.0 } else { 2.0 };
    dim.sqrt() * eps_abs + eps_rel * x.max_abs().max(z.max_abs())
}
pub fn eps_dual(eps_abs: Real, eps_rel: Real, y: &MacGrid) -> Real {
    let dim: Real = if y.is_3d() { 3.0 } else { 2.0 };
    dim.sqrt() * eps_abs + eps_rel * y.max_abs()
}

/// `getSpiralVelocity`: tangential unit field about the domain centre,
/// scaled by `strength` (test scene; optionally through all z layers).
pub fn spiral_velocity(flags: &FlagGrid, vel: &mut MacGrid, strength: Real, with_3d: bool) {
    let [nx, ny, nz_full] = flags.size;
    let nz = if with_3d { nz_full } else { 1 };
    let (mid_x, mid_y) = (0.5 * (nx - 1) as Real, 0.5 * (ny - 1) as Real);
    for k in 0..nz.min(vel.size[2]) {
        for j in 0..ny {
            for i in 0..nx {
                let (dx, dy) = (mid_x - i as Real, mid_y - j as Real);
                let hyp = (dx * dx + dy * dy).sqrt();
                if hyp > 0.0 {
                    let idx = vel.index(i, j, k);
                    vel.data[idx][0] = dy / hyp;
                    vel.data[idx][1] = -dx / hyp;
                }
            }
        }
    }
    vel.mult_const(strength);
}

/// `setGradientYWeight`: linear ramp of the guiding weight in y.
pub fn set_gradient_y_weight(
    w: &mut RealGrid,
    min_y: usize,
    max_y: usize,
    val_at_min: Real,
    val_at_max: Real,
) {
    let [nx, ny, nz] = w.size;
    for k in 0..nz {
        for j in 0..ny {
            if j < min_y || j > max_y {
                continue;
            }
            let val = if val_at_max == val_at_min || max_y == min_y {
                val_at_min
            } else {
                let ratio = (j - min_y) as Real / (max_y - min_y) as Real;
                ratio * val_at_max + (1.0 - ratio) * val_at_min
            };
            for i in 0..nx {
                let idx = w.index(i, j, k);
                w.data[idx] = val;
            }
        }
    }
}

/// Explicit replacement for the upstream blur globals. Only a single
/// blur radius is supported, as upstream.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlurPrecomp {
    pub radius: Option<i32>,
    pub kernel: Vec<Real>,
}

impl BlurPrecomp {
    /// `ADMM_precompute_Separable`.
    pub fn precompute(&mut self, blur_radius: i32) {
        if let Some(existing) = self.radius {
            assert_eq!(existing, blur_radius, "more than a single blur radius not supported");
            return;
        }
        let kernel_size = (2 * blur_radius + 1) as usize;
        self.kernel = gaussian_blur_kernel_1d(kernel_size, kernel_size as i32);
        self.radius = Some(blur_radius);
    }
    /// `releaseBlurPrecomp`.
    pub fn release(&mut self) {
        self.radius = None;
        self.kernel.clear();
    }
    /// `applySeparableGaussianBlur`.
    pub fn blur(&self, grid: &mut MacGrid, flags: &FlagGrid) {
        assert!(self.radius.is_some(), "blur kernel not precomputed");
        apply_separable_kernel(grid, flags, &self.kernel);
    }
}

/// `applyApproxInvM`: v = invA v - 2 invA G G invA v (G = blur).
pub fn apply_approx_inv_m(v: &mut MacGrid, flags: &FlagGrid, inv_a: &MacGrid, blur: &BlurPrecomp) {
    let mut v_new = v.clone();
    v_new.mult(inv_a);
    blur.blur(&mut v_new, flags);
    blur.blur(&mut v_new, flags);
    v_new.mult_const(2.0);
    v_new.mult(inv_a);
    v.mult(inv_a);
    v.sub(&v_new);
}

/// `precomputeQ`: Q = 2 G G (velT - velC) - sigma velC.
pub fn precompute_q(
    flags: &FlagGrid,
    vel_t_region: &MacGrid,
    vel_c: &MacGrid,
    sigma: Real,
    blur: &BlurPrecomp,
) -> MacGrid {
    let mut q = vel_t_region.clone();
    q.sub(vel_c);
    blur.blur(&mut q, flags);
    blur.blur(&mut q, flags);
    q.mult_const(2.0);
    q.add_scaled(vel_c, -sigma);
    q
}

/// `precomputeInvA`: elementwise 1 / max(2 w^2 + sigma, 0.01), all comps.
pub fn precompute_inv_a(weight: &RealGrid, sigma: Real) -> MacGrid {
    let mut inv_a = MacGrid::new(weight.size, [0.0; 3]);
    for (dst, &w) in inv_a.data.iter_mut().zip(&weight.data) {
        let val = (2.0 * w * w + sigma).max(0.01);
        *dst = [1.0 / val; 3];
    }
    inv_a
}

/// `prox_f`: v = approxInvM(sigma v + Q) + velC.
pub fn prox_f(
    v: &mut MacGrid,
    flags: &FlagGrid,
    q: &MacGrid,
    vel_c: &MacGrid,
    sigma: Real,
    inv_a: &MacGrid,
    blur: &BlurPrecomp,
) {
    v.mult_const(sigma);
    v.add(q);
    apply_approx_inv_m(v, flags, inv_a, blur);
    v.add(vel_c);
}

/// Parameters of `PD_fluid_guiding` with upstream defaults.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuidingParams {
    pub blur_radius: i32,
    pub theta: Real,
    pub tau: Real,
    pub sigma: Real,
    pub eps_rel: Real,
    pub eps_abs: Real,
    pub max_iters: usize,
}

impl Default for GuidingParams {
    fn default() -> Self {
        Self {
            blur_radius: 5,
            theta: 1.0,
            tau: 1.0,
            sigma: 1.0,
            eps_rel: 1e-3,
            eps_abs: 1e-3,
            max_iters: 200,
        }
    }
}

/// `PD_fluid_guiding`: primal-dual iterations alternating the guiding
/// proximal step (x), pressure projection (z, via `solve_pressure`) and
/// dual update (y), stopping on the dual residual. Returns iterations run.
pub fn pd_fluid_guiding(
    vel: &mut MacGrid,
    vel_t: &MacGrid,
    flags: &FlagGrid,
    weight: &RealGrid,
    params: &GuidingParams,
    blur: &mut BlurPrecomp,
    solve_pressure: &mut dyn FnMut(&mut MacGrid),
) -> usize {
    let vel_c = vel.clone();
    let zero = MacGrid::new(vel.size, [0.0; 3]);
    let (mut x, mut y, mut z) = (zero.clone(), zero.clone(), zero);
    blur.precompute(params.blur_radius);
    let q = precompute_q(flags, vel_t, &vel_c, params.sigma, blur);
    let inv_a = precompute_inv_a(weight, params.sigma);
    let mut iter = 0;
    for it in 0..params.max_iters {
        iter = it;
        // x-update
        let x0 = x.clone();
        x.mult_const(1.0 / params.sigma);
        x.add(&y);
        prox_f(&mut x, flags, &q, &vel_c, params.sigma, &inv_a, blur);
        x.mult_const(-params.sigma);
        x.add_scaled(&y, params.sigma);
        x.add(&x0);
        // z-update (pressure projection)
        let z0 = z.clone();
        z.add_scaled(&x, -params.tau);
        solve_pressure(&mut z);
        // y-update
        y = z.clone();
        y.sub(&z0);
        y.mult_const(params.theta);
        y.add(&z);
        if it > 0 && r_norm(&z, &z0) < eps_dual(params.eps_abs, params.eps_rel, &z) {
            break;
        }
    }
    *vel = z;
    iter
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernel_normalised_and_symmetric() {
        let g = gaussian_blur_kernel_1d(5, 5);
        assert!((g.iter().sum::<Real>() - 1.0).abs() < 1e-6);
        assert!((g[0] - g[4]).abs() < 1e-7);
        assert!(g[2] > g[0]);
    }

    #[test]
    fn separable_blur_preserves_obstacle_cells() {
        let mut flags = FlagGrid::new([5, 5, 1], 0);
        let idx = flags.index(2, 2, 0);
        flags.data[idx] = TYPE_OBSTACLE;
        let mut vel = MacGrid::new([5, 5, 1], [1.0, 0.0, 0.0]);
        vel.data[idx] = [7.0, 0.0, 0.0];
        apply_separable_kernel(&mut vel, &flags, &gaussian_blur_kernel_1d(3, 3));
        assert_eq!(vel.data[idx][0], 7.0);
    }

    #[test]
    fn spiral_is_tangential() {
        let flags = FlagGrid::new([5, 5, 1], 0);
        let mut vel = MacGrid::new([5, 5, 1], [0.0; 3]);
        spiral_velocity(&flags, &mut vel, 2.0, false);
        // Right of centre: diff = (-2, 0) -> vel = (0, +2) after scaling.
        assert_eq!(vel.data[vel.index(4, 2, 0)], [0.0, 2.0, 0.0]);
        assert_eq!(vel.data[vel.index(2, 2, 0)], [0.0, 0.0, 0.0]);
    }

    #[test]
    fn guiding_with_identity_projection_converges() {
        let flags = FlagGrid::new([6, 6, 1], 0);
        let weight = RealGrid::new([6, 6, 1], 1.0);
        let mut vel = MacGrid::new([6, 6, 1], [0.0; 3]);
        let vel_t = MacGrid::new([6, 6, 1], [1.0, 0.0, 0.0]);
        let mut blur = BlurPrecomp::default();
        let params = GuidingParams { blur_radius: 1, max_iters: 50, ..Default::default() };
        let iters = pd_fluid_guiding(&mut vel, &vel_t, &flags, &weight, &params, &mut blur, &mut |_| {});
        assert!(iters < 50);
        assert!(vel.max_abs() > 0.0);
    }
}
