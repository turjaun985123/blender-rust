//! Rust port of Mantaflow `plugin/flip.cpp` (preprocessed upstream):
//! FLIP particle seeding, level-set reconstruction from particles, and
//! particle/grid velocity transfers (PIC/FLIP).
//!
//! Third-party code: Mantaflow fluid solver framework, Apache License 2.0
//! (see `extern/mantaflow/README.blender`). Independent Rust
//! reimplementation of the public behaviour. Generated Python
//! registration (`_W_*`/`PbRegister_*`) and TBB `KernelBase` scaffolding
//! are not ported. Also not ported exactly: `RandomStream`'s sequence
//! (a seeded xorshift is used, so jitter differs), `Shape` geometry
//! (a closure predicate is taken), `Matrix3x3f::eigenvalues` in the
//! level-set correction (largest eigenvalue estimated by power
//! iteration on the symmetrised Jacobian), and `BasicParticleSystem`
//! buffering/compression (particles are a plain vector with an active
//! flag; `doCompress` is an explicit retain).

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/plugin/flip.cpp";
pub const ORIGINAL_LINES: u32 = 2812;
pub const STATUS: &str =
    "written-partial: PbRegister/Python wrappers, TBB KernelBase scaffolding, exact RandomStream sequence, Shape geometry, Matrix3x3f eigenvalues, particle buffering/compression unported";

pub type Real = f32;
pub type Vec3 = [Real; 3];
pub const VECTOR_EPSILON: Real = 1e-6;

pub const TYPE_FLUID: i32 = 1;
pub const TYPE_OBSTACLE: i32 = 2;
pub const TYPE_EMPTY: i32 = 4;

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
    pub fn in_bounds(&self, i: i32, j: i32, k: i32) -> bool {
        i >= 0
            && j >= 0
            && k >= 0
            && i < self.size[0] as i32
            && j < self.size[1] as i32
            && k < self.size[2] as i32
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
pub type IntGrid = Grid<i32>;

impl FlagGrid {
    pub fn flag_at(&self, i: i32, j: i32, k: i32) -> i32 {
        if self.in_bounds(i, j, k) {
            self.data[self.index(i as usize, j as usize, k as usize)]
        } else {
            TYPE_OBSTACLE
        }
    }
    pub fn is_fluid(&self, i: i32, j: i32, k: i32) -> bool {
        self.flag_at(i, j, k) & TYPE_FLUID != 0
    }
    pub fn is_obstacle(&self, i: i32, j: i32, k: i32) -> bool {
        self.flag_at(i, j, k) & TYPE_OBSTACLE != 0
    }
    pub fn is_empty(&self, i: i32, j: i32, k: i32) -> bool {
        self.flag_at(i, j, k) & TYPE_EMPTY != 0
    }
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn norm(a: Vec3) -> Real {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
fn norm_square(a: Vec3) -> Real {
    a[0] * a[0] + a[1] * a[1] + a[2] * a[2]
}

/// Trilinear interpolation of a cell-centred scalar grid at `pos`
/// (cell centres at i+0.5), clamped at borders. `getInterpolated`.
pub fn interpolated(grid: &RealGrid, pos: Vec3) -> Real {
    let p = [pos[0] - 0.5, pos[1] - 0.5, pos[2] - 0.5];
    let base = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let frac = [p[0] - base[0] as Real, p[1] - base[1] as Real, p[2] - base[2] as Real];
    let mut sum = 0.0;
    for dk in 0..2 {
        for dj in 0..2 {
            for di in 0..2 {
                let w = (if di == 0 { 1.0 - frac[0] } else { frac[0] })
                    * (if dj == 0 { 1.0 - frac[1] } else { frac[1] })
                    * (if dk == 0 { 1.0 - frac[2] } else { frac[2] });
                sum += w * grid.clamped(base[0] + di, base[1] + dj, base[2] + dk);
            }
        }
    }
    sum
}

/// Trilinear interpolation of one MAC component: component c lives on
/// faces offset by -0.5 along c relative to cell centres.
fn interpolated_mac_comp(vel: &MacGrid, pos: Vec3, comp: usize) -> Real {
    let mut p = [pos[0] - 0.5, pos[1] - 0.5, pos[2] - 0.5];
    p[comp] += 0.5;
    let base = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let frac = [p[0] - base[0] as Real, p[1] - base[1] as Real, p[2] - base[2] as Real];
    let mut sum = 0.0;
    for dk in 0..2 {
        for dj in 0..2 {
            for di in 0..2 {
                let w = (if di == 0 { 1.0 - frac[0] } else { frac[0] })
                    * (if dj == 0 { 1.0 - frac[1] } else { frac[1] })
                    * (if dk == 0 { 1.0 - frac[2] } else { frac[2] });
                sum += w * vel.clamped(base[0] + di, base[1] + dj, base[2] + dk)[comp];
            }
        }
    }
    sum
}

/// `MACGrid::getInterpolated`.
pub fn interpolated_mac(vel: &MacGrid, pos: Vec3) -> Vec3 {
    [
        interpolated_mac_comp(vel, pos, 0),
        interpolated_mac_comp(vel, pos, 1),
        interpolated_mac_comp(vel, pos, 2),
    ]
}

/// One particle (`BasicParticleSystem` entry, reduced).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub pos: Vec3,
    pub active: bool,
    pub flag: i32,
}

impl Particle {
    pub fn new(pos: Vec3) -> Self {
        Self { pos, active: true, flag: 0 }
    }
}

/// Seeded xorshift standing in for `RandomStream` (sequence differs).
pub struct RandomStream {
    state: u64,
}

impl RandomStream {
    pub fn new(seed: u64) -> Self {
        Self { state: seed.max(1) }
    }
    pub fn next_real(&mut self) -> Real {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        ((x >> 40) as Real) / ((1u64 << 24) as Real)
    }
    pub fn vec3(&mut self) -> Vec3 {
        [self.next_real(), self.next_real(), self.next_real()]
    }
}

fn sub_positions(
    cell: [usize; 3],
    discretization: usize,
    randomness: Real,
    is_3d: bool,
    rand: &mut RandomStream,
) -> Vec<Vec3> {
    let disp = 1.0 / discretization as Real;
    let jlen = randomness / discretization as Real;
    let mut out = Vec::new();
    let dk_max = if is_3d { discretization } else { 1 };
    for dk in 0..dk_max {
        for dj in 0..discretization {
            for di in 0..discretization {
                let r = rand.vec3();
                let mut subpos = [
                    cell[0] as Real + disp * (0.5 + di as Real) + jlen * (1.0 - 2.0 * r[0]),
                    cell[1] as Real + disp * (0.5 + dj as Real) + jlen * (1.0 - 2.0 * r[1]),
                    cell[2] as Real + disp * (0.5 + dk as Real) + jlen * (1.0 - 2.0 * r[2]),
                ];
                if !is_3d {
                    subpos[2] = 0.5;
                }
                out.push(subpos);
            }
        }
    }
    out
}

/// `sampleFlagsWithParticles`: seed fluid cells on a jittered sub-grid.
pub fn sample_flags_with_particles(
    flags: &FlagGrid,
    parts: &mut Vec<Particle>,
    discretization: usize,
    randomness: Real,
    seed: u64,
) {
    let mut rand = RandomStream::new(seed);
    let [nx, ny, nz] = flags.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                if flags.is_obstacle(i as i32, j as i32, k as i32) {
                    continue;
                }
                if flags.is_fluid(i as i32, j as i32, k as i32) {
                    for pos in sub_positions([i, j, k], discretization, randomness, flags.is_3d(), &mut rand) {
                        parts.push(Particle::new(pos));
                    }
                }
            }
        }
    }
}

