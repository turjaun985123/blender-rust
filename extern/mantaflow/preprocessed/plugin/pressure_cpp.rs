//! Rust port of Mantaflow `plugin/pressure.cpp` (preprocessed upstream):
//! pressure projection — Poisson RHS, ghost-fluid surface treatment,
//! CG solve and velocity correction.
//!
//! Third-party code: Mantaflow fluid solver framework, Apache License 2.0
//! (see `extern/mantaflow/README.blender`). Independent Rust
//! reimplementation of the public behaviour. Generated Python
//! registration (`_W_*`/`PbRegister_*`), TBB `KernelBase` scaffolding,
//! the MIC and multigrid preconditioners (`GridCg`/`GridMg`, including
//! the static-MG registry behind `releaseMG`) are not ported: the solve
//! is plain conjugate gradient with the same matrix, accuracy and
//! iteration cap, so iteration counts will differ from upstream.

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/plugin/pressure.cpp";
pub const ORIGINAL_LINES: u32 = 1526;
pub const STATUS: &str =
    "written-partial: PbRegister/Python wrappers, TBB KernelBase scaffolding, MIC/multigrid preconditioners and static-MG registry (releaseMG) unported; plain CG solve";

pub type Real = f32;
pub type Vec3 = [Real; 3];

// FlagGrid cell types (upstream values).
pub const TYPE_FLUID: i32 = 1;
pub const TYPE_OBSTACLE: i32 = 2;
pub const TYPE_EMPTY: i32 = 4;
pub const TYPE_INFLOW: i32 = 8;
pub const TYPE_OUTFLOW: i32 = 16;
pub const TYPE_OPEN: i32 = 32;

/// Preconditioner selection (`enum Preconditioner`). Only `None` is
/// actually applied by this port; the others are accepted for API
/// compatibility and fall back to plain CG.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Preconditioner {
    None = 0,
    Mic = 1,
    MgDynamic = 2,
    MgStatic = 3,
}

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
    pub fn stride_x(&self) -> i32 {
        1
    }
    pub fn stride_y(&self) -> i32 {
        self.size[0] as i32
    }
    pub fn stride_z(&self) -> i32 {
        (self.size[0] * self.size[1]) as i32
    }
}

pub type RealGrid = Grid<Real>;
pub type MacGrid = Grid<Vec3>;
pub type FlagGrid = Grid<i32>;

impl FlagGrid {
    fn flag(&self, i: i32, j: i32, k: i32) -> i32 {
        // Out-of-domain reads behave as obstacle walls, matching the
        // boundary layer the generated kernels rely on.
        if i < 0
            || j < 0
            || k < 0
            || i >= self.size[0] as i32
            || j >= self.size[1] as i32
            || k >= self.size[2] as i32
        {
            return TYPE_OBSTACLE;
        }
        self.data[self.index(i as usize, j as usize, k as usize)]
    }
    pub fn is_fluid(&self, i: i32, j: i32, k: i32) -> bool {
        self.flag(i, j, k) & TYPE_FLUID != 0
    }
    pub fn is_obstacle(&self, i: i32, j: i32, k: i32) -> bool {
        self.flag(i, j, k) & TYPE_OBSTACLE != 0
    }
    pub fn is_empty(&self, i: i32, j: i32, k: i32) -> bool {
        self.flag(i, j, k) & TYPE_EMPTY != 0
    }
    pub fn is_outflow(&self, i: i32, j: i32, k: i32) -> bool {
        self.flag(i, j, k) & TYPE_OUTFLOW != 0
    }
}

/// Interior iteration bounds shared by the kernels (boundary excluded).
fn interior(size: [usize; 3]) -> (usize, usize) {
    if size[2] > 1 {
        (1, size[2] - 1)
    } else {
        (0, 1)
    }
}

/// Fraction of a cell filled with liquid (`thetaHelper`); inside < outside.
pub fn theta_helper(inside: Real, outside: Real) -> Real {
    let denom = inside - outside;
    if denom > -1e-4 {
        return 0.5;
    }
    (inside / denom).clamp(0.0, 1.0)
}

