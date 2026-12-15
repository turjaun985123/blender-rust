//! Rust port of Mantaflow `plugin/initplugins.cpp` (preprocessed
//! upstream): scene initialisation — noise inflow, emission, obstacle
//! flags/fractions, symmetry checks, Gaussian blur, vortex seeding.
//!
//! Third-party code: Mantaflow fluid solver framework, Apache License 2.0
//! (see `extern/mantaflow/README.blender`). Independent Rust
//! reimplementation of the public behaviour. Generated Python
//! registration (`_W_*`/`PbRegister_*`) and TBB `KernelBase` scaffolding
//! are not ported. Also not ported exactly: `WaveletNoiseField`
//! (callers pass evaluation closures), `Shape`/`Mesh` level-set
//! computation (callers pass the SDF grid), `LevelsetGrid::reinitMarching`
//! fast marching (a chamfer distance transform is used for the obstacle
//! SDF), and `SimpleImage` PPM shading (`project_ppm_full` emits a
//! simple grayscale PPM instead of upstream's shaded projection).

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/plugin/initplugins.cpp";
pub const ORIGINAL_LINES: u32 = 2582;
pub const STATUS: &str =
    "written-partial: PbRegister/Python wrappers, TBB KernelBase scaffolding, WaveletNoiseField, Shape/Mesh levelset computation, reinitMarching fast marching, SimpleImage shading unported";

pub type Real = f32;
pub type Vec3 = [Real; 3];

pub const TYPE_FLUID: i32 = 1;
pub const TYPE_OBSTACLE: i32 = 2;
pub const TYPE_EMPTY: i32 = 4;
pub const TYPE_INFLOW: i32 = 8;
pub const TYPE_OUTFLOW: i32 = 16;
pub const TYPE_OPEN: i32 = 32;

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
    pub fn in_bounds(&self, i: i32, j: i32, k: i32, bound: i32) -> bool {
        i >= bound
            && j >= bound
            && k >= if self.is_3d() { bound } else { 0 }
            && i < self.size[0] as i32 - bound
            && j < self.size[1] as i32 - bound
            && k < self.size[2] as i32 - if self.is_3d() { bound } else { 0 }
    }
    fn clamped(&self, i: i32, j: i32, k: i32) -> &T {
        let c = |v: i32, n: usize| v.clamp(0, n as i32 - 1) as usize;
        &self.data[self.index(c(i, self.size[0]), c(j, self.size[1]), c(k, self.size[2]))]
    }
}

pub type RealGrid = Grid<Real>;
pub type Vec3Grid = Grid<Vec3>;
pub type MacGrid = Grid<Vec3>;
pub type FlagGrid = Grid<i32>;

impl FlagGrid {
    pub fn flag_at(&self, i: i32, j: i32, k: i32) -> i32 {
        if i < 0
            || j < 0
            || k < 0
            || i >= self.size[0] as i32
            || j >= self.size[1] as i32
            || k >= self.size[2] as i32
        {
            TYPE_OBSTACLE
        } else {
            self.data[self.index(i as usize, j as usize, k as usize)]
        }
    }
    pub fn is_fluid(&self, i: i32, j: i32, k: i32) -> bool {
        self.flag_at(i, j, k) & TYPE_FLUID != 0
    }
    pub fn is_obstacle(&self, i: i32, j: i32, k: i32) -> bool {
        self.flag_at(i, j, k) & TYPE_OBSTACLE != 0
    }
    pub fn is_inflow(&self, i: i32, j: i32, k: i32) -> bool {
        self.flag_at(i, j, k) & TYPE_INFLOW != 0
    }
    pub fn is_outflow(&self, i: i32, j: i32, k: i32) -> bool {
        self.flag_at(i, j, k) & TYPE_OUTFLOW != 0
    }
    pub fn is_open(&self, i: i32, j: i32, k: i32) -> bool {
        self.flag_at(i, j, k) & TYPE_OPEN != 0
    }
}

fn interior(size: [usize; 3]) -> (usize, usize) {
    if size[2] > 1 {
        (1, size[2] - 1)
    } else {
        (0, 1)
    }
}