/// `sampleLevelsetWithParticles`: seed where phi < 1.733 at the cell and
/// the interpolated phi at the sub-position is inside (<= 0).
#[allow(clippy::too_many_arguments)]
pub fn sample_levelset_with_particles(
    phi: &RealGrid,
    flags: &FlagGrid,
    parts: &mut Vec<Particle>,
    discretization: usize,
    randomness: Real,
    reset: bool,
    refill_empty: bool,
    particle_flag: i32,
    seed: u64,
) {
    if reset {
        parts.clear();
    }
    let mut rand = RandomStream::new(seed);
    let [nx, ny, nz] = phi.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                if flags.is_obstacle(i as i32, j as i32, k as i32) {
                    continue;
                }
                if refill_empty && flags.is_fluid(i as i32, j as i32, k as i32) {
                    continue;
                }
                if phi.data[phi.index(i, j, k)] < 1.733 {
                    for pos in sub_positions([i, j, k], discretization, randomness, phi.is_3d(), &mut rand) {
                        if interpolated(phi, pos) > 0.0 {
                            continue;
                        }
                        let mut p = Particle::new(pos);
                        if particle_flag >= 0 {
                            p.flag = particle_flag;
                        }
                        parts.push(p);
                    }
                }
            }
        }
    }
}

/// `sampleShapeWithParticles`: seed inside a shape predicate, optionally
/// excluding an SDF region (exclude <= 0 is skipped).
#[allow(clippy::too_many_arguments)]
pub fn sample_shape_with_particles(
    is_inside: &dyn Fn(Vec3) -> bool,
    flags: &FlagGrid,
    parts: &mut Vec<Particle>,
    discretization: usize,
    randomness: Real,
    reset: bool,
    refill_empty: bool,
    exclude: Option<&RealGrid>,
    seed: u64,
) {
    if reset {
        parts.clear();
    }
    let mut rand = RandomStream::new(seed);
    let [nx, ny, nz] = flags.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                if flags.is_obstacle(i as i32, j as i32, k as i32) {
                    continue;
                }
                if refill_empty && flags.is_fluid(i as i32, j as i32, k as i32) {
                    continue;
                }
                for pos in sub_positions([i, j, k], discretization, randomness, flags.is_3d(), &mut rand) {
                    if let Some(ex) = exclude {
                        if interpolated(ex, pos) <= 0.0 {
                            continue;
                        }
                    }
                    if is_inside(pos) {
                        parts.push(Particle::new(pos));
                    }
                }
            }
        }
    }
}

fn excluded(ptype: Option<&[i32]>, idx: usize, exclude: i32) -> bool {
    ptype.map_or(false, |t| t.get(idx).map_or(false, |v| v & exclude != 0))
}

/// `knClearFluidFlags` + particle marking + optional obstacle-neighbour
/// pass (`knSetNbObstacle`) = `markFluidCells`.
pub fn mark_fluid_cells(
    parts: &[Particle],
    flags: &mut FlagGrid,
    phi_obs: Option<&RealGrid>,
    ptype: Option<&[i32]>,
    exclude: i32,
) {
    for f in &mut flags.data {
        if *f & TYPE_FLUID != 0 {
            *f = (*f | TYPE_EMPTY) & !TYPE_FLUID;
        }
    }
    for (idx, part) in parts.iter().enumerate() {
        if !part.active || excluded(ptype, idx, exclude) {
            continue;
        }
        let cell = [
            part.pos[0].floor() as i32,
            part.pos[1].floor() as i32,
            part.pos[2].floor() as i32,
        ];
        if flags.in_bounds(cell[0], cell[1], cell[2])
            && flags.is_empty(cell[0], cell[1], cell[2])
        {
            let idx = flags.index(cell[0] as usize, cell[1] as usize, cell[2] as usize);
            flags.data[idx] = (flags.data[idx] | TYPE_FLUID) & !TYPE_EMPTY;
        }
    }
    if let Some(phi_obs) = phi_obs {
        let old = flags.clone();
        let [nx, ny, nz] = flags.size;
        for k in 0..nz {
            for j in 0..ny {
                for i in 0..nx {
                    let (i, j, k) = (i as i32, j as i32, k as i32);
                    if *phi_obs.clamped(i, j, k) > 0.0 || !old.is_empty(i, j, k) {
                        continue;
                    }
                    let mut set = false;
                    for axis in 0..3 {
                        if axis == 2 && !flags.is_3d() {
                            continue;
                        }
                        for dir in [-1i32, 1] {
                            let mut nb = [i, j, k];
                            nb[axis] += dir;
                            let mut opp = [i, j, k];
                            opp[axis] -= dir;
                            if old.is_fluid(nb[0], nb[1], nb[2])
                                && *phi_obs.clamped(opp[0], opp[1], opp[2]) <= 0.0
                            {
                                set = true;
                            }
                        }
                    }
                    if set {
                        let idx = flags.index(i as usize, j as usize, k as usize);
                        flags.data[idx] = (old.data[idx] | TYPE_FLUID) & !TYPE_EMPTY;
                    }
                }
            }
        }
    }
}