/// Ghost-fluid factor for the face from `idx` toward `idx + offset`.
pub fn ghost_fluid_helper(phi: &RealGrid, idx: usize, offset: i32, gf_clamp: Real) -> Real {
    let other = (idx as i32 + offset) as usize;
    let alpha = theta_helper(phi.data[idx], phi.data[other]);
    if alpha < gf_clamp {
        gf_clamp
    } else {
        1.0 - 1.0 / alpha
    }
}

/// Surface-tension contribution across a face (`surfTensHelper`).
pub fn surf_tens_helper(
    phi: &RealGrid,
    curv: &RealGrid,
    idx: usize,
    offset: i32,
    surf_tens: Real,
    gf_clamp: Real,
) -> Real {
    let other = (idx as i32 + offset) as usize;
    surf_tens * (curv.data[other] - ghost_fluid_helper(phi, idx, offset, gf_clamp) * curv.data[idx])
}

/// Whether the ghost-fluid fraction at this face hit the clamp.
pub fn ghost_fluid_was_clamped(phi: &RealGrid, idx: usize, offset: i32, gf_clamp: Real) -> bool {
    let other = (idx as i32 + offset) as usize;
    theta_helper(phi.data[idx], phi.data[other]) < gf_clamp
}

/// Optional inputs shared by the pressure entry points.
#[derive(Default)]
pub struct PressureInputs<'a> {
    pub phi: Option<&'a RealGrid>,
    pub per_cell_corr: Option<&'a RealGrid>,
    pub fractions: Option<&'a MacGrid>,
    pub obvel: Option<&'a MacGrid>,
    pub curv: Option<&'a RealGrid>,
}

/// Solver parameters with upstream `solvePressure` defaults.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PressureParams {
    pub cg_accuracy: Real,
    pub gf_clamp: Real,
    pub cg_max_iter_fac: Real,
    pub precondition: bool,
    pub preconditioner: Preconditioner,
    pub enforce_compatibility: bool,
    pub use_l2_norm: bool,
    pub zero_pressure_fixing: bool,
    pub surf_tens: Real,
}

impl Default for PressureParams {
    fn default() -> Self {
        Self {
            cg_accuracy: 1e-3,
            gf_clamp: 1e-4,
            cg_max_iter_fac: 1.5,
            precondition: true,
            preconditioner: Preconditioner::Mic,
            enforce_compatibility: false,
            use_l2_norm: false,
            zero_pressure_fixing: false,
            surf_tens: 0.0,
        }
    }
}

/// `MakeRhs` kernel: negative divergence in fluid cells (optionally
/// fraction/obstacle-velocity weighted), plus surface tension and
/// per-cell correction. Returns (fluid cell count, rhs sum).
pub fn make_rhs(
    flags: &FlagGrid,
    rhs: &mut RealGrid,
    vel: &MacGrid,
    inputs: &PressureInputs<'_>,
    params: &PressureParams,
) -> (usize, f64) {
    let (mut cnt, mut sum) = (0usize, 0.0f64);
    let [nx, ny, _] = flags.size;
    let (k_lo, k_hi) = interior(flags.size);
    let at = |g: &MacGrid, i: usize, j: usize, k: usize| g.data[g.index(i, j, k)];
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let idx = flags.index(i, j, k);
                if !flags.is_fluid(i as i32, j as i32, k as i32) {
                    rhs.data[idx] = 0.0;
                    continue;
                }
                let v = at(vel, i, j, k);
                let mut set = match inputs.fractions {
                    None => {
                        let mut s = v[0] - at(vel, i + 1, j, k)[0] + v[1] - at(vel, i, j + 1, k)[1];
                        if vel.is_3d() {
                            s += v[2] - at(vel, i, j, k + 1)[2];
                        }
                        s
                    }
                    Some(fr) => {
                        let f = at(fr, i, j, k);
                        let mut s = f[0] * v[0]
                            - at(fr, i + 1, j, k)[0] * at(vel, i + 1, j, k)[0]
                            + f[1] * v[1]
                            - at(fr, i, j + 1, k)[1] * at(vel, i, j + 1, k)[1];
                        if vel.is_3d() {
                            s += f[2] * v[2] - at(fr, i, j, k + 1)[2] * at(vel, i, j, k + 1)[2];
                        }
                        if let Some(ob) = inputs.obvel {
                            let o = at(ob, i, j, k);
                            s += (1.0 - f[0]) * o[0]
                                - (1.0 - at(fr, i + 1, j, k)[0]) * at(ob, i + 1, j, k)[0]
                                + (1.0 - f[1]) * o[1]
                                - (1.0 - at(fr, i, j + 1, k)[1]) * at(ob, i, j + 1, k)[1];
                            if ob.is_3d() {
                                s += (1.0 - f[2]) * o[2]
                                    - (1.0 - at(fr, i, j, k + 1)[2]) * at(ob, i, j, k + 1)[2];
                            }
                        }
                        s
                    }
                };
                if let (Some(phi), Some(curv)) = (inputs.phi, inputs.curv) {
                    let (x, y, z) = (flags.stride_x(), flags.stride_y(), flags.stride_z());
                    let (i, j, k) = (i as i32, j as i32, k as i32);
                    for (di, dj, dk, off) in [
                        (-1, 0, 0, -x),
                        (1, 0, 0, x),
                        (0, -1, 0, -y),
                        (0, 1, 0, y),
                    ] {
                        if flags.is_empty(i + di, j + dj, k + dk) {
                            set += surf_tens_helper(phi, curv, idx, off, params.surf_tens, params.gf_clamp);
                        }
                    }
                    if vel.is_3d() {
                        for (dk, off) in [(-1, -z), (1, z)] {
                            if flags.is_empty(i, j, k + dk) {
                                set += surf_tens_helper(phi, curv, idx, off, params.surf_tens, params.gf_clamp);
                            }
                        }
                    }
                }
                if let Some(corr) = inputs.per_cell_corr {
                    set += corr.data[idx];
                }
                sum += set as f64;
                cnt += 1;
                rhs.data[idx] = set;
            }
        }
    }
    (cnt, sum)
}