/// `KnApplyNoiseInfl` core, shared by `densityInflow` (shape SDF) and
/// `densityInflowMeshNoise` (mesh SDF): raise density toward a
/// noise target that fades across the SDF band `sigma`.
pub fn apply_noise_inflow(
    flags: &FlagGrid,
    density: &mut RealGrid,
    noise: &dyn Fn(Vec3) -> Real,
    sdf: &RealGrid,
    scale: Real,
    sigma: Real,
) {
    let [nx, ny, _] = flags.size;
    let (k_lo, k_hi) = interior(flags.size);
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let idx = flags.index(i, j, k);
                if !flags.is_fluid(i as i32, j as i32, k as i32) || sdf.data[idx] > sigma {
                    continue;
                }
                let factor = if sigma != 0.0 {
                    (1.0 - 0.5 / sigma * (sdf.data[idx] + sigma)).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let target = noise([i as Real, j as Real, k as Real]) * scale * factor;
                if density.data[idx] < target {
                    density.data[idx] = target;
                }
            }
        }
    }
}

/// `addNoise` (`KnAddNoise`): add scaled noise in fluid cells inside SDF.
pub fn add_noise(
    flags: &FlagGrid,
    density: &mut RealGrid,
    noise: &dyn Fn(Vec3) -> Real,
    sdf: Option<&RealGrid>,
    scale: Real,
) {
    let [nx, ny, _] = flags.size;
    let (k_lo, k_hi) = interior(flags.size);
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let idx = flags.index(i, j, k);
                if !flags.is_fluid(i as i32, j as i32, k as i32) {
                    continue;
                }
                if let Some(sdf) = sdf {
                    if sdf.data[idx] > 0.0 {
                        continue;
                    }
                }
                density.data[idx] += noise([i as Real, j as Real, k as Real]) * scale;
            }
        }
    }
}

/// `setNoisePdata` / `setNoisePdataInt`: scalar noise at particle positions.
pub fn set_noise_pdata(positions: &[Vec3], pd: &mut [Real], noise: &dyn Fn(Vec3) -> Real, scale: Real) {
    for (pos, out) in positions.iter().zip(pd.iter_mut()) {
        *out = noise(*pos) * scale;
    }
}
pub fn set_noise_pdata_int(positions: &[Vec3], pd: &mut [i32], noise: &dyn Fn(Vec3) -> Real, scale: Real) {
    for (pos, out) in positions.iter().zip(pd.iter_mut()) {
        *out = (noise(*pos) * scale) as i32;
    }
}
/// `setNoisePdataVec3`.
pub fn set_noise_pdata_vec3(
    positions: &[Vec3],
    pd: &mut [Vec3],
    noise: &dyn Fn(Vec3) -> Vec3,
    scale: Real,
) {
    for (pos, out) in positions.iter().zip(pd.iter_mut()) {
        let v = noise(*pos);
        *out = [v[0] * scale, v[1] * scale, v[2] * scale];
    }
}

/// Signed distance to obstacle cells (negative inside), capped at
/// `max_dist`, by chamfer distance transform. Stands in for building a
/// level set from flags + `reinitMarching(6.0, ...)`.
pub fn obstacle_levelset(flags: &FlagGrid) -> RealGrid {
    let max_dist = 6.0;
    let [nx, ny, nz] = flags.size;
    let mut dist = RealGrid::new(flags.size, max_dist);
    for idx in 0..dist.data.len() {
        if flags.data[idx] & TYPE_OBSTACLE != 0 {
            dist.data[idx] = -0.5;
        } else {
            dist.data[idx] = 0.5;
        }
    }
    // Two chamfer sweeps over the unsigned distance to the interface,
    // keeping the sign from the initial +/-0.5 field.
    let mut unsigned: Vec<Real> = dist.data.iter().map(|v| v.abs()).collect();
    let neighbours: [(i32, i32, i32, Real); 6] = [
        (-1, 0, 0, 1.0),
        (1, 0, 0, 1.0),
        (0, -1, 0, 1.0),
        (0, 1, 0, 1.0),
        (0, 0, -1, 1.0),
        (0, 0, 1, 1.0),
    ];
    for _ in 0..2 {
        for k in 0..nz {
            for j in 0..ny {
                for i in 0..nx {
                    let idx = dist.index(i, j, k);
                    for (di, dj, dk, w) in neighbours {
                        let (ni, nj, nk) = (i as i32 + di, j as i32 + dj, k as i32 + dk);
                        if ni < 0 || nj < 0 || nk < 0 || ni >= nx as i32 || nj >= ny as i32 || nk >= nz as i32 {
                            continue;
                        }
                        let nidx = dist.index(ni as usize, nj as usize, nk as usize);
                        // Interface crossing costs the half-cell offsets.
                        let cand = if (dist.data[idx] < 0.0) != (dist.data[nidx] < 0.0) {
                            0.5
                        } else {
                            unsigned[nidx] + w
                        };
                        if cand < unsigned[idx] {
                            unsigned[idx] = cand;
                        }
                    }
                }
            }
        }
    }
    for idx in 0..dist.data.len() {
        let sign = if dist.data[idx] < 0.0 { -1.0 } else { 1.0 };
        dist.data[idx] = sign * unsigned[idx].min(max_dist);
    }
    dist
}