/// `testInitGridWithPos`: grid = |cell index vector| (debug helper).
pub fn test_init_grid_with_pos(grid: &mut RealGrid) {
    let [nx, ny, nz] = grid.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let idx = grid.index(i, j, k);
                grid.data[idx] = norm([i as Real, j as Real, k as Real]);
            }
        }
    }
}

/// `calculateRadiusFactor`: cell diagonal times (factor + 1% safety).
pub fn calculate_radius_factor(is_3d: bool, factor: Real) -> Real {
    (if is_3d { 3.0f32.sqrt() } else { 2.0f32.sqrt() }) * (factor + 0.01)
}

/// `adjustNumber`: kill out-of-domain/outside/narrow-band/excess
/// particles, then seed fluid cells below `min_particles` away from the
/// surface. Inactive particles are compacted away at the end.
#[allow(clippy::too_many_arguments)]
pub fn adjust_number(
    parts: &mut Vec<Particle>,
    flags: &FlagGrid,
    min_particles: i32,
    max_particles: i32,
    phi: &RealGrid,
    radius_factor: Real,
    narrow_band: Real,
    exclude: Option<&RealGrid>,
    seed: u64,
) {
    let surface_ls = -calculate_radius_factor(phi.is_3d(), radius_factor);
    let mut counts = IntGrid::new(flags.size, 0);
    for part in parts.iter_mut() {
        if !part.active {
            continue;
        }
        let cell = [
            part.pos[0].floor() as i32,
            part.pos[1].floor() as i32,
            part.pos[2].floor() as i32,
        ];
        if !counts.in_bounds(cell[0], cell[1], cell[2]) {
            part.active = false;
            continue;
        }
        let phiv = interpolated(phi, part.pos);
        if phiv > 0.0 || (narrow_band > 0.0 && phiv < -narrow_band) {
            part.active = false;
            continue;
        }
        let at_surface = phiv > surface_ls;
        let idx = counts.index(cell[0] as usize, cell[1] as usize, cell[2] as usize);
        if counts.data[idx] > max_particles && !at_surface {
            part.active = false;
        } else {
            counts.data[idx] += 1;
        }
    }
    let mut rand = RandomStream::new(seed);
    let [nx, ny, nz] = flags.size;
    let mut seeded = Vec::new();
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let idx = counts.index(i, j, k);
                let cnt = counts.data[idx];
                if phi.data[idx] > surface_ls {
                    continue;
                }
                if narrow_band > 0.0 && phi.data[idx] < -narrow_band {
                    continue;
                }
                if let Some(ex) = exclude {
                    if ex.data[idx] < 0.0 {
                        continue;
                    }
                }
                if flags.is_fluid(i as i32, j as i32, k as i32) && cnt < min_particles {
                    for _ in cnt..min_particles {
                        let r = rand.vec3();
                        seeded.push(Particle::new([
                            i as Real + r[0],
                            j as Real + r[1],
                            k as Real + r[2],
                        ]));
                    }
                }
            }
        }
    }
    parts.retain(|p| p.active);
    parts.extend(seeded);
}

/// `debugIntToReal`.
pub fn debug_int_to_real(source: &IntGrid, dest: &mut RealGrid, factor: Real) {
    for (d, s) in dest.data.iter_mut().zip(&source.data) {
        *d = *s as Real * factor;
    }
}

/// `gridParticleIndex`: counting sort of particles by cell. Returns
/// (per-cell start index grid, source indices in cell order); particles
/// in cell c are `order[index[c]..index[next cell]]`.
pub fn grid_particle_index(parts: &[Particle], flags: &FlagGrid) -> (IntGrid, Vec<usize>) {
    let mut index = IntGrid::new(flags.size, 0);
    let cell_of = |part: &Particle| {
        [
            part.pos[0].floor() as i32,
            part.pos[1].floor() as i32,
            part.pos[2].floor() as i32,
        ]
    };
    for part in parts {
        if !part.active {
            continue;
        }
        let c = cell_of(part);
        if index.in_bounds(c[0], c[1], c[2]) {
            let idx = index.index(c[0] as usize, c[1] as usize, c[2] as usize);
            index.data[idx] += 1;
        }
    }
    let mut running = 0;
    for v in &mut index.data {
        let num = *v;
        *v = running;
        running += num;
    }
    let mut order = vec![0usize; running as usize];
    let mut counter = IntGrid::new(flags.size, 0);
    for (src, part) in parts.iter().enumerate() {
        if !part.active {
            continue;
        }
        let c = cell_of(part);
        if !index.in_bounds(c[0], c[1], c[2]) {
            continue;
        }
        let idx = index.index(c[0] as usize, c[1] as usize, c[2] as usize);
        order[(index.data[idx] + counter.data[idx]) as usize] = src;
        counter.data[idx] += 1;
    }
    (index, order)
}