/// `computePressureRhs`: build RHS, optionally enforcing compatibility
/// (zero mean) by shifting every cell.
pub fn compute_pressure_rhs(
    rhs: &mut RealGrid,
    vel: &MacGrid,
    flags: &FlagGrid,
    inputs: &PressureInputs<'_>,
    params: &PressureParams,
) {
    let (cnt, sum) = make_rhs(flags, rhs, vel, inputs, params);
    if params.enforce_compatibility && cnt > 0 {
        let shift = (-sum / cnt as f64) as Real;
        for v in &mut rhs.data {
            *v += shift;
        }
    }
}

/// Laplace matrix diagonals (A0, Ai, Aj, Ak) as built by
/// `MakeLaplaceMatrix` in conjugategrad.h, which this file depends on.
pub struct LaplaceMatrix {
    pub a0: RealGrid,
    pub ai: RealGrid,
    pub aj: RealGrid,
    pub ak: RealGrid,
}

pub fn make_laplace_matrix(flags: &FlagGrid, fractions: Option<&MacGrid>) -> LaplaceMatrix {
    let mut m = LaplaceMatrix {
        a0: RealGrid::new(flags.size, 0.0),
        ai: RealGrid::new(flags.size, 0.0),
        aj: RealGrid::new(flags.size, 0.0),
        ak: RealGrid::new(flags.size, 0.0),
    };
    let [nx, ny, _] = flags.size;
    let (k_lo, k_hi) = interior(flags.size);
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let (i32_, j32_, k32_) = (i as i32, j as i32, k as i32);
                if !flags.is_fluid(i32_, j32_, k32_) {
                    continue;
                }
                let idx = flags.index(i, j, k);
                match fractions {
                    None => {
                        let mut diag = 0.0;
                        for (di, dj, dk) in [(-1, 0, 0), (1, 0, 0), (0, -1, 0), (0, 1, 0)] {
                            if !flags.is_obstacle(i32_ + di, j32_ + dj, k32_ + dk) {
                                diag += 1.0;
                            }
                        }
                        if flags.is_3d() {
                            for dk in [-1, 1] {
                                if !flags.is_obstacle(i32_, j32_, k32_ + dk) {
                                    diag += 1.0;
                                }
                            }
                        }
                        m.a0.data[idx] = diag;
                        if flags.is_fluid(i32_ + 1, j32_, k32_) {
                            m.ai.data[idx] = -1.0;
                        }
                        if flags.is_fluid(i32_, j32_ + 1, k32_) {
                            m.aj.data[idx] = -1.0;
                        }
                        if flags.is_3d() && flags.is_fluid(i32_, j32_, k32_ + 1) {
                            m.ak.data[idx] = -1.0;
                        }
                    }
                    Some(fr) => {
                        let f = fr.data[idx];
                        let mut diag = f[0]
                            + fr.data[fr.index(i + 1, j, k)][0]
                            + f[1]
                            + fr.data[fr.index(i, j + 1, k)][1];
                        if flags.is_3d() {
                            diag += f[2] + fr.data[fr.index(i, j, k + 1)][2];
                        }
                        m.a0.data[idx] = diag;
                        if flags.is_fluid(i32_ + 1, j32_, k32_) {
                            m.ai.data[idx] = -fr.data[fr.index(i + 1, j, k)][0];
                        }
                        if flags.is_fluid(i32_, j32_ + 1, k32_) {
                            m.aj.data[idx] = -fr.data[fr.index(i, j + 1, k)][1];
                        }
                        if flags.is_3d() && flags.is_fluid(i32_, j32_, k32_ + 1) {
                            m.ak.data[idx] = -fr.data[fr.index(i, j, k + 1)][2];
                        }
                    }
                }
            }
        }
    }
    m
}

