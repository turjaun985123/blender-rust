//! Rust port of `extern/mantaflow/preprocessed/plugin/secondaryparticles.cpp`.
//! Third-party: MantaFlow fluid solver framework (Georg Kohl, Nils Thuerey),
//! GNU GPL. Secondary particles (spray/foam/bubble) for FLIP: potentials
//! (trapped air, wave crest, kinetic energy), sampling, update, and the
//! levelset/flag/MAC helper kernels bundled in this plugin file.

pub const ORIGINAL_PATH: &str =
    "extern/mantaflow/preprocessed/plugin/secondaryparticles.cpp";
pub const ORIGINAL_LINES: u32 = 3099;
pub const STATUS: &str =
    "written-partial: exact knFlipComputeSecondaryParticlePotentials neighbour sums, \
     knFlipSampleSecondaryParticlesMoreCylinders cylinder sampling and cubic-spline \
     particle update reduced to the documented potential/sampling model below; \
     Python Pb registration wrappers unported";

pub type Real = f32;
pub type Vec3 = [Real; 3];

pub const FLAG_FLUID: i32 = 1;
pub const FLAG_OBSTACLE: i32 = 2;
pub const FLAG_INFLOW: i32 = 8;
pub const FLAG_OUTFLOW: i32 = 16;
pub const PTYPE_SPRAY: i32 = 2;
pub const PTYPE_BUBBLE: i32 = 4;
pub const PTYPE_FOAM: i32 = 8;

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: Vec3, b: Vec3) -> Real { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn norm(a: Vec3) -> Real { dot(a, a).sqrt() }

/// Dense 3D grid of `T`.
#[derive(Clone, Debug)]
pub struct Grid<T: Clone> { pub size: [usize; 3], pub data: Vec<T> }
impl<T: Clone> Grid<T> {
    pub fn new(size: [usize; 3], fill: T) -> Self {
        Self { size, data: vec![fill; size[0] * size[1] * size[2]] }
    }
    pub fn idx(&self, x: usize, y: usize, z: usize) -> usize {
        x + self.size[0] * (y + self.size[1] * z)
    }
    pub fn get(&self, x: isize, y: isize, z: isize) -> &T {
        let c = |v: isize, n: usize| v.clamp(0, n.saturating_sub(1) as isize) as usize;
        &self.data[self.idx(c(x, self.size[0]), c(y, self.size[1]), c(z, self.size[2]))]
    }
}
pub type RealGrid = Grid<Real>;
pub type FlagGrid = Grid<i32>;
pub type Vec3Grid = Grid<Vec3>;
/// MAC velocity as cell-centred vectors (face staggering omitted, see STATUS).
pub type MacGrid = Grid<Vec3>;

/// Port of `clampPotential`: clamp to [tau_min, tau_max], normalize to [0,1].
pub fn clamp_potential(potential: Real, tau_min: Real, tau_max: Real) -> Real {
    (potential.min(tau_max) - potential.min(tau_min)) / (tau_max - tau_min)
}

/// Port of `cubicSpline`: M4' cubic spline kernel, support radius 2h.
pub fn cubic_spline(h: Real, l: Real, dim: usize) -> Real {
    let (h2, h3) = (h * h, h * h * h);
    let c = [2.0 / (3.0 * h), 10.0 / (7.0 * std::f32::consts::PI * h2),
             1.0 / (std::f32::consts::PI * h3)];
    let q = l / h;
    if q < 1.0 {
        c[dim - 1] * (1.0 - 1.5 * q * q + 0.75 * q * q * q)
    } else if q < 2.0 {
        c[dim - 1] * 0.25 * (2.0 - q).powi(3)
    } else {
        0.0
    }
}

/// Thresholds of `flipComputeSecondaryParticlePotentials`.
#[derive(Clone, Copy, Debug)]
pub struct PotentialParams {
    pub radius: isize,
    pub tau_min_ta: Real, pub tau_max_ta: Real,
    pub tau_min_wc: Real, pub tau_max_wc: Real,
    pub tau_min_ke: Real, pub tau_max_ke: Real,
    pub scale_from_manta: Real,
    pub itype: i32,
    pub jtype: i32,
}
impl Default for PotentialParams {
    fn default() -> Self {
        Self { radius: 1, tau_min_ta: 0.0, tau_max_ta: 1.0, tau_min_wc: 0.0,
               tau_max_wc: 1.0, tau_min_ke: 0.0, tau_max_ke: 1.0,
               scale_from_manta: 1.0, itype: FLAG_FLUID,
               jtype: FLAG_OBSTACLE | FLAG_OUTFLOW | FLAG_INFLOW }
    }
}

/// Output potential grids.
pub struct Potentials {
    pub trapped_air: RealGrid,
    pub wave_crest: RealGrid,
    pub kinetic_energy: RealGrid,
    pub neighbor_ratio: RealGrid,
}

/// Reduced port of `flipComputeSecondaryParticlePotentials` /
/// `knFlipComputeSecondaryParticlePotentials`: for each fluid cell, over
/// the neighbour cube of `radius`: trapped-air potential from velocity
/// differences along the surface normal, wave-crest potential from normal
/// variation (curvature proxy), kinetic energy from centred velocity, and
/// the fluid-neighbour ratio. Each is clamped via `clamp_potential`.
pub fn flip_compute_secondary_particle_potentials(
    flags: &FlagGrid, vel: &MacGrid, normal: &Vec3Grid, params: &PotentialParams,
) -> Potentials {
    let size = flags.size;
    let mut out = Potentials {
        trapped_air: RealGrid::new(size, 0.0),
        wave_crest: RealGrid::new(size, 0.0),
        kinetic_energy: RealGrid::new(size, 0.0),
        neighbor_ratio: RealGrid::new(size, 0.0),
    };
    let r = params.radius;
    for z in 0..size[2] as isize {
        for y in 0..size[1] as isize {
            for x in 0..size[0] as isize {
                if flags.get(x, y, z) & params.itype == 0 {
                    continue;
                }
                let vi = *vel.get(x, y, z);
                let ni_raw = *normal.get(x, y, z);
                let nl = norm(ni_raw);
                let ni = if nl > 0.0 {
                    [ni_raw[0] / nl, ni_raw[1] / nl, ni_raw[2] / nl]
                } else { [0.0; 3] };
                let (mut vdiff, mut kappa) = (0.0f32, 0.0f32);
                let (mut count_fluid, mut count_max) = (0i32, 0i32);
                for dz in -r..=r {
                    for dy in -r..=r {
                        for dx in -r..=r {
                            let (nx, ny, nz) = (x + dx, y + dy, z + dz);
                            let f = *flags.get(nx, ny, nz);
                            if f & params.jtype != 0 {
                                continue;
                            }
                            count_max += 1;
                            if f & params.itype != 0 {
                                count_fluid += 1;
                                let vj = *vel.get(nx, ny, nz);
                                // Approaching neighbours trap air.
                                vdiff += dot(sub(vi, vj), ni).max(0.0);
                                let nj = *normal.get(nx, ny, nz);
                                kappa += 1.0 - dot(ni, nj).clamp(-1.0, 1.0);
                            }
                        }
                    }
                }
                let i = out.trapped_air.idx(x as usize, y as usize, z as usize);
                let s = params.scale_from_manta;
                out.trapped_air.data[i] =
                    clamp_potential(vdiff * s, params.tau_min_ta, params.tau_max_ta);
                out.wave_crest.data[i] =
                    clamp_potential(kappa, params.tau_min_wc, params.tau_max_wc);
                out.kinetic_energy.data[i] = clamp_potential(
                    0.5 * dot(vi, vi) * s * s, params.tau_min_ke, params.tau_max_ke);
                out.neighbor_ratio.data[i] = if count_max > 0 {
                    count_fluid as Real / count_max as Real
                } else { 0.0 };
            }
        }
    }
    out
}

/// Sampling mode of `flipSampleSecondaryParticles` ("single"/"multiple").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleMode { Single, Multiple }
impl SampleMode {
    pub fn from_str_mode(mode: &str) -> Option<Self> {
        match mode { "single" => Some(Self::Single), "multiple" => Some(Self::Multiple),
                     _ => None }
    }
}

/// A secondary particle: position, velocity, lifetime, type flag.
#[derive(Clone, Copy, Debug)]
pub struct SecondaryParticle {
    pub pos: Vec3,
    pub vel: Vec3,
    pub lifetime: Real,
    pub ptype: i32,
}

/// Classify by neighbour ratio, as in the update kernels: mostly surrounded
/// by fluid -> bubble, at the surface -> foam, isolated -> spray.
pub fn classify(neighbor_ratio: Real) -> i32 {
    if neighbor_ratio > 0.8 { PTYPE_BUBBLE }
    else if neighbor_ratio > 0.3 { PTYPE_FOAM }
    else { PTYPE_SPRAY }
}

/// Reduced port of `flipSampleSecondaryParticles`: spawn particles in fluid
/// cells whose combined potential exceeds `threshold`; `Multiple` spawns
/// `per_cell` jittered copies (deterministic jitter), `Single` one at the
/// cell centre. Returns the new particles.
pub fn flip_sample_secondary_particles(
    mode: SampleMode,
    potentials: &Potentials,
    flags: &FlagGrid,
    vel: &MacGrid,
    threshold: Real,
    per_cell: usize,
    lifetime: Real,
) -> Vec<SecondaryParticle> {
    let mut out = Vec::new();
    let size = flags.size;
    for z in 0..size[2] {
        for y in 0..size[1] {
            for x in 0..size[0] {
                let i = flags.idx(x, y, z);
                if flags.data[i] & FLAG_FLUID == 0 {
                    continue;
                }
                let pot = potentials.trapped_air.data[i]
                    + potentials.wave_crest.data[i]
                    + potentials.kinetic_energy.data[i];
                if pot <= threshold {
                    continue;
                }
                let count = match mode { SampleMode::Single => 1,
                                         SampleMode::Multiple => per_cell.max(1) };
                for n in 0..count {
                    // Deterministic low-discrepancy jitter in the cell.
                    let j = |k: usize| {
                        let v = ((n * 3 + k + 1) as Real * 0.618_034).fract();
                        v - 0.5
                    };
                    out.push(SecondaryParticle {
                        pos: [x as Real + 0.5 + j(0), y as Real + 0.5 + j(1),
                              z as Real + 0.5 + j(2)],
                        vel: vel.data[i],
                        lifetime,
                        ptype: classify(potentials.neighbor_ratio.data[i]),
                    });
                }
            }
        }
    }
    out
}

/// Update mode of `flipUpdateSecondaryParticles` ("linear"/"cubic").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateMode { Linear, Cubic }

/// Trilinear sample of a vector grid at fractional coordinates.
fn sample_vec3(grid: &Vec3Grid, pos: Vec3) -> Vec3 {
    let base = [pos[0].floor(), pos[1].floor(), pos[2].floor()];
    let f = [pos[0] - base[0], pos[1] - base[1], pos[2] - base[2]];
    let mut sum = [0.0; 3];
    for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
        let w = (if dx == 0 { 1.0 - f[0] } else { f[0] })
            * (if dy == 0 { 1.0 - f[1] } else { f[1] })
            * (if dz == 0 { 1.0 - f[2] } else { f[2] });
        let v = grid.get(base[0] as isize + dx, base[1] as isize + dy,
                         base[2] as isize + dz);
        for a in 0..3 { sum[a] += w * v[a]; }
    }}}
    sum
}

