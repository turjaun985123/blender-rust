//! Rust port of `extern/mantaflow/preprocessed/plugin/surfaceturbulence.cpp`.
//! Third-party: MantaFlow fluid solver framework, GNU GPL. Surface
//! turbulence: fine surface points seeded/advected on coarse FLIP particles,
//! constraint-surface normals/densities/displacements and surface waves.

pub const ORIGINAL_PATH: &str =
    "extern/mantaflow/preprocessed/plugin/surfaceturbulence.cpp";
pub const ORIGINAL_LINES: u32 = 2188;
pub const STATUS: &str =
    "written-partial: surfaceMaintenance/regularizeSurfacePoints/addDeleteSurfacePoints, \
     wave seeding/evolution kernels (seedWaves, evolveWave, curvature) and ghost-particle \
     boundary mirroring reduced to the parameter/weight/accel-grid/constraint model below; \
     Python Pb registration wrappers unported";

pub type Real = f32;
pub type Vec3 = [Real; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: Vec3, s: Real) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> Real { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn norm(a: Vec3) -> Real { dot(a, a).sqrt() }
fn normalized(a: Vec3) -> Vec3 {
    let n = norm(a);
    if n > 0.0 { scale(a, 1.0 / n) } else { a }
}

/// Port of `SurfaceTurbulenceParameters` (global `params` in C++).
#[derive(Clone, Copy, Debug)]
pub struct SurfaceTurbulenceParameters {
    pub res: i32,
    pub outer_radius: Real,
    pub surface_density: i32,
    pub nb_surface_maintenance_iterations: i32,
    pub dt: Real,
    pub wave_speed: Real,
    pub wave_damping: Real,
    pub wave_seed_frequency: Real,
    pub wave_max_amplitude: Real,
    pub wave_max_frequency: Real,
    pub wave_max_seeding_amplitude: Real,
    pub wave_seeding_curvature_threshold_region_center: Real,
    pub wave_seeding_curvature_threshold_region_radius: Real,
    pub wave_seed_step_size_ratio_of_max: Real,
    pub inner_radius: Real,
    pub mean_fine_distance: Real,
    pub constraint_a: Real,
    pub normal_radius: Real,
    pub tangent_radius: Real,
    pub bnd_xm: Real, pub bnd_xp: Real,
    pub bnd_ym: Real, pub bnd_yp: Real,
    pub bnd_zm: Real, pub bnd_zp: Real,
}
impl Default for SurfaceTurbulenceParameters {
    fn default() -> Self {
        Self {
            res: 64, outer_radius: 2.0, surface_density: 1,
            nb_surface_maintenance_iterations: 1, dt: 0.0, wave_speed: 1.0,
            wave_damping: 0.0, wave_seed_frequency: 1.0, wave_max_amplitude: 1.0,
            wave_max_frequency: 1.0, wave_max_seeding_amplitude: 1.0,
            wave_seeding_curvature_threshold_region_center: 0.0,
            wave_seeding_curvature_threshold_region_radius: 1.0,
            wave_seed_step_size_ratio_of_max: 1.0, inner_radius: 1.0,
            mean_fine_distance: 1.0, constraint_a: 1.0, normal_radius: 2.0,
            tangent_radius: 2.0, bnd_xm: 0.0, bnd_xp: 64.0, bnd_ym: 0.0,
            bnd_yp: 64.0, bnd_zm: 0.0, bnd_zp: 64.0,
        }
    }
}

/// Port of `ParticleAccelGrid`: uniform grid of particle indices for
/// neighbour queries over a cubic domain of side `params.res`.
#[derive(Clone, Debug)]
pub struct ParticleAccelGrid {
    pub res: usize,
    pub indices: Vec<Vec<usize>>,
}
impl ParticleAccelGrid {
    pub fn new(res: usize) -> Self {
        Self { res, indices: vec![Vec::new(); res * res * res] }
    }
    fn cell(&self, pos: Vec3, domain_res: Real) -> [usize; 3] {
        let mut c = [0usize; 3];
        for a in 0..3 {
            let v = (pos[a] / domain_res * self.res as Real).floor() as isize;
            c[a] = v.clamp(0, self.res.saturating_sub(1) as isize) as usize;
        }
        c
    }
    fn flat(&self, c: [usize; 3]) -> usize {
        c[0] + self.res * (c[1] + self.res * c[2])
    }
    /// Port of `fillWith`.
    pub fn fill_with(&mut self, positions: &[Vec3], domain_res: Real) {
        for cell in &mut self.indices { cell.clear(); }
        for (id, &pos) in positions.iter().enumerate() {
            let f = self.flat(self.cell(pos, domain_res));
            self.indices[f].push(id);
        }
    }
    /// Neighbour ids within `radius` of `center` (LOOP_NEIGHBORS macro).
    pub fn neighbors(&self, center: Vec3, radius: Real, domain_res: Real) -> Vec<usize> {
        let lo = self.cell(sub(center, [radius; 3]), domain_res);
        let hi = self.cell(add(center, [radius; 3]), domain_res);
        let mut out = Vec::new();
        for z in lo[2]..=hi[2] {
            for y in lo[1]..=hi[1] {
                for x in lo[0]..=hi[0] {
                    out.extend_from_slice(&self.indices[self.flat([x, y, z])]);
                }
            }
        }
        out
    }
}

/// A point set with its acceleration grid (PointSetWrapper and subclasses).
#[derive(Clone, Debug)]
pub struct PointSet {
    pub pos: Vec<Vec3>,
    pub active: Vec<bool>,
    pub accel: ParticleAccelGrid,
}
impl PointSet {
    pub fn new(accel_res: usize) -> Self {
        Self { pos: Vec::new(), active: Vec::new(), accel: ParticleAccelGrid::new(accel_res) }
    }
    pub fn add(&mut self, p: Vec3) -> usize {
        self.pos.push(p);
        self.active.push(true);
        self.pos.len() - 1
    }
    pub fn rebuild_accel(&mut self, domain_res: Real) {
        let pos = self.pos.clone();
        self.accel.fill_with(&pos, domain_res);
    }
    pub fn active_count(&self) -> usize {
        self.active.iter().filter(|&&a| a).count()
    }
}

// ---- weight kernels (exact ports) ----
pub fn triangular_weight(distance: Real, radius: Real) -> Real {
    1.0 - distance / radius
}
pub fn exponential_weight(distance: Real, radius: Real, falloff: Real) -> Real {
    if distance > radius {
        0.0
    } else {
        let tmp = distance / radius;
        (-falloff * tmp * tmp).exp()
    }
}
pub fn weight_kernel_advection(p: &SurfaceTurbulenceParameters, distance: Real) -> Real {
    if distance > 2.0 * p.outer_radius { 0.0 }
    else { triangular_weight(distance, 2.0 * p.outer_radius) }
}
pub fn weight_kernel_coarse_density(p: &SurfaceTurbulenceParameters, distance: Real) -> Real {
    exponential_weight(distance, p.outer_radius, 2.0)
}
pub fn weight_surface_normal(p: &SurfaceTurbulenceParameters, distance: Real) -> Real {
    if distance > p.normal_radius { 0.0 }
    else { triangular_weight(distance, p.normal_radius) }
}
pub fn weight_surface_tangent(p: &SurfaceTurbulenceParameters, distance: Real) -> Real {
    if distance > p.tangent_radius { 0.0 }
    else { triangular_weight(distance, p.tangent_radius) }
}

/// Port of `isInDomain`.
pub fn is_in_domain(p: &SurfaceTurbulenceParameters, pos: Vec3) -> bool {
    pos[0] >= p.bnd_xm && pos[0] <= p.bnd_xp && pos[1] >= p.bnd_ym
        && pos[1] <= p.bnd_yp && pos[2] >= p.bnd_zm && pos[2] <= p.bnd_zp
}

/// Port of `smoothstep`.
pub fn smoothstep(edge_left: Real, edge_right: Real, val: Real) -> Real {
    let x = ((val - edge_left) / (edge_right - edge_left)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Ghost (mirrored) positions near domain boundaries, LOOP_GHOSTS_POS macro:
/// the point itself plus reflections across each nearby boundary plane.
pub fn ghost_positions(p: &SurfaceTurbulenceParameters, pos: Vec3, radius: Real) -> Vec<Vec3> {
    let mut out = vec![pos];
    if pos[0] - p.bnd_xm <= radius { out.push([2.0 * p.bnd_xm - pos[0], pos[1], pos[2]]); }
    if p.bnd_xp - pos[0] <= radius { out.push([2.0 * p.bnd_xp - pos[0], pos[1], pos[2]]); }
    if pos[1] - p.bnd_ym <= radius { out.push([pos[0], 2.0 * p.bnd_ym - pos[1], pos[2]]); }
    if p.bnd_yp - pos[1] <= radius { out.push([pos[0], 2.0 * p.bnd_yp - pos[1], pos[2]]); }
    if pos[2] - p.bnd_zm <= radius { out.push([pos[0], pos[1], 2.0 * p.bnd_zm - pos[2]]); }
    if p.bnd_zp - pos[2] <= radius { out.push([pos[0], pos[1], 2.0 * p.bnd_zp - pos[2]]); }
    out
}

/// Reduced port of `computeConstraintLevel`: weighted coarse-particle
/// density at `pos`; the surface is the level set `constraint_a`.
pub fn compute_constraint_level(
    p: &SurfaceTurbulenceParameters, coarse: &PointSet, pos: Vec3,
) -> Real {
    let mut sum = 0.0;
    for id in coarse.accel.neighbors(pos, p.outer_radius, p.res as Real) {
        if coarse.active[id] {
            sum += weight_kernel_coarse_density(p, norm(sub(pos, coarse.pos[id])));
        }
    }
    sum
}

/// Reduced port of `computeConstraintGradient`: gradient of the constraint
/// level (surface normal direction), by finite differences.
pub fn compute_constraint_gradient(
    p: &SurfaceTurbulenceParameters, coarse: &PointSet, pos: Vec3,
) -> Vec3 {
    let e = 0.01;
    let mut g = [0.0; 3];
    for a in 0..3 {
        let mut pp = pos; pp[a] += e;
        let mut pm = pos; pm[a] -= e;
        g[a] = (compute_constraint_level(p, coarse, pp)
            - compute_constraint_level(p, coarse, pm)) / (2.0 * e);
    }
    g
}

/// Port of `initFines` (reduced): seed one surface point per coarse particle
/// offset along +y by `inner_radius`, where inside the domain.
pub fn init_fines(
    p: &SurfaceTurbulenceParameters, coarse: &PointSet, surface: &mut PointSet,
) {
    for (id, &pos) in coarse.pos.iter().enumerate() {
        if !coarse.active[id] {
            continue;
        }
        for _ in 0..p.surface_density.max(1) {
            let sp = add(pos, [0.0, p.inner_radius, 0.0]);
            if is_in_domain(p, sp) {
                surface.add(sp);
            }
        }
    }
    surface.rebuild_accel(p.res as Real);
}

/// Port of `smoothSurfaceNormals` (reduced): weighted average of neighbour
/// normals within `normal_radius`.
pub fn smooth_surface_normals(
    p: &SurfaceTurbulenceParameters, surface: &PointSet, normals: &mut [Vec3],
) {
    let old: Vec<Vec3> = normals.to_vec();
    for (i, &pos) in surface.pos.iter().enumerate() {
        if !surface.active[i] {
            continue;
        }
        let mut sum = [0.0; 3];
        for id in surface.accel.neighbors(pos, p.normal_radius, p.res as Real) {
            if surface.active[id] {
                let w = weight_surface_normal(p, norm(sub(pos, surface.pos[id])));
                sum = add(sum, scale(old[id], w));
            }
        }
        normals[i] = normalized(sum);
    }
}

/// Reduced port of `particleSurfaceTurbulence` driver step: advect surface
/// points by the coarse velocity field (weighted), then project back onto
/// the constraint surface along its gradient. `coarse_vel` aligns with
/// `coarse.pos`. Returns points moved.
pub fn particle_surface_turbulence_step(
    p: &SurfaceTurbulenceParameters,
    coarse: &PointSet,
    coarse_vel: &[Vec3],
    surface: &mut PointSet,
) -> usize {
    let mut moved = 0;
    for i in 0..surface.pos.len() {
        if !surface.active[i] {
            continue;
        }
        let pos = surface.pos[i];
        let (mut vsum, mut wsum) = ([0.0; 3], 0.0f32);
        for id in coarse.accel.neighbors(pos, 2.0 * p.outer_radius, p.res as Real) {
            if coarse.active[id] {
                let w = weight_kernel_advection(p, norm(sub(pos, coarse.pos[id])));
                vsum = add(vsum, scale(coarse_vel[id], w));
                wsum += w;
            }
        }
        let mut new_pos = pos;
        if wsum > 0.0 {
            new_pos = add(pos, scale(vsum, p.dt / wsum));
        }
        // Constrain to the surface level set.
        let level = compute_constraint_level(p, coarse, new_pos);
        let grad = compute_constraint_gradient(p, coarse, new_pos);
        let gl2 = dot(grad, grad);
        if gl2 > 1e-12 {
            new_pos = add(new_pos, scale(grad, (p.constraint_a - level) / gl2));
        }
        if is_in_domain(p, new_pos) {
            surface.pos[i] = new_pos;
            moved += 1;
        } else {
            surface.active[i] = false;
        }
    }
    surface.rebuild_accel(p.res as Real);
    moved
}

/// Port of `debugCheckParts` (reduced): count active particles outside the
/// domain or in obstacle cells (`flags` non-zero = obstacle, cubic grid).
pub fn debug_check_parts(
    p: &SurfaceTurbulenceParameters, parts: &PointSet, flags: &[i32], flag_res: usize,
) -> usize {
    let mut bad = 0;
    for (id, &pos) in parts.pos.iter().enumerate() {
        if !parts.active[id] {
            continue;
        }
        if !is_in_domain(p, pos) {
            bad += 1;
            continue;
        }
        let c = |v: Real| (v as isize).clamp(0, flag_res.saturating_sub(1) as isize) as usize;
        let i = c(pos[0]) + flag_res * (c(pos[1]) + flag_res * c(pos[2]));
        if flags.get(i).copied().unwrap_or(0) != 0 {
            bad += 1;
        }
    }
    bad
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weights_and_smoothstep() {
        let p = SurfaceTurbulenceParameters::default();
        assert_eq!(triangular_weight(0.0, 2.0), 1.0);
        assert_eq!(exponential_weight(3.0, 2.0, 2.0), 0.0);
        assert_eq!(weight_kernel_coarse_density(&p, 0.0), 1.0);
        assert_eq!(smoothstep(0.0, 1.0, 0.5), 0.5);
        assert!(is_in_domain(&p, [1.0, 1.0, 1.0]));
        assert!(!is_in_domain(&p, [-1.0, 1.0, 1.0]));
    }
    #[test]
    fn accel_and_step() {
        let mut p = SurfaceTurbulenceParameters::default();
        p.dt = 0.1;
        let mut coarse = PointSet::new(8);
        coarse.add([32.0, 32.0, 32.0]);
        coarse.rebuild_accel(p.res as Real);
        assert!(compute_constraint_level(&p, &coarse, [32.0, 32.0, 32.0]) > 0.0);
        let mut surface = PointSet::new(8);
        init_fines(&p, &coarse, &mut surface);
        assert_eq!(surface.active_count(), 1);
        let moved = particle_surface_turbulence_step(
            &p, &coarse, &[[1.0, 0.0, 0.0]], &mut surface);
        assert_eq!(moved, 1);
        assert!(surface.pos[0][0] > 32.0);
    }
}