/// `ApplyGhostFluidDiagonal`: subtract ghost-fluid factors at empty
/// neighbours from the diagonal.
pub fn apply_ghost_fluid_diagonal(a0: &mut RealGrid, flags: &FlagGrid, phi: &RealGrid, gf_clamp: Real) {
    let [nx, ny, _] = flags.size;
    let (k_lo, k_hi) = interior(flags.size);
    let (x, y, z) = (flags.stride_x(), flags.stride_y(), flags.stride_z());
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let (i, j, k) = (i as i32, j as i32, k as i32);
                if !flags.is_fluid(i, j, k) {
                    continue;
                }
                let idx = flags.index(i as usize, j as usize, k as usize);
                for (di, dj, dk, off) in [(-1, 0, 0, -x), (1, 0, 0, x), (0, -1, 0, -y), (0, 1, 0, y)] {
                    if flags.is_empty(i + di, j + dj, k + dk) {
                        a0.data[idx] -= ghost_fluid_helper(phi, idx, off, gf_clamp);
                    }
                }
                if flags.is_3d() {
                    for (dk, off) in [(-1, -z), (1, z)] {
                        if flags.is_empty(i, j, k + dk) {
                            a0.data[idx] -= ghost_fluid_helper(phi, idx, off, gf_clamp);
                        }
                    }
                }
            }
        }
    }
}

/// `CountEmptyCells`.
pub fn count_empty_cells(flags: &FlagGrid) -> usize {
    flags.data.iter().filter(|&&f| f & TYPE_EMPTY != 0).count()
}

/// `fixPressure`: pin pressure at `fix_idx` to `value` by trivialising
/// its equation and moving neighbour couplings to the RHS.
pub fn fix_pressure(fix_idx: usize, value: Real, rhs: &mut RealGrid, m: &mut LaplaceMatrix) {
    let (x, y, z) = (rhs.stride_x(), rhs.stride_y(), rhs.stride_z());
    let at = |idx: usize, off: i32| (idx as i32 + off) as usize;
    rhs.data[at(fix_idx, x)] -= m.ai.data[fix_idx] * value;
    rhs.data[at(fix_idx, y)] -= m.aj.data[fix_idx] * value;
    rhs.data[at(fix_idx, -x)] -= m.ai.data[at(fix_idx, -x)] * value;
    rhs.data[at(fix_idx, -y)] -= m.aj.data[at(fix_idx, -y)] * value;
    if rhs.is_3d() {
        rhs.data[at(fix_idx, z)] -= m.ak.data[fix_idx] * value;
        rhs.data[at(fix_idx, -z)] -= m.ak.data[at(fix_idx, -z)] * value;
    }
    rhs.data[fix_idx] = value;
    m.a0.data[fix_idx] = 1.0;
    m.ai.data[fix_idx] = 0.0;
    m.aj.data[fix_idx] = 0.0;
    m.ak.data[fix_idx] = 0.0;
    let ix = at(fix_idx, -x);
    m.ai.data[ix] = 0.0;
    let iy = at(fix_idx, -y);
    m.aj.data[iy] = 0.0;
    if rhs.is_3d() {
        let iz = at(fix_idx, -z);
        m.ak.data[iz] = 0.0;
    }
}