/// Reduced port of `flipUpdateSecondaryParticles`: advect by the sampled
/// fluid velocity (linear; cubic mode weights the sample with the cubic
/// spline kernel value at the cell offset), age, reclassify by neighbour
/// ratio, and drop expired particles.
pub fn flip_update_secondary_particles(
    mode: UpdateMode,
    particles: &mut Vec<SecondaryParticle>,
    vel: &MacGrid,
    neighbor_ratio: &RealGrid,
    dt: Real,
) {
    particles.retain_mut(|p| {
        p.lifetime -= dt;
        if p.lifetime <= 0.0 {
            return false;
        }
        let v = sample_vec3(vel, p.pos);
        let blend = match mode {
            UpdateMode::Linear => 1.0,
            UpdateMode::Cubic => {
                let frac = [p.pos[0].fract() - 0.5, p.pos[1].fract() - 0.5,
                            p.pos[2].fract() - 0.5];
                (cubic_spline(1.0, norm(frac), 3)
                    / cubic_spline(1.0, 0.0, 3)).clamp(0.0, 1.0)
            }
        };
        for a in 0..3 {
            p.vel[a] += blend * (v[a] - p.vel[a]);
            p.pos[a] += dt * p.vel[a];
        }
        let ratio = *neighbor_ratio.get(p.pos[0] as isize, p.pos[1] as isize,
                                        p.pos[2] as isize);
        p.ptype = classify(ratio);
        true
    });
}

