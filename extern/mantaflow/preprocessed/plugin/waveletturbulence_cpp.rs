//! Rust port of `extern/mantaflow/preprocessed/plugin/waveletturbulence.cpp`.
//! Third-party: MantaFlow fluid solver framework, GNU GPL. Wavelet
//! turbulence helpers: grid interpolation/resampling, noise application,
//! energy/vorticity/strain-rate computation, flag extrapolation, curl.

pub const ORIGINAL_PATH: &str =
    "extern/mantaflow/preprocessed/plugin/waveletturbulence.cpp";
pub const ORIGINAL_LINES: u32 = 1292;
pub const STATUS: &str =
    "written-partial: WaveletNoiseField evaluation (applyNoiseVec3 octave sum, uv/weight \
     resampling) reduced to a caller-supplied noise sampler; MAC face staggering treated \
     as cell-centred; Python Pb registration wrappers unported";

pub type Real = f32;
pub type Vec3 = [Real; 3];
pub const FLAG_FLUID: i32 = 1;
pub const FLAG_OBSTACLE: i32 = 2;

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn add(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: Vec3, s: Real) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: Vec3, b: Vec3) -> Real { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }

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
pub type MacGrid = Grid<Vec3>;

impl RealGrid {
    /// Trilinear sample (orderSpace=1) at fractional coordinates.
    pub fn interpolated(&self, pos: Vec3) -> Real {
        let base = [pos[0].floor(), pos[1].floor(), pos[2].floor()];
        let f = [pos[0] - base[0], pos[1] - base[1], pos[2] - base[2]];
        let mut sum = 0.0;
        for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
            let w = (if dx == 0 { 1.0 - f[0] } else { f[0] })
                * (if dy == 0 { 1.0 - f[1] } else { f[1] })
                * (if dz == 0 { 1.0 - f[2] } else { f[2] });
            sum += w * self.get(base[0] as isize + dx, base[1] as isize + dy,
                                base[2] as isize + dz);
        }}}
        sum
    }
}
impl Vec3Grid {
    pub fn interpolated(&self, pos: Vec3) -> Vec3 {
        let base = [pos[0].floor(), pos[1].floor(), pos[2].floor()];
        let f = [pos[0] - base[0], pos[1] - base[1], pos[2] - base[2]];
        let mut sum = [0.0; 3];
        for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
            let w = (if dx == 0 { 1.0 - f[0] } else { f[0] })
                * (if dy == 0 { 1.0 - f[1] } else { f[1] })
                * (if dz == 0 { 1.0 - f[2] } else { f[2] });
            let v = self.get(base[0] as isize + dx, base[1] as isize + dy,
                             base[2] as isize + dz);
            for a in 0..3 { sum[a] += w * v[a]; }
        }}}
        sum
    }
}

/// Port of `calcGridSizeFactorMod` (size ratio helper).
pub fn calc_grid_size_factor(source: [usize; 3], target: [usize; 3]) -> Vec3 {
    [source[0] as Real / target[0].max(1) as Real,
     source[1] as Real / target[1].max(1) as Real,
     source[2] as Real / target[2].max(1) as Real]
}

/// Options of the interpolate* functions (defaults match C++ signatures).
#[derive(Clone, Copy, Debug)]
pub struct InterpolateOptions {
    pub scale: Vec3,
    pub offset: Vec3,
    pub order_space: i32,
}
impl Default for InterpolateOptions {
    fn default() -> Self {
        Self { scale: [1.0; 3], offset: [0.0; 3], order_space: 1 }
    }
}

/// Port of `interpolateGrid`: target(x) = source(offset + x*scale * ratio),
/// where ratio maps target size onto source size.
pub fn interpolate_grid(target: &mut RealGrid, source: &RealGrid, opts: InterpolateOptions) {
    let ratio = calc_grid_size_factor(source.size, target.size);
    for z in 0..target.size[2] {
        for y in 0..target.size[1] {
            for x in 0..target.size[0] {
                let pos = [opts.offset[0] + x as Real * opts.scale[0] * ratio[0],
                           opts.offset[1] + y as Real * opts.scale[1] * ratio[1],
                           opts.offset[2] + z as Real * opts.scale[2] * ratio[2]];
                let i = target.idx(x, y, z);
                target.data[i] = source.interpolated(pos);
            }
        }
    }
}