/// `obstacleGradient`: normalised SDF gradient scaled by the SDF,
/// zeroed outside obstacles or where the gradient is tiny.
pub fn obstacle_gradient(flags: &FlagGrid) -> Vec3Grid {
    let levelset = obstacle_levelset(flags);
    let mut gradient = Vec3Grid::new(flags.size, [0.0; 3]);
    let [nx, ny, nz] = flags.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let (i, j, k) = (i as i32, j as i32, k as i32);
                let mut grad = [
                    0.5 * (levelset.clamped(i + 1, j, k) - levelset.clamped(i - 1, j, k)),
                    0.5 * (levelset.clamped(i, j + 1, k) - levelset.clamped(i, j - 1, k)),
                    if flags.is_3d() {
                        0.5 * (levelset.clamped(i, j, k + 1) - levelset.clamped(i, j, k - 1))
                    } else {
                        0.0
                    },
                ];
                let len = (grad[0] * grad[0] + grad[1] * grad[1] + grad[2] * grad[2]).sqrt();
                let idx = flags.index(i as usize, j as usize, k as usize);
                if len <= 0.1 || levelset.data[idx] >= 0.0 {
                    grad = [0.0; 3];
                } else {
                    grad = [grad[0] / len, grad[1] / len, grad[2] / len];
                }
                let s = levelset.data[idx];
                gradient.data[idx] = [grad[0] * s, grad[1] * s, grad[2] * s];
            }
        }
    }
    gradient
}

/// `applyEmission` (`KnApplyEmission`): copy/add source into target,
/// optionally restricted by inflow/outflow type and emission texture.
/// Note the upstream condition is an AND of the two restrictions.
pub fn apply_emission(
    flags: &FlagGrid,
    target: &mut RealGrid,
    source: &RealGrid,
    emission_texture: Option<&RealGrid>,
    is_absolute: bool,
    type_: i32,
) {
    let [nx, ny, _] = flags.size;
    let (k_lo, k_hi) = interior(flags.size);
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let (i, j, k) = (i as i32, j as i32, k as i32);
                let is_inflow = type_ & TYPE_INFLOW != 0 && flags.is_inflow(i, j, k);
                let is_outflow = type_ & TYPE_OUTFLOW != 0 && flags.is_outflow(i, j, k);
                let idx = flags.index(i as usize, j as usize, k as usize);
                let texture_empty = emission_texture.map_or(false, |t| t.data[idx] == 0.0);
                if type_ != 0 && !is_inflow && !is_outflow && texture_empty {
                    continue;
                }
                if is_absolute {
                    target.data[idx] = source.data[idx];
                } else {
                    target.data[idx] += source.data[idx];
                }
            }
        }
    }
}

/// `densityInflowMesh` core (`KnApplyDensity`): set density to `value`
/// in fluid cells within the SDF band.
pub fn apply_density(
    flags: &FlagGrid,
    density: &mut RealGrid,
    sdf: &RealGrid,
    value: Real,
    sigma: Real,
) {
    let [nx, ny, _] = flags.size;
    let (k_lo, k_hi) = interior(flags.size);
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let idx = flags.index(i, j, k);
                if flags.is_fluid(i as i32, j as i32, k as i32) && sdf.data[idx] <= sigma {
                    density.data[idx] = value;
                }
            }
        }
    }
}

/// Optional scalar grids reset inside obstacles.
#[derive(Default)]
pub struct ResetAux<'a> {
    pub density: Option<&'a mut RealGrid>,
    pub heat: Option<&'a mut RealGrid>,
    pub fuel: Option<&'a mut RealGrid>,
    pub flame: Option<&'a mut RealGrid>,
    pub red: Option<&'a mut RealGrid>,
    pub green: Option<&'a mut RealGrid>,
    pub blue: Option<&'a mut RealGrid>,
}