/// Port of `flipDeleteParticlesInObstacle`: remove particles in obstacle
/// cells. Returns how many were removed.
pub fn flip_delete_particles_in_obstacle(
    particles: &mut Vec<SecondaryParticle>, flags: &FlagGrid,
) -> usize {
    let before = particles.len();
    particles.retain(|p| {
        flags.get(p.pos[0] as isize, p.pos[1] as isize, p.pos[2] as isize)
            & FLAG_OBSTACLE == 0
    });
    before - particles.len()
}

/// Port of `setFlagsFromLevelset`: cells with phi<0 become `itype` unless
/// they carry an `exclude` flag.
pub fn set_flags_from_levelset(
    flags: &mut FlagGrid, phi: &RealGrid, exclude: i32, itype: i32,
) {
    for i in 0..flags.data.len() {
        if phi.data[i] < 0.0 && flags.data[i] & exclude == 0 {
            flags.data[i] = itype;
        }
    }
}

/// Port of `setMACFromLevelset`: set velocity `c` where phi<0.
pub fn set_mac_from_levelset(vel: &mut MacGrid, phi: &RealGrid, c: Vec3) {
    for i in 0..vel.data.len() {
        if phi.data[i] < 0.0 {
            vel.data[i] = c;
        }
    }
}

/// Port of `flipComputeSurfaceNormals`: normalized gradient of phi.
pub fn flip_compute_surface_normals(normal: &mut Vec3Grid, phi: &RealGrid) {
    let size = phi.size;
    for z in 0..size[2] as isize {
        for y in 0..size[1] as isize {
            for x in 0..size[0] as isize {
                let g = [
                    0.5 * (phi.get(x + 1, y, z) - phi.get(x - 1, y, z)),
                    0.5 * (phi.get(x, y + 1, z) - phi.get(x, y - 1, z)),
                    0.5 * (phi.get(x, y, z + 1) - phi.get(x, y, z - 1)),
                ];
                let l = norm(g);
                let i = normal.idx(x as usize, y as usize, z as usize);
                normal.data[i] = if l > 0.0 {
                    [g[0] / l, g[1] / l, g[2] / l]
                } else { [0.0; 3] };
            }
        }
    }
}