/// Particles in cells neighbouring (i,j,k) within radius r, via the index.
fn neighbour_particles<'a>(
    parts: &'a [Particle],
    index: &'a IntGrid,
    order: &'a [usize],
    cell: [i32; 3],
    r: i32,
    is_3d: bool,
) -> impl Iterator<Item = (usize, &'a Particle)> + 'a {
    let (kz_lo, kz_hi) = if is_3d { (cell[2] - r, cell[2] + r) } else { (0, 0) };
    (kz_lo..=kz_hi).flat_map(move |k| {
        (cell[1] - r..=cell[1] + r).flat_map(move |j| {
            (cell[0] - r..=cell[0] + r).flat_map(move |i| {
                if !index.in_bounds(i, j, k) {
                    return Vec::new().into_iter();
                }
                let flat = index.index(i as usize, j as usize, k as usize);
                let start = index.data[flat] as usize;
                let end = if flat + 1 < index.data.len() {
                    index.data[flat + 1] as usize
                } else {
                    order.len()
                };
                order[start..end]
                    .iter()
                    .map(|&src| (src, &parts[src]))
                    .collect::<Vec<_>>()
                    .into_iter()
            })
        })
    })
}

fn set_bound(phi: &mut RealGrid, value: Real) {
    // `setBound(0.5, 0)`: boundary layer (width 0 upstream call still
    // touches the outermost cells in this reduced port only when 3-D
    // faces exist) — here: clamp outer layer to at most `value` is NOT
    // upstream; upstream sets boundary cells to the value. Width 0 in
    // the call means only the domain faces. We set the outermost layer.
    let [nx, ny, nz] = phi.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                if i == 0 || j == 0 || i == nx - 1 || j == ny - 1 || (phi.is_3d() && (k == 0 || k == nz - 1)) {
                    let idx = phi.index(i, j, k);
                    phi.data[idx] = value;
                }
            }
        }
    }
}

/// `unionParticleLevelset` (`ComputeUnionLevelsetPindex`): phi is the
/// min over nearby particles of |cell centre - pos| - radius.
pub fn union_particle_levelset(
    parts: &[Particle],
    order: &[usize],
    index: &IntGrid,
    phi: &mut RealGrid,
    radius_factor: Real,
    ptype: Option<&[i32]>,
    exclude: i32,
) {
    let radius = 0.5 * calculate_radius_factor(phi.is_3d(), radius_factor);
    let r = radius as i32 + 1;
    let [nx, ny, nz] = phi.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let grid_pos = [i as Real + 0.5, j as Real + 0.5, k as Real + 0.5];
                let mut phiv = radius;
                for (src, part) in
                    neighbour_particles(parts, index, order, [i as i32, j as i32, k as i32], r, phi.is_3d())
                {
                    if excluded(ptype, src, exclude) {
                        continue;
                    }
                    phiv = phiv.min(norm(sub(grid_pos, part.pos)).abs() - radius);
                }
                let idx = phi.index(i, j, k);
                phi.data[idx] = phiv;
            }
        }
    }
    set_bound(phi, 0.5);
}

/// Weighted-average level set core (`ComputeAveragedLevelsetWeight`),
/// optionally saving weighted position/radius accumulators.
#[allow(clippy::too_many_arguments)]
pub fn averaged_levelset_weight(
    parts: &[Particle],
    order: &[usize],
    index: &IntGrid,
    phi: &mut RealGrid,
    radius: Real,
    ptype: Option<&[i32]>,
    exclude: i32,
    save_p_acc: Option<&mut Vec3Grid>,
    save_r_acc: Option<&mut RealGrid>,
) {
    let sradius_inv = 1.0 / (4.0 * radius * radius);
    let r = radius as i32 + 1;
    let mut save_p_acc = save_p_acc;
    let mut save_r_acc = save_r_acc;
    let [nx, ny, nz] = phi.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let grid_pos = [i as Real + 0.5, j as Real + 0.5, k as Real + 0.5];
                let (mut wacc, mut racc) = (0.0, 0.0);
                let mut pacc = [0.0; 3];
                for (src, part) in
                    neighbour_particles(parts, index, order, [i as i32, j as i32, k as i32], r, phi.is_3d())
                {
                    if excluded(ptype, src, exclude) {
                        continue;
                    }
                    let s = norm_square(sub(grid_pos, part.pos)) * sradius_inv;
                    let w = (1.0 - s).max(0.0);
                    wacc += w;
                    racc += radius * w;
                    pacc = [pacc[0] + part.pos[0] * w, pacc[1] + part.pos[1] * w, pacc[2] + part.pos[2] * w];
                }
                let idx = phi.index(i, j, k);
                if wacc > VECTOR_EPSILON {
                    racc /= wacc;
                    pacc = [pacc[0] / wacc, pacc[1] / wacc, pacc[2] / wacc];
                    phi.data[idx] = norm(sub(grid_pos, pacc)).abs() - racc;
                    if let Some(save) = save_p_acc.as_deref_mut() {
                        save.data[idx] = pacc;
                    }
                    if let Some(save) = save_r_acc.as_deref_mut() {
                        save.data[idx] = racc;
                    }
                } else {
                    phi.data[idx] = radius;
                }
            }
        }
    }
}

/// One smoothing pass (`knSmoothGrid`); `neg` keeps the smaller of the
/// smoothed and original value (`knSmoothGridNeg`).
pub fn smooth_grid(grid: &RealGrid, factor: Real, neg: bool) -> RealGrid {
    let mut out = grid.clone();
    let [nx, ny, nz] = grid.size;
    let (k_lo, k_hi) = if grid.is_3d() { (1, nz - 1) } else { (0, 1) };
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let (i, j, k) = (i as i32, j as i32, k as i32);
                let mut val = grid.clamped(i, j, k)
                    + grid.clamped(i + 1, j, k)
                    + grid.clamped(i - 1, j, k)
                    + grid.clamped(i, j + 1, k)
                    + grid.clamped(i, j - 1, k);
                if grid.is_3d() {
                    val += grid.clamped(i, j, k + 1) + grid.clamped(i, j, k - 1);
                }
                val *= factor;
                let idx = grid.index(i as usize, j as usize, k as usize);
                out.data[idx] = if neg && val >= out.data[idx] {
                    grid.data[idx]
                } else {
                    val
                };
            }
        }
    }
    out
}