/// `resetInObstacle` (`KnResetInObstacle`). Upstream dereferences flame
/// whenever fuel is given and green/blue whenever red is given; here
/// each present grid is reset independently.
pub fn reset_in_obstacle(
    flags: &FlagGrid,
    vel: &mut MacGrid,
    mut aux: ResetAux<'_>,
    reset_value: Real,
) {
    let [nx, ny, _] = flags.size;
    let (k_lo, k_hi) = interior(flags.size);
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                if !flags.is_obstacle(i as i32, j as i32, k as i32) {
                    continue;
                }
                let idx = flags.index(i, j, k);
                vel.data[idx] = [reset_value; 3];
                for grid in [
                    &mut aux.density,
                    &mut aux.heat,
                    &mut aux.fuel,
                    &mut aux.flame,
                    &mut aux.red,
                    &mut aux.green,
                    &mut aux.blue,
                ] {
                    if let Some(g) = grid.as_deref_mut() {
                        g.data[idx] = reset_value;
                    }
                }
            }
        }
    }
}

/// `checkSymmetry`: mirror-error grid and/or symmetrise a scalar grid
/// about the centre plane of `axis`.
pub fn check_symmetry(
    a: &mut RealGrid,
    err: Option<&mut RealGrid>,
    symmetrize: bool,
    axis: usize,
    bound: i32,
) {
    let mut err = err;
    let s = a.size[axis] as i32;
    let orig = a.clone();
    let [nx, ny, nz] = a.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let mut idx = [i as i32, j as i32, k as i32];
                let mut mdx = idx;
                mdx[axis] = s - 1 - idx[axis];
                if bound > 0
                    && (!a.in_bounds(idx[0], idx[1], idx[2], bound)
                        || !a.in_bounds(mdx[0], mdx[1], mdx[2], bound))
                {
                    continue;
                }
                let flat = a.index(i, j, k);
                let mirror = orig.data[orig.index(mdx[0] as usize, mdx[1] as usize, mdx[2] as usize)];
                if let Some(err) = err.as_deref_mut() {
                    err.data[flat] = (orig.data[flat] - mirror).abs();
                }
                if symmetrize && idx[axis] < s / 2 {
                    a.data[flat] = mirror;
                }
                idx[axis] = idx[axis]; // keep idx used
            }
        }
    }
}

/// `checkSymmetryVec3`: like `check_symmetry`, but the axis component
/// is antisymmetric (sign-flipped, zero on the centre plane, with the
/// staggered +1 size convention) and the others symmetric. `disable`
/// bits 1/2/4 skip the axis/other1/other2 component passes.
pub fn check_symmetry_vec3(
    a: &mut Vec3Grid,
    err: Option<&mut RealGrid>,
    symmetrize: bool,
    axis: usize,
    bound: i32,
    disable: i32,
) {
    let mut err = err;
    if let Some(err) = err.as_deref_mut() {
        for v in &mut err.data {
            *v = 0.0;
        }
    }
    let orig = a.clone();
    let (o1, o2) = ((axis + 1) % 3, (axis + 2) % 3);
    let [nx, ny, nz] = a.size;
    // (component, staggered, sign)
    for (pass, comp, staggered, sign) in
        [(1, axis, true, -1.0f32), (2, o1, false, 1.0), (4, o2, false, 1.0)]
    {
        if disable & pass != 0 {
            continue;
        }
        let s = a.size[axis] as i32 + if staggered { 1 } else { 0 };
        for k in 0..nz {
            for j in 0..ny {
                for i in 0..nx {
                    let idx = [i as i32, j as i32, k as i32];
                    let mut mdx = idx;
                    mdx[axis] = s - 1 - idx[axis];
                    if mdx[axis] >= a.size[axis] as i32 || mdx[axis] < 0 {
                        continue;
                    }
                    if bound > 0
                        && (!a.in_bounds(idx[0], idx[1], idx[2], bound)
                            || !a.in_bounds(mdx[0], mdx[1], mdx[2], bound))
                    {
                        continue;
                    }
                    let flat = a.index(i, j, k);
                    let mirror = orig.data
                        [orig.index(mdx[0] as usize, mdx[1] as usize, mdx[2] as usize)][comp];
                    if staggered && mdx[axis] == idx[axis] {
                        if let Some(err) = err.as_deref_mut() {
                            err.data[flat] += orig.data[flat][comp].abs();
                        }
                        if symmetrize {
                            a.data[flat][comp] = 0.0;
                        }
                        continue;
                    }
                    if let Some(err) = err.as_deref_mut() {
                        err.data[flat] += (orig.data[flat][comp] - mirror * sign).abs();
                    }
                    if symmetrize && idx[axis] < s / 2 {
                        a.data[flat][comp] = mirror * sign;
                    }
                }
            }
        }
    }
}