fn apply_matrix(m: &LaplaceMatrix, p: &RealGrid, out: &mut RealGrid) {
    let [nx, ny, nz] = p.size;
    let (x, y, z) = (p.stride_x(), p.stride_y(), p.stride_z());
    for idx in 0..p.data.len() {
        out.data[idx] = m.a0.data[idx] * p.data[idx];
    }
    let add_off = |out: &mut RealGrid, off: i32, coeff: &RealGrid| {
        for k in 0..nz {
            for j in 0..ny {
                for i in 0..nx {
                    let idx = p.index(i, j, k);
                    let nb = idx as i32 + off;
                    if nb >= 0 && (nb as usize) < p.data.len() {
                        out.data[idx] += coeff.data[idx] * p.data[nb as usize];
                    }
                }
            }
        }
    };
    add_off(out, x, &m.ai);
    add_off(out, y, &m.aj);
    if p.is_3d() {
        add_off(out, z, &m.ak);
    }
    // Transposed (negative-offset) couplings use the neighbour's coeff.
    let add_transposed = |out: &mut RealGrid, off: i32, coeff: &RealGrid| {
        for idx in 0..p.data.len() {
            let nb = idx as i32 - off;
            if nb >= 0 && (nb as usize) < p.data.len() {
                out.data[idx] += coeff.data[nb as usize] * p.data[nb as usize];
            }
        }
    };
    add_transposed(out, x, &m.ai);
    add_transposed(out, y, &m.aj);
    if p.is_3d() {
        add_transposed(out, z, &m.ak);
    }
}

/// Outcome of a pressure-system solve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolveReport {
    pub iterations: usize,
    pub residual_norm: Real,
}

/// `solvePressureSystem`: build matrix, ghost-fluid diagonal, optional
/// zero-pressure fixing (also automatic at very high accuracy when no
/// empty cells exist), then CG to `cg_accuracy` (max-norm by default,
/// L2 if requested) with upstream's iteration cap.
pub fn solve_pressure_system(
    rhs: &mut RealGrid,
    vel: &MacGrid,
    pressure: &mut RealGrid,
    flags: &FlagGrid,
    inputs: &PressureInputs<'_>,
    params: &PressureParams,
) -> SolveReport {
    let mut matrix = make_laplace_matrix(flags, inputs.fractions);
    if let Some(phi) = inputs.phi {
        apply_ghost_fluid_diagonal(&mut matrix.a0, flags, phi, params.gf_clamp);
    }
    if params.zero_pressure_fixing || params.cg_accuracy < 1e-7 {
        if count_empty_cells(flags) == 0 {
            let [nx, ny, nz] = flags.size;
            let top = [nx / 2, ny - 1, if flags.is_3d() { nz / 2 } else { 0 }];
            let mut fix_idx: Option<usize> = None;
            for dy in 0..3 {
                let j = top[1].saturating_sub(dy);
                if flags.is_fluid(top[0] as i32, j as i32, top[2] as i32) {
                    fix_idx = Some(flags.index(top[0], j, top[2]));
                    break;
                }
            }
            if fix_idx.is_none() {
                'search: for k in 1..nz.saturating_sub(1).max(1) {
                    for j in 1..ny - 1 {
                        for i in 1..nx - 1 {
                            if flags.is_fluid(i as i32, j as i32, k as i32) {
                                fix_idx = Some(flags.index(i, j, k));
                                break 'search;
                            }
                        }
                    }
                }
            }
            if let Some(idx) = fix_idx {
                fix_pressure(idx, 0.0, rhs, &mut matrix);
            }
        }
    }
    let max_size = *flags.size.iter().max().unwrap_or(&0) as Real;
    let max_iter = (params.cg_max_iter_fac * max_size) as usize * if flags.is_3d() { 1 } else { 4 };
    // Plain CG over all cells; non-fluid rows have A0 = 0 and rhs = 0,
    // so they stay at their initial pressure (upstream restricts the
    // iteration to fluid cells via flags, with the same effect here
    // provided pressure starts at 0 outside the fluid).
    let n = pressure.data.len();
    let mut tmp = RealGrid::new(pressure.size, 0.0);
    apply_matrix(&matrix, pressure, &mut tmp);
    let mut residual: Vec<Real> = (0..n).map(|i| rhs.data[i] - tmp.data[i]).collect();
    let mut search = residual.clone();
    let mut rs: f64 = residual.iter().map(|r| (*r as f64) * (*r as f64)).sum();
    let norm_of = |r: &[Real]| -> Real {
        if params.use_l2_norm {
            r.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>().sqrt() as Real
        } else {
            r.iter().fold(0.0, |m, v| m.max(v.abs()))
        }
    };
    let mut iterations = 0;
    let mut search_grid = RealGrid::new(pressure.size, 0.0);
    for iter in 0..max_iter {
        if norm_of(&residual) < params.cg_accuracy {
            break;
        }
        iterations = iter + 1;
        search_grid.data.copy_from_slice(&search);
        apply_matrix(&matrix, &search_grid, &mut tmp);
        let denom: f64 = search
            .iter()
            .zip(&tmp.data)
            .map(|(s, t)| (*s as f64) * (*t as f64))
            .sum();
        if denom.abs() < f64::EPSILON {
            break;
        }
        let alpha = (rs / denom) as Real;
        for i in 0..n {
            pressure.data[i] += alpha * search[i];
            residual[i] -= alpha * tmp.data[i];
        }
        let rs_new: f64 = residual.iter().map(|r| (*r as f64) * (*r as f64)).sum();
        let beta = if rs > 0.0 { (rs_new / rs) as Real } else { 0.0 };
        for i in 0..n {
            search[i] = residual[i] + beta * search[i];
        }
        rs = rs_new;
        let _ = vel; // only used upstream for dimensionality
    }
    SolveReport { iterations, residual_norm: norm_of(&residual) }
}