fn smooth_levelset(phi: &mut RealGrid, smoothen: usize, smoothen_neg: usize) {
    let factor = 1.0 / if phi.is_3d() { 7.0 } else { 5.0 };
    for i in 0..smoothen.max(smoothen_neg) {
        if i < smoothen {
            *phi = smooth_grid(phi, factor, false);
        }
        if i < smoothen_neg {
            *phi = smooth_grid(phi, factor, true);
        }
    }
}

/// `averagedParticleLevelset`.
#[allow(clippy::too_many_arguments)]
pub fn averaged_particle_levelset(
    parts: &[Particle],
    order: &[usize],
    index: &IntGrid,
    phi: &mut RealGrid,
    radius_factor: Real,
    smoothen: usize,
    smoothen_neg: usize,
    ptype: Option<&[i32]>,
    exclude: i32,
) {
    let radius = 0.5 * calculate_radius_factor(phi.is_3d(), radius_factor);
    averaged_levelset_weight(parts, order, index, phi, radius, ptype, exclude, None, None);
    smooth_levelset(phi, smoothen, smoothen_neg);
    set_bound(phi, 0.5);
}

/// Largest eigenvalue estimate of a 3x3 Jacobian via power iteration on
/// its symmetrisation (upstream: exact `eigenvalues()`).
fn max_eigenvalue(jac: [[Real; 3]; 3]) -> Real {
    let sym = |a: usize, b: usize| 0.5 * (jac[a][b] + jac[b][a]);
    let mut v = [1.0, 0.3, 0.1];
    for _ in 0..32 {
        let w = [
            sym(0, 0) * v[0] + sym(0, 1) * v[1] + sym(0, 2) * v[2],
            sym(1, 0) * v[0] + sym(1, 1) * v[1] + sym(1, 2) * v[2],
            sym(2, 0) * v[0] + sym(2, 1) * v[1] + sym(2, 2) * v[2],
        ];
        let l = norm(w);
        if l < VECTOR_EPSILON {
            return 0.0;
        }
        v = [w[0] / l, w[1] / l, w[2] / l];
    }
    let w = [
        sym(0, 0) * v[0] + sym(0, 1) * v[1] + sym(0, 2) * v[2],
        sym(1, 0) * v[0] + sym(1, 1) * v[1] + sym(1, 2) * v[2],
        sym(2, 0) * v[0] + sym(2, 1) * v[1] + sym(2, 2) * v[2],
    ];
    v[0] * w[0] + v[1] * w[1] + v[2] * w[2]
}

/// `correctLevelset`: shrink the effective radius where the weighted
/// position field stretches (Jacobian eigenvalue above t_low).
pub fn correct_levelset(
    phi: &mut RealGrid,
    p_acc: &Vec3Grid,
    r_acc: &RealGrid,
    radius: Real,
    t_low: Real,
    t_high: Real,
) {
    let [nx, ny, nz] = phi.size;
    let (k_lo, k_hi) = if phi.is_3d() { (1, nz - 1) } else { (0, 1) };
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let idx = phi.index(i, j, k);
                if r_acc.data[idx] <= VECTOR_EPSILON {
                    continue;
                }
                let (i, j, k) = (i as i32, j as i32, k as i32);
                let mut jac = [[0.0; 3]; 3];
                for comp in 0..3 {
                    jac[comp][0] =
                        0.5 * (p_acc.clamped(i + 1, j, k)[comp] - p_acc.clamped(i - 1, j, k)[comp]);
                    jac[comp][1] =
                        0.5 * (p_acc.clamped(i, j + 1, k)[comp] - p_acc.clamped(i, j - 1, k)[comp]);
                    jac[comp][2] =
                        0.5 * (p_acc.clamped(i, j, k + 1)[comp] - p_acc.clamped(i, j, k - 1)[comp]);
                }
                let max_ev = max_eigenvalue(jac);
                let mut correction = 1.0;
                if max_ev >= t_low {
                    let t = (t_high - max_ev) / (t_high - t_low);
                    correction = t * t * t - 3.0 * t * t + 3.0 * t;
                }
                correction = correction.clamp(0.0, 1.0);
                let grid_pos = [i as Real + 0.5, j as Real + 0.5, k as Real + 0.5];
                let corrected =
                    norm(sub(grid_pos, p_acc.data[idx])).abs() - r_acc.data[idx] * correction;
                phi.data[idx] = corrected.min(radius);
            }
        }
    }
}

/// `improvedParticleLevelset`.
#[allow(clippy::too_many_arguments)]
pub fn improved_particle_levelset(
    parts: &[Particle],
    order: &[usize],
    index: &IntGrid,
    phi: &mut RealGrid,
    radius_factor: Real,
    smoothen: usize,
    smoothen_neg: usize,
    t_low: Real,
    t_high: Real,
    ptype: Option<&[i32]>,
    exclude: i32,
) {
    let mut save_p = Vec3Grid::new(phi.size, [0.0; 3]);
    let mut save_r = RealGrid::new(phi.size, 0.0);
    let radius = 0.5 * calculate_radius_factor(phi.is_3d(), radius_factor);
    averaged_levelset_weight(
        parts,
        order,
        index,
        phi,
        radius,
        ptype,
        exclude,
        Some(&mut save_p),
        Some(&mut save_r),
    );
    correct_levelset(phi, &save_p, &save_r, radius, t_low, t_high);
    smooth_levelset(phi, smoothen, smoothen_neg);
    set_bound(phi, 0.5);
}