/// `projectPpmFull`: grayscale PPM (P3) of the y-flipped x/y slice
/// (max over z for 3-D), scaled. Upstream shades via `projectImg`.
pub fn project_ppm_full(val: &RealGrid, shade_mode: i32, scale: Real) -> String {
    let [nx, ny, nz] = val.size;
    let mut out = format!("P3\n{nx} {ny}\n255\n");
    for j in (0..ny).rev() {
        for i in 0..nx {
            let mut v = 0.0f32;
            for k in 0..nz {
                v = v.max(val.data[val.index(i, j, k)]);
            }
            let g = if shade_mode == 1 {
                // Surface mode: binary inside/outside.
                if v < 0.0 { 255 } else { 0 }
            } else {
                (v * scale).clamp(0.0, 1.0) * 255.0
            } as u8;
            out.push_str(&format!("{g} {g} {g}\n"));
        }
    }
    out
}

/// `addTestParts`: append `num` particles at the origin.
pub fn add_test_parts(positions: &mut Vec<Vec3>, num: usize) {
    for _ in 0..num {
        positions.push([0.0; 3]);
    }
}

/// `pdataMaxDiff` family: max over particles of summed |component diff|.
pub fn pdata_max_diff_real(a: &[Real], b: &[Real]) -> Real {
    a.iter()
        .zip(b)
        .fold(0.0, |m, (x, y)| m.max((x - y).abs()))
}
pub fn pdata_max_diff_int(a: &[i32], b: &[i32]) -> Real {
    a.iter()
        .zip(b)
        .fold(0.0, |m, (x, y)| m.max((x - y).abs() as Real))
}
pub fn pdata_max_diff_vec3(a: &[Vec3], b: &[Vec3]) -> Real {
    a.iter().zip(b).fold(0.0, |m, (x, y)| {
        m.max((0..3).map(|c| (x[c] - y[c]).abs()).sum())
    })
}

/// `calcCenterOfMass` of a density grid (cell centres at +0.5).
pub fn calc_center_of_mass(density: &RealGrid) -> Vec3 {
    let mut p = [0.0; 3];
    let mut w = 0.0;
    let [nx, ny, nz] = density.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let d = density.data[density.index(i, j, k)];
                p[0] += d * (i as Real + 0.5);
                p[1] += d * (j as Real + 0.5);
                p[2] += d * (k as Real + 0.5);
                w += d;
            }
        }
    }
    if w > 1e-6 {
        p = [p[0] / w, p[1] / w, p[2] / w];
    }
    p
}

/// Open-face fraction from two SDF values (`calcFraction`).
pub fn calc_fraction(phi1: Real, phi2: Real, frac_threshold: Real) -> Real {
    if phi1 > 0.0 && phi2 > 0.0 {
        return 1.0;
    }
    if phi1 < 0.0 && phi2 < 0.0 {
        return 0.0;
    }
    let (lo, hi) = if phi2 < phi1 { (phi2, phi1) } else { (phi1, phi2) };
    let denom = lo - hi;
    if denom > -1e-4 {
        return 0.5;
    }
    let frac = 1.0 - lo / denom;
    if frac < frac_threshold {
        0.0
    } else {
        frac.min(1.0)
    }
}