/// `knCorrectVelocity`: subtract the pressure gradient at fluid faces;
/// zero/set empty-cell face velocities from the neighbouring pressure.
pub fn correct_velocity_kernel(flags: &FlagGrid, vel: &mut MacGrid, pressure: &RealGrid) {
    let [nx, ny, _] = flags.size;
    let (k_lo, k_hi) = interior(flags.size);
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let (i, j, k) = (i as i32, j as i32, k as i32);
                let idx = flags.index(i as usize, j as usize, k as usize);
                let p = pressure.data[idx];
                let p_at = |di: i32, dj: i32, dk: i32| {
                    pressure.data[flags.index((i + di) as usize, (j + dj) as usize, (k + dk) as usize)]
                };
                if flags.is_fluid(i, j, k) {
                    if flags.is_fluid(i - 1, j, k) {
                        vel.data[idx][0] -= p - p_at(-1, 0, 0);
                    }
                    if flags.is_fluid(i, j - 1, k) {
                        vel.data[idx][1] -= p - p_at(0, -1, 0);
                    }
                    if flags.is_3d() && flags.is_fluid(i, j, k - 1) {
                        vel.data[idx][2] -= p - p_at(0, 0, -1);
                    }
                    if flags.is_empty(i - 1, j, k) {
                        vel.data[idx][0] -= p;
                    }
                    if flags.is_empty(i, j - 1, k) {
                        vel.data[idx][1] -= p;
                    }
                    if flags.is_3d() && flags.is_empty(i, j, k - 1) {
                        vel.data[idx][2] -= p;
                    }
                } else if flags.is_empty(i, j, k) && !flags.is_outflow(i, j, k) {
                    vel.data[idx][0] = if flags.is_fluid(i - 1, j, k) {
                        vel.data[idx][0] + p_at(-1, 0, 0)
                    } else {
                        0.0
                    };
                    vel.data[idx][1] = if flags.is_fluid(i, j - 1, k) {
                        vel.data[idx][1] + p_at(0, -1, 0)
                    } else {
                        0.0
                    };
                    if flags.is_3d() {
                        vel.data[idx][2] = if flags.is_fluid(i, j, k - 1) {
                            vel.data[idx][2] + p_at(0, 0, -1)
                        } else {
                            0.0
                        };
                    }
                }
            }
        }
    }
}

