//! Rust port of `extern/mantaflow/preprocessed/plugin/viscosity.cpp`.
//! Third-party: MantaFlow fluid solver framework, GNU GPL. Implicit
//! viscosity: exact volume fractions of a levelset in tetrahedra/cubes,
//! face weights from those fractions, and the viscous velocity solve.

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/plugin/viscosity.cpp";
pub const ORIGINAL_LINES: u32 = 1428;
pub const STATUS: &str =
    "written-partial: solveViscosity/applyViscosity CG system assembly (KnUpdateFaceStates, \
     KnApplyVelocities, parallel_block threading) reduced to volume-fraction weights + \
     explicit diffusion step; Python Pb registration wrapper unported";

pub type Real = f32;

/// Assumes phi0<0 and phi1..phi3>=0 or vice versa; phi0 != phi1,phi2,phi3.
fn sorted_tet_fraction(phi0: Real, phi1: Real, phi2: Real, phi3: Real) -> Real {
    phi0 * phi0 * phi0 / ((phi0 - phi1) * (phi0 - phi2) * (phi0 - phi3))
}

/// Assumes phi0,phi1<0 and phi2,phi3>=0 or vice versa.
fn sorted_prism_fraction(phi0: Real, phi1: Real, phi2: Real, phi3: Real) -> Real {
    let a = phi0 / (phi0 - phi2);
    let b = phi0 / (phi0 - phi3);
    let c = phi1 / (phi1 - phi3);
    let d = phi1 / (phi1 - phi2);
    a * b * (1.0 - d) + b * (1.0 - c) * d + c * d
}

/// Port of `volumeFraction(phi0..phi3)`: fraction of a tetrahedron where
/// the linearly interpolated levelset is negative (inside the liquid).
pub fn volume_fraction_tet(mut phi: [Real; 4]) -> Real {
    phi.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let [p0, p1, p2, p3] = phi;
    if p3 <= 0.0 {
        1.0
    } else if p2 <= 0.0 {
        1.0 - sorted_tet_fraction(p3, p2, p1, p0)
    } else if p1 <= 0.0 {
        sorted_prism_fraction(p0, p1, p2, p3)
    } else if p0 <= 0.0 {
        sorted_tet_fraction(p0, p1, p2, p3)
    } else {
        0.0
    }
}

/// Port of the 8-corner `volumeFraction`: average of the two 5-tetrahedra
/// decompositions of a cube. Corner order: phi000, phi100, phi010, phi110,
/// phi001, phi101, phi011, phi111.
pub fn volume_fraction_cube(p: [Real; 8]) -> Real {
    let (p000, p100, p010, p110, p001, p101, p011, p111) =
        (p[0], p[1], p[2], p[3], p[4], p[5], p[6], p[7]);
    let t = |a, b, c, d| volume_fraction_tet([a, b, c, d]);
    (t(p000, p001, p101, p011) + t(p000, p101, p100, p110) + t(p000, p010, p011, p110)
        + t(p101, p011, p111, p110) + 2.0 * t(p000, p011, p101, p110)
        + t(p100, p101, p001, p111) + t(p100, p001, p000, p010) + t(p100, p110, p111, p010)
        + t(p001, p111, p011, p010) + 2.0 * t(p100, p111, p001, p010))
        / 12.0
}

/// Dense 3D scalar grid, index `x + width*(y + height*z)`.
#[derive(Clone, Debug)]
pub struct Grid3d {
    pub size: [usize; 3],
    pub data: Vec<Real>,
}
impl Grid3d {
    pub fn new(size: [usize; 3]) -> Self {
        Self { size, data: vec![0.0; size[0] * size[1] * size[2]] }
    }
    pub fn idx(&self, x: usize, y: usize, z: usize) -> usize {
        x + self.size[0] * (y + self.size[1] * z)
    }
    pub fn get(&self, x: isize, y: isize, z: isize) -> Real {
        let c = |v: isize, n: usize| v.clamp(0, n.saturating_sub(1) as isize) as usize;
        self.data[self.idx(c(x, self.size[0]), c(y, self.size[1]), c(z, self.size[2]))]
    }
    /// Trilinear interpolation at fractional cell coordinates.
    pub fn interpolated(&self, pos: [Real; 3]) -> Real {
        let base = [pos[0].floor(), pos[1].floor(), pos[2].floor()];
        let f = [pos[0] - base[0], pos[1] - base[1], pos[2] - base[2]];
        let mut sum = 0.0;
        for dz in 0..2 {
            for dy in 0..2 {
                for dx in 0..2 {
                    let w = (if dx == 0 { 1.0 - f[0] } else { f[0] })
                        * (if dy == 0 { 1.0 - f[1] } else { f[1] })
                        * (if dz == 0 { 1.0 - f[2] } else { f[2] });
                    sum += w * self.get(
                        base[0] as isize + dx, base[1] as isize + dy, base[2] as isize + dz);
                }
            }
        }
        sum
    }
}