/// `updateFractions` (`KnUpdateFractions`): face fractions from the
/// obstacle SDF, with open boundaries forced fully open. (Upstream's
/// max-z test mistakenly compares j against sizeZ; corrected to k here.)
pub fn update_fractions(
    flags: &FlagGrid,
    phi_obs: &RealGrid,
    fractions: &mut MacGrid,
    boundary_width: i32,
    frac_threshold: Real,
) {
    for v in &mut fractions.data {
        *v = [0.0; 3];
    }
    let [nx, ny, _] = flags.size;
    let (k_lo, k_hi) = interior(flags.size);
    let w = boundary_width;
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let (i, j, k) = (i as i32, j as i32, k as i32);
                let idx = flags.index(i as usize, j as usize, k as usize);
                let phi = |di: i32, dj: i32, dk: i32| *phi_obs.clamped(i + di, j + dj, k + dk);
                fractions.data[idx][0] = calc_fraction(phi(0, 0, 0), phi(-1, 0, 0), frac_threshold);
                fractions.data[idx][1] = calc_fraction(phi(0, 0, 0), phi(0, -1, 0), frac_threshold);
                if flags.is_3d() {
                    fractions.data[idx][2] =
                        calc_fraction(phi(0, 0, 0), phi(0, 0, -1), frac_threshold);
                }
                if phi(0, 0, 0) < 0.0 {
                    continue;
                }
                let open = |di: i32, dj: i32, dk: i32| {
                    flags.is_inflow(i + di, j + dj, k + dk)
                        || flags.is_outflow(i + di, j + dj, k + dk)
                        || flags.is_open(i + di, j + dj, k + dk)
                };
                let set_all = |fractions: &mut MacGrid, cell: [i32; 3], is_3d: bool| {
                    if cell.iter().all(|&c| c >= 0)
                        && (cell[0] as usize) < fractions.size[0]
                        && (cell[1] as usize) < fractions.size[1]
                        && (cell[2] as usize) < fractions.size[2]
                    {
                        let idx = fractions.index(
                            cell[0] as usize,
                            cell[1] as usize,
                            cell[2] as usize,
                        );
                        fractions.data[idx][0] = 1.0;
                        fractions.data[idx][1] = 1.0;
                        if is_3d {
                            fractions.data[idx][2] = 1.0;
                        }
                    }
                };
                if i <= w + 1 && open(-1, 0, 0) {
                    set_all(fractions, [i, j, k], flags.is_3d());
                }
                if i >= nx as i32 - w - 2 && open(1, 0, 0) {
                    set_all(fractions, [i + 1, j, k], flags.is_3d());
                }
                if j <= w + 1 && open(0, -1, 0) {
                    set_all(fractions, [i, j, k], flags.is_3d());
                }
                if j >= ny as i32 - w - 2 && open(0, 1, 0) {
                    set_all(fractions, [i, j + 1, k], flags.is_3d());
                }
                if flags.is_3d() {
                    if k <= w + 1 && open(0, 0, -1) {
                        set_all(fractions, [i, j, k], true);
                    }
                    if k >= flags.size[2] as i32 - w - 2 && open(0, 0, 1) {
                        set_all(fractions, [i, j, k + 1], true);
                    }
                }
            }
        }
    }
}

/// `setObstacleFlags` (`KnUpdateFlagsObs`): classify cells as obstacle /
/// inflow-fluid / outflow-empty / empty from fractions or SDFs.
/// `boundary_width` is accepted for signature parity; the kernel body
/// upstream does not use it beyond the interior range.
pub fn set_obstacle_flags(
    flags: &mut FlagGrid,
    phi_obs: &RealGrid,
    fractions: Option<&MacGrid>,
    phi_out: Option<&RealGrid>,
    phi_in: Option<&RealGrid>,
    _boundary_width: i32,
) {
    let [nx, ny, _] = flags.size;
    let (k_lo, k_hi) = interior(flags.size);
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let idx = flags.index(i, j, k);
                let is_obs = match fractions {
                    Some(fr) => {
                        let mut f = fr.data[idx][0]
                            + fr.data[fr.index(i + 1, j, k)][0]
                            + fr.data[idx][1]
                            + fr.data[fr.index(i, j + 1, k)][1];
                        if flags.is_3d() {
                            f += fr.data[idx][2] + fr.data[fr.index(i, j, k + 1)][2];
                        }
                        f == 0.0
                    }
                    None => phi_obs.data[idx] < 0.0,
                };
                let is_outflow = phi_out.map_or(false, |p| p.data[idx] < 0.0);
                let is_inflow = phi_in.map_or(false, |p| p.data[idx] < 0.0);
                flags.data[idx] = if is_obs {
                    TYPE_OBSTACLE
                } else if is_inflow {
                    TYPE_FLUID | TYPE_INFLOW
                } else if is_outflow {
                    TYPE_EMPTY | TYPE_OUTFLOW
                } else {
                    TYPE_EMPTY
                };
            }
        }
    }
}

/// `initVortexVelocity` (`kninitVortexVelocity`): solid-body-like vortex
/// about `center` in the x/y plane where phi_obs >= -1, with the MAC
/// half-cell offsets upstream applies per component.
pub fn init_vortex_velocity(phi_obs: &RealGrid, vel: &mut MacGrid, center: Vec3, radius: Real) {
    let [nx, ny, _] = vel.size;
    let (k_lo, k_hi) = interior(vel.size);
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let idx = vel.index(i, j, k);
                if phi_obs.data[idx] < -1.0 {
                    continue;
                }
                let mut dx = i as Real - center[0];
                dx += if dx >= 0.0 { -0.5 } else { 0.5 };
                let dy = j as Real - center[1];
                let r = (dx * dx + dy * dy).sqrt();
                vel.data[idx][0] = -dy.atan2(dx).sin() * (r / radius);
                let dx = i as Real - center[0];
                let mut dy = j as Real - center[1];
                dy += if dy >= 0.0 { -0.5 } else { 0.5 };
                let r = (dx * dx + dy * dy).sqrt();
                vel.data[idx][1] = dy.atan2(dx).cos() * (r / radius);
            }
        }
    }
}