/// Port of `interpolateGridVec3`.
pub fn interpolate_grid_vec3(target: &mut Vec3Grid, source: &Vec3Grid, opts: InterpolateOptions) {
    let ratio = calc_grid_size_factor(source.size, target.size);
    for z in 0..target.size[2] {
        for y in 0..target.size[1] {
            for x in 0..target.size[0] {
                let pos = [opts.offset[0] + x as Real * opts.scale[0] * ratio[0],
                           opts.offset[1] + y as Real * opts.scale[1] * ratio[1],
                           opts.offset[2] + z as Real * opts.scale[2] * ratio[2]];
                let i = target.idx(x, y, z);
                target.data[i] = source.interpolated(pos);
            }
        }
    }
}

/// Port of `interpolateMACGrid` / `KnInterpolateMACGrid` (cell-centred).
pub fn interpolate_mac_grid(target: &mut MacGrid, source: &MacGrid, opts: InterpolateOptions) {
    interpolate_grid_vec3(target, source, opts)
}

/// Noise sampler standing in for WaveletNoiseField::evaluate.
pub trait NoiseField {
    fn evaluate_vec3(&self, pos: Vec3) -> Vec3;
    fn evaluate_real(&self, pos: Vec3) -> Real {
        self.evaluate_vec3(pos)[0]
    }
}

/// Port of `applySimpleNoiseVec3`: add scale*noise (times optional weight)
/// to fluid cells.
pub fn apply_simple_noise_vec3<N: NoiseField>(
    flags: &FlagGrid, target: &mut Vec3Grid, noise: &N, scale_: Real,
    weight: Option<&RealGrid>,
) {
    for z in 0..target.size[2] {
        for y in 0..target.size[1] {
            for x in 0..target.size[0] {
                let i = target.idx(x, y, z);
                if flags.data[i] & FLAG_FLUID == 0 {
                    continue;
                }
                let w = weight.map_or(1.0, |g| g.data[i]);
                let n = noise.evaluate_vec3([x as Real, y as Real, z as Real]);
                target.data[i] = add(target.data[i], scale(n, scale_ * w));
            }
        }
    }
}

/// Port of `applySimpleNoiseReal`.
pub fn apply_simple_noise_real<N: NoiseField>(
    flags: &FlagGrid, target: &mut RealGrid, noise: &N, scale_: Real,
    weight: Option<&RealGrid>,
) {
    for z in 0..target.size[2] {
        for y in 0..target.size[1] {
            for x in 0..target.size[0] {
                let i = target.idx(x, y, z);
                if flags.data[i] & FLAG_FLUID == 0 {
                    continue;
                }
                let w = weight.map_or(1.0, |g| g.data[i]);
                target.data[i] += scale_ * w
                    * noise.evaluate_real([x as Real, y as Real, z as Real]);
            }
        }
    }
}

/// Port of `applyNoiseVec3` (reduced): like the simple variant but samples
/// noise at `scale_spatial * pos` (or at uv coordinates when given).
pub fn apply_noise_vec3<N: NoiseField>(
    flags: &FlagGrid, target: &mut Vec3Grid, noise: &N, scale_: Real,
    scale_spatial: Real, weight: Option<&RealGrid>, uv: Option<&Vec3Grid>,
) {
    for z in 0..target.size[2] {
        for y in 0..target.size[1] {
            for x in 0..target.size[0] {
                let i = target.idx(x, y, z);
                if flags.data[i] & FLAG_FLUID == 0 {
                    continue;
                }
                let pos = match uv {
                    Some(uv) => uv.data[i],
                    None => scale([x as Real, y as Real, z as Real], scale_spatial),
                };
                let w = weight.map_or(1.0, |g| g.data[i]);
                target.data[i] =
                    add(target.data[i], scale(noise.evaluate_vec3(pos), scale_ * w));
            }
        }
    }
}

/// Port of `computeEnergy` / `KnApplyComputeEnergy`: 0.5*|v|^2 in fluid.
pub fn compute_energy(flags: &FlagGrid, vel: &MacGrid, energy: &mut RealGrid) {
    for i in 0..energy.data.len() {
        energy.data[i] = if flags.data[i] & FLAG_FLUID != 0 {
            0.5 * dot(vel.data[i], vel.data[i])
        } else {
            0.0
        };
    }
}