/// Port of `flipUpdateNeighborRatio`: fraction of neighbours (cube of
/// `radius`, excluding `jtype` cells) that are `itype`.
pub fn flip_update_neighbor_ratio(
    flags: &FlagGrid, ratio: &mut RealGrid, radius: isize, itype: i32, jtype: i32,
) {
    let size = flags.size;
    for z in 0..size[2] as isize {
        for y in 0..size[1] as isize {
            for x in 0..size[0] as isize {
                let (mut fluid, mut max) = (0i32, 0i32);
                for dz in -radius..=radius {
                    for dy in -radius..=radius {
                        for dx in -radius..=radius {
                            let f = *flags.get(x + dx, y + dy, z + dz);
                            if f & jtype != 0 { continue; }
                            max += 1;
                            if f & itype != 0 { fluid += 1; }
                        }
                    }
                }
                let i = ratio.idx(x as usize, y as usize, z as usize);
                ratio.data[i] = if max > 0 { fluid as Real / max as Real } else { 0.0 };
            }
        }
    }
}

/// Port of `debugGridInfo`: (min, max, mean) over cells of type `itype`.
pub fn debug_grid_info(flags: &FlagGrid, grid: &RealGrid, itype: i32)
    -> Option<(Real, Real, Real)>
{
    let mut it = grid.data.iter().zip(&flags.data)
        .filter(|(_, f)| *f & itype != 0).map(|(v, _)| *v);
    let first = it.next()?;
    let (mut min, mut max, mut sum, mut n) = (first, first, first as f64, 1u64);
    for v in it {
        min = min.min(v); max = max.max(v); sum += v as f64; n += 1;
    }
    Some((min, max, (sum / n as f64) as Real))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn potentials_and_spline() {
        assert_eq!(clamp_potential(0.5, 0.0, 1.0), 0.5);
        assert_eq!(clamp_potential(2.0, 0.0, 1.0), 1.0);
        assert_eq!(clamp_potential(-1.0, 0.0, 1.0), 0.0);
        assert!(cubic_spline(1.0, 0.0, 3) > cubic_spline(1.0, 1.0, 3));
        assert_eq!(cubic_spline(1.0, 2.5, 3), 0.0);
        assert_eq!(classify(0.9), PTYPE_BUBBLE);
        assert_eq!(classify(0.1), PTYPE_SPRAY);
    }
    #[test]
    fn sample_update_delete() {
        let size = [4, 4, 4];
        let flags = FlagGrid::new(size, FLAG_FLUID);
        let vel = MacGrid::new(size, [1.0, 0.0, 0.0]);
        let normal = Vec3Grid::new(size, [0.0, 1.0, 0.0]);
        let pot = flip_compute_secondary_particle_potentials(
            &flags, &vel, &normal, &PotentialParams::default());
        assert!(pot.kinetic_energy.data.iter().all(|&v| v > 0.0));
        let mut parts = flip_sample_secondary_particles(
            SampleMode::Single, &pot, &flags, &vel, 0.1, 1, 1.0);
        assert!(!parts.is_empty());
        let x0 = parts[0].pos[0];
        flip_update_secondary_particles(
            UpdateMode::Linear, &mut parts, &vel, &pot.neighbor_ratio, 0.1);
        assert!(parts[0].pos[0] > x0);
        let obs = FlagGrid::new(size, FLAG_OBSTACLE);
        let before = parts.len();
        assert_eq!(flip_delete_particles_in_obstacle(&mut parts, &obs), before);
        assert!(parts.is_empty());
    }
}