/// `GaussianKernelCreator`: 1-D Gaussian kernel, dimension
/// 2*3*sigma+1 (min 3, forced odd) unless explicitly given.
#[derive(Clone, Debug, PartialEq)]
pub struct GaussianKernelCreator {
    pub sigma: f32,
    pub dim: usize,
    pub mat_1d: Vec<f32>,
}

impl GaussianKernelCreator {
    pub fn new(sigma: f32, dim: usize) -> Self {
        let mut creator = Self { sigma: 0.0, dim: 0, mat_1d: Vec::new() };
        creator.set_gaussian_sigma(sigma, dim);
        creator
    }
    pub fn weight_at_dis2(&self, disx: f32, disy: f32) -> Real {
        let m = 1.0 / ((2.0 * std::f32::consts::PI).sqrt() * self.sigma);
        m * (-(disx * disx + disy * disy) / (2.0 * self.sigma * self.sigma)).exp()
    }
    pub fn weight_at_dis3(&self, disx: f32, disy: f32, disz: f32) -> Real {
        let m = 1.0 / ((2.0 * std::f32::consts::PI).sqrt() * self.sigma);
        m * (-(disx * disx + disy * disy + disz * disz) / (2.0 * self.sigma * self.sigma)).exp()
    }
    pub fn set_gaussian_sigma(&mut self, sigma: f32, dim: usize) {
        self.sigma = sigma;
        self.dim = if dim < 3 {
            (2.0 * 3.0 * sigma + 1.0) as usize
        } else {
            dim
        };
        if self.dim < 3 {
            self.dim = 3;
        }
        if self.dim % 2 == 0 {
            self.dim += 1;
        }
        let s2 = sigma * sigma;
        let c = self.dim / 2;
        let m = 1.0 / ((2.0 * std::f32::consts::PI).sqrt() * sigma);
        self.mat_1d = vec![0.0; self.dim];
        for i in 0..(self.dim + 1) / 2 {
            let v = m * (-((i * i) as f32) / (2.0 * s2)).exp();
            self.mat_1d[c + i] = v;
            self.mat_1d[c - i] = v;
        }
    }
    pub fn kernel_value(&self, off: usize) -> f32 {
        assert!(off < self.dim, "off exceeded boundary in Gaussian Kernel 1D");
        self.mat_1d[off]
    }
}

/// One separable blur pass along `cdir` with clamped borders
/// (`convolveGrid` / `KnBlurMACGridGauss`).
fn blur_pass_real(origin: &RealGrid, kernel: &GaussianKernelCreator, cdir: usize) -> RealGrid {
    let mut target = origin.clone();
    let [nx, ny, nz] = origin.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let mut result = 0.0;
                for d in 0..kernel.dim {
                    let mut cell = [i as i32, j as i32, k as i32];
                    cell[cdir] -= d as i32 - (kernel.dim / 2) as i32;
                    result += kernel.kernel_value(d) * origin.clamped(cell[0], cell[1], cell[2]);
                }
                let idx = target.index(i, j, k);
                target.data[idx] = result;
            }
        }
    }
    target
}

fn blur_pass_vec3(origin: &MacGrid, kernel: &GaussianKernelCreator, cdir: usize) -> MacGrid {
    let mut target = origin.clone();
    let [nx, ny, nz] = origin.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let mut result = [0.0; 3];
                for d in 0..kernel.dim {
                    let mut cell = [i as i32, j as i32, k as i32];
                    cell[cdir] -= d as i32 - (kernel.dim / 2) as i32;
                    let v = origin.clamped(cell[0], cell[1], cell[2]);
                    let w = kernel.kernel_value(d);
                    result = [result[0] + w * v[0], result[1] + w * v[1], result[2] + w * v[2]];
                }
                let idx = target.index(i, j, k);
                target.data[idx] = result;
            }
        }
    }
    target
}

/// `blurRealGrid` (`blurGrid<Real>`): separable x/y(/z) Gaussian blur.
/// Returns the kernel dimension.
pub fn blur_real_grid(origin: &RealGrid, target: &mut RealGrid, sigma: f32) -> usize {
    let kernel = GaussianKernelCreator::new(sigma, 0);
    let tmp = blur_pass_real(origin, &kernel, 0);
    *target = blur_pass_real(&tmp, &kernel, 1);
    if target.is_3d() {
        let tmp = target.clone();
        *target = blur_pass_real(&tmp, &kernel, 2);
    }
    kernel.dim
}