/// `knCorrectVelocityGhostFluid`: ghost-fluid and surface-tension
/// corrections at fluid/empty interfaces.
pub fn correct_velocity_ghost_fluid(
    vel: &mut MacGrid,
    flags: &FlagGrid,
    pressure: &RealGrid,
    phi: &RealGrid,
    gf_clamp: Real,
    curv: Option<&RealGrid>,
    surf_tens: Real,
) {
    let [nx, ny, _] = flags.size;
    let (k_lo, k_hi) = interior(flags.size);
    let strides = [flags.stride_x(), flags.stride_y(), flags.stride_z()];
    let axes = if flags.is_3d() { 3 } else { 2 };
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let coord = [i as i32, j as i32, k as i32];
                let idx = flags.index(i, j, k);
                let neighbour = |axis: usize, dir: i32| {
                    let mut c = coord;
                    c[axis] += dir;
                    c
                };
                if flags.is_fluid(coord[0], coord[1], coord[2]) {
                    for axis in 0..axes {
                        let c = neighbour(axis, -1);
                        if flags.is_empty(c[0], c[1], c[2]) {
                            vel.data[idx][axis] +=
                                pressure.data[idx] * ghost_fluid_helper(phi, idx, -strides[axis], gf_clamp);
                            if let Some(curv) = curv {
                                vel.data[idx][axis] +=
                                    surf_tens_helper(phi, curv, idx, -strides[axis], surf_tens, gf_clamp);
                            }
                        }
                    }
                } else if flags.is_empty(coord[0], coord[1], coord[2])
                    && !flags.is_outflow(coord[0], coord[1], coord[2])
                {
                    for axis in 0..axes {
                        let c = neighbour(axis, -1);
                        if flags.is_fluid(c[0], c[1], c[2]) {
                            let nb_idx = (idx as i32 - strides[axis]) as usize;
                            vel.data[idx][axis] -= pressure.data[nb_idx]
                                * ghost_fluid_helper(phi, nb_idx, strides[axis], gf_clamp);
                            if let Some(curv) = curv {
                                vel.data[idx][axis] -= surf_tens_helper(
                                    phi,
                                    curv,
                                    nb_idx,
                                    strides[axis],
                                    surf_tens,
                                    gf_clamp,
                                );
                            }
                        } else {
                            vel.data[idx][axis] = 0.0;
                        }
                    }
                }
            }
        }
    }
}

/// `knReplaceClampedGhostFluidVels`: where the ghost-fluid fraction was
/// clamped, copy the neighbouring fluid face velocity into empty cells
/// (improves large-timestep behaviour).
pub fn replace_clamped_ghost_fluid_vels(
    vel: &mut MacGrid,
    flags: &FlagGrid,
    phi: &RealGrid,
    gf_clamp: Real,
) {
    let orig = vel.clone();
    let [nx, ny, _] = flags.size;
    let (k_lo, k_hi) = interior(flags.size);
    let strides = [flags.stride_x(), flags.stride_y(), flags.stride_z()];
    let axes = if flags.is_3d() { 3 } else { 2 };
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let coord = [i as i32, j as i32, k as i32];
                if !flags.is_empty(coord[0], coord[1], coord[2]) {
                    continue;
                }
                let idx = flags.index(i, j, k);
                for axis in 0..axes {
                    for dir in [-1i32, 1] {
                        let mut c = coord;
                        c[axis] += dir;
                        let nb_idx = (idx as i32 + dir * strides[axis]) as usize;
                        if flags.is_fluid(c[0], c[1], c[2])
                            && ghost_fluid_was_clamped(phi, nb_idx, -dir * strides[axis], gf_clamp)
                        {
                            vel.data[idx][axis] = orig.data[nb_idx][axis];
                        }
                    }
                }
            }
        }
    }
}