/// Port of `computeWaveletCoeffs` (reduced): one Haar wavelet decomposition
/// level in place along each axis (averages in the first half, details in
/// the second), the building block of the original multi-level transform.
pub fn compute_wavelet_coeffs(input: &mut RealGrid) {
    for axis in 0..3 {
        let n = input.size[axis];
        if n < 2 {
            continue;
        }
        let old = input.data.clone();
        let half = n / 2;
        for z in 0..input.size[2] {
            for y in 0..input.size[1] {
                for x in 0..input.size[0] {
                    let coord = [x, y, z][axis];
                    if coord >= half * 2 {
                        continue;
                    }
                    let mut c0 = [x, y, z];
                    let mut c1 = [x, y, z];
                    if coord < half {
                        c0[axis] = 2 * coord;
                        c1[axis] = 2 * coord + 1;
                    } else {
                        c0[axis] = 2 * (coord - half);
                        c1[axis] = 2 * (coord - half) + 1;
                    }
                    let a = old[input.idx(c0[0], c0[1], c0[2])];
                    let b = old[input.idx(c1[0], c1[1], c1[2])];
                    let i = input.idx(x, y, z);
                    input.data[i] = if coord < half {
                        0.5 * (a + b)
                    } else {
                        0.5 * (a - b)
                    };
                }
            }
        }
    }
}

/// Velocity gradient component dv[comp]/d(axis) at a cell (central diff).
fn grad(vel: &MacGrid, x: isize, y: isize, z: isize, comp: usize, axis: usize) -> Real {
    let d = |s: isize| {
        let (mut a, mut b) = ([x, y, z], [x, y, z]);
        a[axis] += s;
        b[axis] -= s;
        (vel.get(a[0], a[1], a[2])[comp] - vel.get(b[0], b[1], b[2])[comp]) / (2.0 * s as Real)
    };
    d(1)
}

/// Port of `computeVorticity`: curl of velocity, optional magnitude grid.
pub fn compute_vorticity(
    vel: &MacGrid, vorticity: &mut Vec3Grid, norm: Option<&mut RealGrid>,
) {
    let size = vel.size;
    let mut norm = norm;
    for z in 0..size[2] as isize {
        for y in 0..size[1] as isize {
            for x in 0..size[0] as isize {
                let w = [
                    grad(vel, x, y, z, 2, 1) - grad(vel, x, y, z, 1, 2),
                    grad(vel, x, y, z, 0, 2) - grad(vel, x, y, z, 2, 0),
                    grad(vel, x, y, z, 1, 0) - grad(vel, x, y, z, 0, 1),
                ];
                let i = vorticity.idx(x as usize, y as usize, z as usize);
                vorticity.data[i] = w;
                if let Some(n) = norm.as_deref_mut() {
                    n.data[i] = dot(w, w).sqrt();
                }
            }
        }
    }
}

/// Port of `computeStrainRateMag` / `KnComputeStrainRateMag`:
/// Frobenius norm of the symmetric velocity-gradient tensor.
pub fn compute_strain_rate_mag(vel: &MacGrid, mag: &mut RealGrid) {
    let size = vel.size;
    for z in 0..size[2] as isize {
        for y in 0..size[1] as isize {
            for x in 0..size[0] as isize {
                let mut sum = 0.0;
                for a in 0..3 {
                    for b in 0..3 {
                        let s = 0.5 * (grad(vel, x, y, z, a, b) + grad(vel, x, y, z, b, a));
                        sum += s * s;
                    }
                }
                let i = mag.idx(x as usize, y as usize, z as usize);
                mag.data[i] = sum.sqrt();
            }
        }
    }
}