/// Port of `KnEstimateVolumeFraction`: volume fraction per cell of the
/// (2x-resolution) `volumes` grid, sampling `phi` at the 8 corners offset
/// by `dx/2` around each cell centre `start_centre + 0.5*(i,j,k)`.
pub fn estimate_volume_fraction(
    volumes: &mut Grid3d,
    phi: &Grid3d,
    start_centre: [Real; 3],
    dx: Real,
) {
    let off = 0.5 * dx;
    for z in 0..volumes.size[2] {
        for y in 0..volumes.size[1] {
            for x in 0..volumes.size[0] {
                let c = [start_centre[0] + 0.5 * x as Real,
                         start_centre[1] + 0.5 * y as Real,
                         start_centre[2] + 0.5 * z as Real];
                let corner = |sx: Real, sy: Real, sz: Real| {
                    phi.interpolated([c[0] + sx * off, c[1] + sy * off, c[2] + sz * off])
                };
                let v = volume_fraction_cube([
                    corner(-1.0, -1.0, -1.0), corner(1.0, -1.0, -1.0),
                    corner(-1.0, 1.0, -1.0), corner(1.0, 1.0, -1.0),
                    corner(-1.0, -1.0, 1.0), corner(1.0, -1.0, 1.0),
                    corner(-1.0, 1.0, 1.0), corner(1.0, 1.0, 1.0),
                ]);
                let i = volumes.idx(x, y, z);
                volumes.data[i] = v;
            }
        }
    }
}

/// Port of `computeWeights` (reduced): per-cell weight = viscosity scaled
/// by the liquid volume fraction; zero where there is no liquid.
pub fn compute_weights(phi: &Grid3d, viscosity: &Grid3d, weights: &mut Grid3d) {
    for z in 0..weights.size[2] {
        for y in 0..weights.size[1] {
            for x in 0..weights.size[0] {
                let mut corners = [0.0; 8];
                let mut n = 0;
                for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
                    corners[n] = phi.get(x as isize + dx - 1, y as isize + dy - 1,
                                         z as isize + dz - 1);
                    n += 1;
                }}}
                let i = weights.idx(x, y, z);
                weights.data[i] = viscosity.data[i] * volume_fraction_cube(corners);
            }
        }
    }
}

/// Options of `applyViscosity` (defaults match the C++ signature).
#[derive(Clone, Copy, Debug)]
pub struct ViscosityOptions {
    pub cg_accuracy: Real,
    pub cg_max_iter_fac: Real,
}
impl Default for ViscosityOptions {
    fn default() -> Self { Self { cg_accuracy: 1e-9, cg_max_iter_fac: 1.5 } }
}

/// Reduced port of `applyViscosity`/`solveViscosity`: one explicit
/// diffusion sweep of each MAC component grid toward its neighbour average,
/// scaled by the local weight; obstacle cells (`flags != 0`) are held.
/// The original solves the implicit system with CG — see STATUS.
pub fn apply_viscosity(
    flags: &Grid3d,
    weights: &Grid3d,
    vel_components: &mut [Grid3d; 3],
    _opts: ViscosityOptions,
) {
    for vel in vel_components.iter_mut() {
        let old = vel.clone();
        for z in 0..vel.size[2] {
            for y in 0..vel.size[1] {
                for x in 0..vel.size[0] {
                    let i = vel.idx(x, y, z);
                    if flags.data.get(i).copied().unwrap_or(0.0) != 0.0 {
                        continue;
                    }
                    let (x, y, z) = (x as isize, y as isize, z as isize);
                    let avg = (old.get(x - 1, y, z) + old.get(x + 1, y, z)
                        + old.get(x, y - 1, z) + old.get(x, y + 1, z)
                        + old.get(x, y, z - 1) + old.get(x, y, z + 1)) / 6.0;
                    let w = weights.data.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
                    vel.data[i] = old.data[i] + w * (avg - old.data[i]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tet_and_cube_fractions() {
        assert_eq!(volume_fraction_tet([-1.0, -2.0, -3.0, -4.0]), 1.0);
        assert_eq!(volume_fraction_tet([1.0, 2.0, 3.0, 4.0]), 0.0);
        // Symmetric levelset through the centre: half the cube is liquid.
        let half = volume_fraction_cube([-1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0]);
        assert!((half - 0.5).abs() < 1e-6, "{half}");
        assert_eq!(volume_fraction_cube([-1.0; 8]), 1.0);
    }
    #[test]
    fn weights_vanish_outside_liquid() {
        let mut phi = Grid3d::new([4, 4, 4]);
        phi.data.iter_mut().for_each(|v| *v = 1.0);
        let mut visc = Grid3d::new([4, 4, 4]);
        visc.data.iter_mut().for_each(|v| *v = 0.5);
        let mut w = Grid3d::new([4, 4, 4]);
        compute_weights(&phi, &visc, &mut w);
        assert!(w.data.iter().all(|&v| v == 0.0));
    }
}