/// Gradient of a scalar grid at a cell (central differences).
fn grid_gradient(grid: &RealGrid, i: i32, j: i32, k: i32) -> Vec3 {
    [
        0.5 * (grid.clamped(i + 1, j, k) - grid.clamped(i - 1, j, k)),
        0.5 * (grid.clamped(i, j + 1, k) - grid.clamped(i, j - 1, k)),
        if grid.is_3d() {
            0.5 * (grid.clamped(i, j, k + 1) - grid.clamped(i, j, k - 1))
        } else {
            0.0
        },
    ]
}

/// `pushOutofObs` (`knPushOutofObs`): move particles inside the obstacle
/// SDF out along its gradient to `thresh + shift`.
pub fn push_out_of_obs(
    parts: &mut [Particle],
    flags: &FlagGrid,
    phi_obs: &RealGrid,
    shift: Real,
    thresh: Real,
    ptype: Option<&[i32]>,
    exclude: i32,
) {
    for (idx, part) in parts.iter_mut().enumerate() {
        if !part.active || excluded(ptype, idx, exclude) {
            continue;
        }
        let cell = [
            part.pos[0].floor() as i32,
            part.pos[1].floor() as i32,
            part.pos[2].floor() as i32,
        ];
        if !flags.in_bounds(cell[0], cell[1], cell[2]) {
            continue;
        }
        let v = interpolated(phi_obs, part.pos);
        if v < thresh {
            let grad = grid_gradient(phi_obs, cell[0], cell[1], cell[2]);
            let len = norm(grad);
            if len < VECTOR_EPSILON {
                continue;
            }
            let s = (thresh - v + shift) / len;
            part.pos = [
                part.pos[0] + grad[0] * s,
                part.pos[1] + grad[1] * s,
                part.pos[2] + grad[2] * s,
            ];
        }
    }
}

/// Splat a value trilinearly into a scalar grid + weight grid
/// (`setInterpolated` with weight accumulation).
fn splat_real(target: &mut RealGrid, weight: &mut RealGrid, pos: Vec3, value: Real) {
    let p = [pos[0] - 0.5, pos[1] - 0.5, pos[2] - 0.5];
    let base = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let frac = [p[0] - base[0] as Real, p[1] - base[1] as Real, p[2] - base[2] as Real];
    for dk in 0..2 {
        for dj in 0..2 {
            for di in 0..2 {
                let cell = [base[0] + di, base[1] + dj, base[2] + dk];
                if !target.in_bounds(cell[0], cell[1], cell[2]) {
                    continue;
                }
                let w = (if di == 0 { 1.0 - frac[0] } else { frac[0] })
                    * (if dj == 0 { 1.0 - frac[1] } else { frac[1] })
                    * (if dk == 0 { 1.0 - frac[2] } else { frac[2] });
                let idx = target.index(cell[0] as usize, cell[1] as usize, cell[2] as usize);
                target.data[idx] += value * w;
                weight.data[idx] += w;
            }
        }
    }
}

/// `knSafeDivReal`: divide by weights, zeroing below the cutoff.
pub fn safe_divide_real(grid: &mut RealGrid, weights: &RealGrid, cutoff: Real) {
    for (v, w) in grid.data.iter_mut().zip(&weights.data) {
        *v = if *w < cutoff { 0.0 } else { *v / *w };
    }
}

/// `mapPartsToGrid` / `mapLinearRealHelper`.
pub fn map_parts_to_grid(target: &mut RealGrid, parts: &[Particle], source: &[Real]) {
    let mut weight = RealGrid::new(target.size, 0.0);
    for v in &mut target.data {
        *v = 0.0;
    }
    for (part, &value) in parts.iter().zip(source) {
        if part.active {
            splat_real(target, &mut weight, part.pos, value);
        }
    }
    safe_divide_real(target, &weight, VECTOR_EPSILON);
}

/// `mapPartsToGridVec3` (component-wise).
pub fn map_parts_to_grid_vec3(target: &mut Vec3Grid, parts: &[Particle], source: &[Vec3]) {
    let mut weight = RealGrid::new(target.size, 0.0);
    for v in &mut target.data {
        *v = [0.0; 3];
    }
    // Splat with shared weights: reuse scalar splat per component on
    // temporary grids, accumulating weight only once via component 0.
    let mut comps: Vec<RealGrid> = (0..3).map(|_| RealGrid::new(target.size, 0.0)).collect();
    for (part, value) in parts.iter().zip(source) {
        if !part.active {
            continue;
        }
        let mut w0 = RealGrid::new(target.size, 0.0);
        splat_real(&mut comps[0], &mut w0, part.pos, value[0]);
        for (idx, w) in weight.data.iter_mut().zip(&w0.data) {
            *idx += w;
        }
        let mut dummy = RealGrid::new(target.size, 0.0);
        splat_real(&mut comps[1], &mut dummy, part.pos, value[1]);
        let mut dummy = RealGrid::new(target.size, 0.0);
        splat_real(&mut comps[2], &mut dummy, part.pos, value[2]);
    }
    for comp in &mut comps {
        safe_divide_real(comp, &weight, VECTOR_EPSILON);
    }
    for idx in 0..target.data.len() {
        target.data[idx] = [comps[0].data[idx], comps[1].data[idx], comps[2].data[idx]];
    }
}

/// `mapGridToParts` (`knMapFromGrid`).
pub fn map_grid_to_parts(source: &RealGrid, parts: &[Particle], target: &mut [Real]) {
    for (part, out) in parts.iter().zip(target.iter_mut()) {
        if part.active {
            *out = interpolated(source, part.pos);
        }
    }
}