/// Port of `extrapolateSimpleFlags` / helper: iteratively fill `flag_to`
/// cells within `distance` layers from `flag_from` neighbours (average).
pub fn extrapolate_simple_flags(
    flags: &FlagGrid, val: &mut RealGrid, distance: usize, flag_from: i32, flag_to: i32,
) {
    let size = flags.size;
    let mut known: Vec<bool> = flags.data.iter().map(|f| f & flag_from != 0).collect();
    for _ in 0..distance {
        let old = val.data.clone();
        let old_known = known.clone();
        let mut changed = false;
        for z in 0..size[2] as isize {
            for y in 0..size[1] as isize {
                for x in 0..size[0] as isize {
                    let i = val.idx(x as usize, y as usize, z as usize);
                    if old_known[i] || flags.data[i] & flag_to == 0 {
                        continue;
                    }
                    let (mut sum, mut cnt) = (0.0, 0);
                    for (dx, dy, dz) in [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)] {
                        let (nx, ny, nz) = (x + dx, y + dy, z + dz);
                        if nx < 0 || ny < 0 || nz < 0
                            || nx >= size[0] as isize || ny >= size[1] as isize
                            || nz >= size[2] as isize {
                            continue;
                        }
                        let j = val.idx(nx as usize, ny as usize, nz as usize);
                        if old_known[j] {
                            sum += old[j];
                            cnt += 1;
                        }
                    }
                    if cnt > 0 {
                        val.data[i] = sum / cnt as Real;
                        known[i] = true;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
}

/// Port of `getCurl`: one component of the curl.
pub fn get_curl(vel: &MacGrid, vort: &mut RealGrid, comp: usize) {
    let mut full = Vec3Grid::new(vel.size, [0.0; 3]);
    compute_vorticity(vel, &mut full, None);
    for i in 0..vort.data.len() {
        vort.data[i] = full.data[i][comp.min(2)];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct ConstNoise;
    impl NoiseField for ConstNoise {
        fn evaluate_vec3(&self, _pos: Vec3) -> Vec3 { [1.0, 2.0, 3.0] }
    }
    #[test]
    fn energy_vorticity_curl() {
        let size = [4, 4, 4];
        let flags = FlagGrid::new(size, FLAG_FLUID);
        // Solid rotation about z: v = (-y, x, 0), curl = (0,0,2).
        let mut vel = MacGrid::new(size, [0.0; 3]);
        for z in 0..4 { for y in 0..4 { for x in 0..4 {
            let i = vel.idx(x, y, z);
            vel.data[i] = [-(y as Real), x as Real, 0.0];
        }}}
        let mut energy = RealGrid::new(size, 0.0);
        compute_energy(&flags, &vel, &mut energy);
        assert_eq!(energy.data[energy.idx(1, 0, 0)], 0.5);
        let mut vort = Vec3Grid::new(size, [0.0; 3]);
        compute_vorticity(&vel, &mut vort, None);
        assert!((vort.data[vort.idx(2, 2, 2)][2] - 2.0).abs() < 1e-6);
        let mut curl_z = RealGrid::new(size, 0.0);
        get_curl(&vel, &mut curl_z, 2);
        assert!((curl_z.data[curl_z.idx(2, 2, 2)] - 2.0).abs() < 1e-6);
    }
    #[test]
    fn noise_interpolate_wavelet_extrapolate() {
        let size = [4, 4, 4];
        let flags = FlagGrid::new(size, FLAG_FLUID);
        let mut target = Vec3Grid::new(size, [0.0; 3]);
        apply_simple_noise_vec3(&flags, &mut target, &ConstNoise, 2.0, None);
        assert_eq!(target.data[0], [2.0, 4.0, 6.0]);
        let mut src = RealGrid::new(size, 3.0);
        let mut dst = RealGrid::new([2, 2, 2], 0.0);
        interpolate_grid(&mut dst, &src, InterpolateOptions::default());
        assert!(dst.data.iter().all(|&v| (v - 3.0).abs() < 1e-6));
        compute_wavelet_coeffs(&mut src);
        assert_eq!(src.data[0], 3.0);
        let mut f2 = FlagGrid::new([3, 1, 1], FLAG_OBSTACLE);
        f2.data[0] = FLAG_FLUID;
        let mut val = RealGrid::new([3, 1, 1], 0.0);
        val.data[0] = 5.0;
        extrapolate_simple_flags(&f2, &mut val, 4, FLAG_FLUID, FLAG_OBSTACLE);
        assert_eq!(val.data, vec![5.0, 5.0, 5.0]);
    }
}