/// `correctVelocity`: base correction plus ghost-fluid passes if phi given.
pub fn correct_velocity(
    vel: &mut MacGrid,
    pressure: &RealGrid,
    flags: &FlagGrid,
    inputs: &PressureInputs<'_>,
    params: &PressureParams,
) {
    correct_velocity_kernel(flags, vel, pressure);
    if let Some(phi) = inputs.phi {
        correct_velocity_ghost_fluid(
            vel,
            flags,
            pressure,
            phi,
            params.gf_clamp,
            inputs.curv,
            params.surf_tens,
        );
        replace_clamped_ghost_fluid_vels(vel, flags, phi, params.gf_clamp);
    }
}

/// `solvePressure`: RHS, system solve, velocity correction in a row.
/// Optionally returns the RHS grid (upstream `retRhs`).
pub fn solve_pressure(
    vel: &mut MacGrid,
    pressure: &mut RealGrid,
    flags: &FlagGrid,
    inputs: &PressureInputs<'_>,
    params: &PressureParams,
    ret_rhs: Option<&mut RealGrid>,
) -> SolveReport {
    let mut rhs = RealGrid::new(flags.size, 0.0);
    compute_pressure_rhs(&mut rhs, vel, flags, inputs, params);
    let report = solve_pressure_system(&mut rhs, vel, pressure, flags, inputs, params);
    correct_velocity(vel, pressure, flags, inputs, params);
    if let Some(out) = ret_rhs {
        out.data.copy_from_slice(&rhs.data);
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tank(size: usize) -> (FlagGrid, MacGrid, RealGrid) {
        let mut flags = FlagGrid::new([size, size, 1], TYPE_OBSTACLE);
        for j in 1..size - 1 {
            for i in 1..size - 1 {
                let idx = flags.index(i, j, 0);
                flags.data[idx] = TYPE_FLUID;
            }
        }
        // One empty cell so pressure is anchored at the free surface.
        let idx = flags.index(size - 2, size - 2, 0);
        flags.data[idx] = TYPE_EMPTY;
        (flags, MacGrid::new([size, size, 1], [0.0; 3]), RealGrid::new([size, size, 1], 0.0))
    }

    #[test]
    fn projection_reduces_divergence() {
        let (flags, mut vel, mut pressure) = tank(10);
        // Divergent source in the middle.
        for j in 1..9 {
            for i in 1..9 {
                let idx = vel.index(i, j, 0);
                vel.data[idx] = [(i as Real - 5.0) * 0.1, (j as Real - 5.0) * 0.1, 0.0];
            }
        }
        let div = |vel: &MacGrid| -> Real {
            let mut m = 0.0f32;
            for j in 2..8 {
                for i in 2..8 {
                    let d = vel.data[vel.index(i + 1, j, 0)][0] - vel.data[vel.index(i, j, 0)][0]
                        + vel.data[vel.index(i, j + 1, 0)][1]
                        - vel.data[vel.index(i, j, 0)][1];
                    m = m.max(d.abs());
                }
            }
            m
        };
        let before = div(&vel);
        let params = PressureParams { cg_accuracy: 1e-5, ..Default::default() };
        solve_pressure(&mut vel, &mut pressure, &flags, &PressureInputs::default(), &params, None);
        assert!(div(&vel) < before * 0.2, "{} -> {}", before, div(&vel));
    }

    #[test]
    fn theta_and_ghost_helpers() {
        assert!((theta_helper(-0.25, 0.75) - 0.25).abs() < 1e-6);
        assert_eq!(theta_helper(0.0, 0.0), 0.5);
        let phi = RealGrid { size: [2, 1, 1], data: vec![-0.25, 0.75] };
        // alpha = 0.25 -> 1 - 4 = -3
        assert!((ghost_fluid_helper(&phi, 0, 1, 1e-4) + 3.0).abs() < 1e-6);
    }

    #[test]
    fn fix_pressure_trivialises_row() {
        let (flags, _vel, _p) = tank(6);
        let mut matrix = make_laplace_matrix(&flags, None);
        let mut rhs = RealGrid::new(flags.size, 1.0);
        let idx = flags.index(3, 3, 0);
        fix_pressure(idx, 2.0, &mut rhs, &mut matrix);
        assert_eq!(rhs.data[idx], 2.0);
        assert_eq!(matrix.a0.data[idx], 1.0);
        assert_eq!(matrix.ai.data[idx], 0.0);
    }
}