/// `mapGridToPartsVec3`: centred Vec3 grid sampled per component.
pub fn map_grid_to_parts_vec3(source: &Vec3Grid, parts: &[Particle], target: &mut [Vec3]) {
    let comps: Vec<RealGrid> = (0..3)
        .map(|c| RealGrid {
            size: source.size,
            data: source.data.iter().map(|v| v[c]).collect(),
        })
        .collect();
    for (part, out) in parts.iter().zip(target.iter_mut()) {
        if part.active {
            *out = [
                interpolated(&comps[0], part.pos),
                interpolated(&comps[1], part.pos),
                interpolated(&comps[2], part.pos),
            ];
        }
    }
}

/// `mapPartsToMAC`: splat particle velocities onto MAC faces with
/// per-component weights, normalise, snapshot into `vel_old`. Returns
/// the weight grid (upstream optionally keeps it for extrapolation).
pub fn map_parts_to_mac(
    vel: &mut MacGrid,
    vel_old: &mut MacGrid,
    parts: &[Particle],
    part_vel: &[Vec3],
    ptype: Option<&[i32]>,
    exclude: i32,
) -> Vec3Grid {
    let mut weight = Vec3Grid::new(vel.size, [0.0; 3]);
    for v in &mut vel.data {
        *v = [0.0; 3];
    }
    for (idx, (part, value)) in parts.iter().zip(part_vel).enumerate() {
        if !part.active || excluded(ptype, idx, exclude) {
            continue;
        }
        for comp in 0..3 {
            // Face-centred splat: shift position by +0.5 along comp so
            // the cell-centred splat lands on face locations.
            let mut pos = part.pos;
            pos[comp] += 0.5;
            let mut comp_grid = RealGrid {
                size: vel.size,
                data: vel.data.iter().map(|v| v[comp]).collect(),
            };
            let mut comp_weight = RealGrid {
                size: vel.size,
                data: weight.data.iter().map(|v| v[comp]).collect(),
            };
            splat_real(&mut comp_grid, &mut comp_weight, pos, value[comp]);
            for (cell, v) in vel.data.iter_mut().zip(&comp_grid.data) {
                cell[comp] = *v;
            }
            for (cell, w) in weight.data.iter_mut().zip(&comp_weight.data) {
                cell[comp] = *w;
            }
        }
    }
    // Stomp tiny weights, then safe-divide per component.
    for idx in 0..vel.data.len() {
        for comp in 0..3 {
            let w = weight.data[idx][comp];
            vel.data[idx][comp] = if w < VECTOR_EPSILON {
                0.0
            } else {
                vel.data[idx][comp] / w
            };
            if w < VECTOR_EPSILON {
                weight.data[idx][comp] = 0.0;
            }
        }
    }
    *vel_old = vel.clone();
    weight
}

/// `mapMACToParts` (pure PIC).
pub fn map_mac_to_parts(
    vel: &MacGrid,
    parts: &[Particle],
    part_vel: &mut [Vec3],
    ptype: Option<&[i32]>,
    exclude: i32,
) {
    for (idx, (part, out)) in parts.iter().zip(part_vel.iter_mut()).enumerate() {
        if part.active && !excluded(ptype, idx, exclude) {
            *out = interpolated_mac(vel, part.pos);
        }
    }
}

/// `flipVelocityUpdate`: blend FLIP delta with PIC by `flip_ratio`.
pub fn flip_velocity_update(
    vel: &MacGrid,
    vel_old: &MacGrid,
    parts: &[Particle],
    part_vel: &mut [Vec3],
    flip_ratio: Real,
    ptype: Option<&[i32]>,
    exclude: i32,
) {
    for (idx, (part, out)) in parts.iter().zip(part_vel.iter_mut()).enumerate() {
        if !part.active || excluded(ptype, idx, exclude) {
            continue;
        }
        let v = interpolated_mac(vel, part.pos);
        let delta = sub(v, interpolated_mac(vel_old, part.pos));
        for c in 0..3 {
            out[c] = flip_ratio * (out[c] + delta[c]) + (1.0 - flip_ratio) * v[c];
        }
    }
}

/// `combineGridVel` (`knCombineVels`): where particle weight exceeds
/// `thresh`, move the FLIP velocity into `combine_vel` and mark vel -1;
/// elsewhere zero vel. Narrow-band cells deep inside phi are zeroed.
pub fn combine_grid_vel(
    vel: &mut MacGrid,
    weight: &Vec3Grid,
    combine_vel: &mut MacGrid,
    phi: Option<&RealGrid>,
    narrow_band: Real,
    thresh: Real,
) {
    let [nx, ny, nz] = vel.size;
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let idx = vel.index(i, j, k);
                for c in 0..3 {
                    if let Some(phi) = phi {
                        let mut pos = [i as Real, j as Real, k as Real];
                        pos[(c + 1) % 3] += 0.5;
                        pos[(c + 2) % 3] += 0.5;
                        if interpolated(phi, pos) < -narrow_band {
                            vel.data[idx][c] = 0.0;
                            continue;
                        }
                    }
                    if weight.data[idx][c] > thresh {
                        combine_vel.data[idx][c] = vel.data[idx][c];
                        vel.data[idx][c] = -1.0;
                    } else {
                        vel.data[idx][c] = 0.0;
                    }
                }
            }
        }
    }
}

/// `getLaplacian` (`LaplaceOp`): 5/7-point Laplacian, interior only.
pub fn get_laplacian(laplacian: &mut RealGrid, grid: &RealGrid) {
    let [nx, ny, nz] = grid.size;
    let (k_lo, k_hi) = if grid.is_3d() { (1, nz - 1) } else { (0, 1) };
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let (i, j, k) = (i as i32, j as i32, k as i32);
                let c = grid.clamped(i, j, k);
                let mut v = grid.clamped(i + 1, j, k)
                    + grid.clamped(i - 1, j, k)
                    + grid.clamped(i, j + 1, k)
                    + grid.clamped(i, j - 1, k)
                    - 4.0 * c;
                if grid.is_3d() {
                    v += grid.clamped(i, j, k + 1) + grid.clamped(i, j, k - 1) - 2.0 * c;
                }
                let idx = grid.index(i as usize, j as usize, k as usize);
                laplacian.data[idx] = v;
            }
        }
    }
}