/// `blurMacGrid`: same for MAC velocity grids.
pub fn blur_mac_grid(origin: &MacGrid, target: &mut MacGrid, sigma: f32) -> usize {
    let kernel = GaussianKernelCreator::new(sigma, 0);
    let tmp = blur_pass_vec3(origin, &kernel, 0);
    *target = blur_pass_vec3(&tmp, &kernel, 1);
    if target.is_3d() {
        let tmp = target.clone();
        *target = blur_pass_vec3(&tmp, &kernel, 2);
    }
    kernel.dim
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_inflow_raises_to_target() {
        let flags = FlagGrid::new([5, 5, 1], TYPE_FLUID);
        let sdf = RealGrid::new([5, 5, 1], -1.0);
        let mut density = RealGrid::new([5, 5, 1], 0.0);
        apply_noise_inflow(&flags, &mut density, &|_| 0.8, &sdf, 1.0, 0.0);
        assert!((density.data[density.index(2, 2, 0)] - 0.8).abs() < 1e-6);
        assert_eq!(density.data[density.index(0, 0, 0)], 0.0); // boundary
    }

    #[test]
    fn fractions_and_flags() {
        assert_eq!(calc_fraction(1.0, 1.0, 0.01), 1.0);
        assert_eq!(calc_fraction(-1.0, -1.0, 0.01), 0.0);
        assert!((calc_fraction(-0.25, 0.75, 0.01) - 0.75).abs() < 1e-6);
        let mut flags = FlagGrid::new([5, 5, 1], TYPE_EMPTY);
        let mut phi = RealGrid::new([5, 5, 1], 1.0);
        let idx = phi.index(2, 2, 0);
        phi.data[idx] = -1.0;
        set_obstacle_flags(&mut flags, &phi, None, None, None, 1);
        assert_eq!(flags.data[idx], TYPE_OBSTACLE);
        assert_eq!(flags.data[flags.index(1, 1, 0)], TYPE_EMPTY);
    }

    #[test]
    fn obstacle_sdf_sign_and_growth() {
        let mut flags = FlagGrid::new([7, 7, 1], TYPE_EMPTY);
        let idx = flags.index(3, 3, 0);
        flags.data[idx] = TYPE_OBSTACLE;
        let sdf = obstacle_levelset(&flags);
        assert!(sdf.data[idx] < 0.0);
        assert!(sdf.data[sdf.index(3, 5, 0)] > sdf.data[sdf.index(3, 4, 0)]);
        assert!(sdf.data[sdf.index(3, 4, 0)] > 0.0);
    }

    #[test]
    fn symmetry_and_center_of_mass() {
        let mut grid = RealGrid::new([4, 3, 1], 0.0);
        grid.data[grid.index(3, 1, 0)] = 2.0;
        let mut err = RealGrid::new([4, 3, 1], 0.0);
        check_symmetry(&mut grid, Some(&mut err), true, 0, 0);
        assert_eq!(grid.data[grid.index(0, 1, 0)], 2.0);
        assert_eq!(err.data[err.index(0, 1, 0)], 2.0);
        let com = calc_center_of_mass(&grid);
        assert!((com[0] - 2.0).abs() < 1e-6);
    }

    #[test]
    fn gaussian_kernel_and_blur() {
        let kernel = GaussianKernelCreator::new(1.0, 0);
        assert_eq!(kernel.dim, 7);
        assert!(kernel.kernel_value(3) > kernel.kernel_value(0));
        let mut grid = RealGrid::new([9, 9, 1], 0.0);
        let idx = grid.index(4, 4, 0);
        grid.data[idx] = 1.0;
        let mut blurred = RealGrid::new([9, 9, 1], 0.0);
        blur_real_grid(&grid, &mut blurred, 1.0);
        assert!(blurred.data[idx] > blurred.data[blurred.index(4, 6, 0)]);
        assert!(blurred.data[blurred.index(4, 6, 0)] > 0.0);
    }

    #[test]
    fn vortex_tangential() {
        let phi = RealGrid::new([9, 9, 1], 1.0);
        let mut vel = MacGrid::new([9, 9, 1], [0.0; 3]);
        init_vortex_velocity(&phi, &mut vel, [4.0, 4.0, 0.0], 2.0);
        // Right of centre, y-velocity positive, x near zero.
        let v = vel.data[vel.index(7, 4, 0)];
        assert!(v[1] > 0.0);
    }
}