/// `getCurvature` (`CurvatureOp` from commonkernels.h).
pub fn get_curvature(curv: &mut RealGrid, grid: &RealGrid, h: Real) {
    let over_h = 1.0 / h;
    let [nx, ny, nz] = grid.size;
    let (k_lo, k_hi) = if grid.is_3d() { (1, nz - 1) } else { (0, 1) };
    for k in k_lo..k_hi {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let (i, j, k) = (i as i32, j as i32, k as i32);
                let g = |di: i32, dj: i32, dk: i32| *grid.clamped(i + di, j + dj, k + dk);
                let x = 0.5 * (g(1, 0, 0) - g(-1, 0, 0)) * over_h;
                let y = 0.5 * (g(0, 1, 0) - g(0, -1, 0)) * over_h;
                let xx = (g(1, 0, 0) - 2.0 * g(0, 0, 0) + g(-1, 0, 0)) * over_h * over_h;
                let yy = (g(0, 1, 0) - 2.0 * g(0, 0, 0) + g(0, -1, 0)) * over_h * over_h;
                let xy = 0.25 * (g(1, 1, 0) + g(-1, -1, 0) - g(-1, 1, 0) - g(1, -1, 0))
                    * over_h
                    * over_h;
                let mut value = x * x * yy + y * y * xx - 2.0 * x * y * xy;
                let mut denom = x * x + y * y;
                if grid.is_3d() {
                    let z = 0.5 * (g(0, 0, 1) - g(0, 0, -1)) * over_h;
                    let zz = (g(0, 0, 1) - 2.0 * g(0, 0, 0) + g(0, 0, -1)) * over_h * over_h;
                    let xz = 0.25 * (g(1, 0, 1) + g(-1, 0, -1) - g(-1, 0, 1) - g(1, 0, -1))
                        * over_h
                        * over_h;
                    let yz = 0.25 * (g(0, 1, 1) + g(0, -1, -1) - g(0, 1, -1) - g(0, -1, 1))
                        * over_h
                        * over_h;
                    value += x * x * zz + z * z * xx + y * y * zz + z * z * yy
                        - 2.0 * (x * z * xz + y * z * yz);
                    denom += z * z;
                }
                let idx = grid.index(i as usize, j as usize, k as usize);
                curv.data[idx] = value / denom.max(VECTOR_EPSILON).powf(1.5);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeding_and_marking() {
        let mut flags = FlagGrid::new([4, 4, 1], TYPE_EMPTY);
        for j in 1..3 {
            for i in 1..3 {
                let idx = flags.index(i, j, 0);
                flags.data[idx] = TYPE_FLUID;
            }
        }
        let mut parts = Vec::new();
        sample_flags_with_particles(&flags, &mut parts, 2, 0.0, 42);
        assert_eq!(parts.len(), 4 * 4);
        let mut flags2 = FlagGrid::new([4, 4, 1], TYPE_EMPTY);
        mark_fluid_cells(&parts, &mut flags2, None, None, 0);
        assert!(flags2.is_fluid(1, 1, 0));
        assert!(!flags2.is_fluid(0, 0, 0));
    }

    #[test]
    fn particle_index_groups_by_cell() {
        let flags = FlagGrid::new([3, 3, 1], TYPE_FLUID);
        let parts = vec![
            Particle::new([2.5, 0.5, 0.5]),
            Particle::new([0.5, 0.5, 0.5]),
            Particle::new([0.6, 0.5, 0.5]),
        ];
        let (index, order) = grid_particle_index(&parts, &flags);
        assert_eq!(order.len(), 3);
        let start = index.data[index.index(0, 0, 0)] as usize;
        assert_eq!(&order[start..start + 2], &[1, 2]);
    }

    #[test]
    fn union_levelset_negative_near_particle() {
        let flags = FlagGrid::new([6, 6, 1], TYPE_FLUID);
        let parts = vec![Particle::new([3.5, 3.5, 0.5])];
        let (index, order) = grid_particle_index(&parts, &flags);
        let mut phi = RealGrid::new([6, 6, 1], 9.0);
        union_particle_levelset(&parts, &order, &index, &mut phi, 1.0, None, 0);
        assert!(phi.data[phi.index(3, 3, 0)] < 0.0);
        assert!(phi.data[phi.index(1, 1, 0)] > 0.0);
    }

    #[test]
    fn pic_flip_blend() {
        let vel = MacGrid::new([4, 4, 1], [2.0, 0.0, 0.0]);
        let vel_old = MacGrid::new([4, 4, 1], [1.0, 0.0, 0.0]);
        let parts = vec![Particle::new([2.0, 2.0, 0.5])];
        let mut pv = vec![[0.0; 3]];
        flip_velocity_update(&vel, &vel_old, &parts, &mut pv, 1.0, None, 0);
        assert!((pv[0][0] - 1.0).abs() < 1e-5); // pure FLIP delta
        flip_velocity_update(&vel, &vel_old, &parts, &mut pv, 0.0, None, 0);
        assert!((pv[0][0] - 2.0).abs() < 1e-5); // pure PIC
    }

    #[test]
    fn map_to_grid_averages() {
        let parts = vec![Particle::new([1.5, 1.5, 0.5]), Particle::new([1.5, 1.5, 0.5])];
        let mut target = RealGrid::new([3, 3, 1], 0.0);
        map_parts_to_grid(&mut target, &parts, &[1.0, 3.0]);
        assert!((target.data[target.index(1, 1, 0)] - 2.0).abs() < 1e-5);
    }
}
