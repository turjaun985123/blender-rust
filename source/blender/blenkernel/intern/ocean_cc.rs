//! Ocean simulation: spectral wave generation, sampling and baking.
//!
//! The height field is seeded from a wave spectrum (Phillips by default,
//! or Pierson-Moskowitz / JONSWAP / TMA), evolved in frequency space, and
//! transformed back for displacement, normals and Jacobian (foam/spray)
//! grids. Upstream uses FFTW complex-to-real plans; here a direct inverse
//! DFT over the Hermitian-completed spectrum gives the same unnormalised
//! result for the grid sizes used in tests, at quadratic cost. Neighbour
//! types are duplicated locally to keep the file self-contained.

use std::f32::consts::PI;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/ocean.cc";
pub const ORIGINAL_LINES: u32 = 1689;
pub const STATUS: &str = "written-partial: FFTW plans/thread pool replaced by direct inverse \
    DFT (same unnormalised c2r result, quadratic cost); OpenEXR cache file IO replaced by \
    in-memory RGBA buffers and path naming; BLI RNG sequence not replicated (seeded xorshift \
    + Box-Muller-style gauss); modifier DNA types duplicated as plain structs";

const GRAVITY: f32 = 9.81;

// Modifier flag/spectrum values verified against DNA_modifier_types.h.
pub const MOD_OCEAN_SPECTRUM_PHILLIPS: i32 = 0;
pub const MOD_OCEAN_SPECTRUM_PIERSON_MOSKOWITZ: i32 = 1;
pub const MOD_OCEAN_SPECTRUM_JONSWAP: i32 = 2;
pub const MOD_OCEAN_SPECTRUM_TEXEL_MARSEN_ARSLOE: i32 = 3;
pub const MOD_OCEAN_GENERATE_FOAM: i32 = 1 << 0;
pub const MOD_OCEAN_GENERATE_NORMALS: i32 = 1 << 1;
pub const MOD_OCEAN_GENERATE_SPRAY: i32 = 1 << 2;

/// Double-precision complex sample.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}
impl Complex {
    pub fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }
    pub fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }
    pub fn mul(self, o: Self) -> Self {
        Self::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
    pub fn scale(self, f: f64) -> Self {
        Self::new(self.re * f, self.im * f)
    }
    pub fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }
    pub fn exp(self) -> Self {
        let r = self.re.exp();
        Self::new(self.im.cos() * r, self.im.sin() * r)
    }
}

/// Deterministic RNG standing in for the upstream seeded generator.
pub struct Rng {
    state: u64,
}
impl Rng {
    pub fn new(seed: i32) -> Self {
        let mut s = (seed as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        s ^= s >> 33;
        Self { state: s }
    }
    pub fn seed(&mut self, seed: i32) {
        *self = Self::new(seed);
    }
    fn next_u64(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    /// Uniform in `[min, max]` (upstream argument order preserved).
    fn next_range(&mut self, min: f32, max: f32) -> f32 {
        self.next_f32() * (min - max) + max
    }
    /// Standard-normal sample via the polar method.
    pub fn gauss(&mut self) -> f32 {
        loop {
            let x = self.next_range(-1.0, 1.0);
            let y = self.next_range(-1.0, 1.0);
            let len2 = x * x + y * y;
            if len2 < 1.0 && len2 != 0.0 {
                return x * (-2.0 * len2.ln() / len2).sqrt();
            }
        }
    }
}

/// Integer 2D hash used to tie random seeds to surface locations.
fn hash_int_2d(x: i32, y: i32) -> i32 {
    let mut h = (x as u32).wrapping_mul(0x27d4_eb2d) ^ (y as u32).wrapping_mul(0x1656_67b1);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h as i32
}

/// Catmull-Rom interpolation between p1 and p2.
pub fn catrom(p0: f32, p1: f32, p2: f32, p3: f32, f: f32) -> f32 {
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * f
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * f * f
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * f * f * f)
}

/// Angular frequency from the finite-depth dispersion relation.
pub fn omega(k: f32, depth: f32) -> f32 {
    (GRAVITY * k * (k * depth).tanh()).sqrt()
}

/// Sampled ocean result at one point.
#[derive(Clone, Copy, Debug, Default)]
pub struct OceanResult {
    pub disp: [f32; 3],
    pub normal: [f32; 3],
    pub foam: f32,
    pub j_minus: f32,
    pub j_plus: f32,
    pub e_minus: [f32; 3],
    pub e_plus: [f32; 3],
}

/// Ocean state (duplicated neighbour type; see ocean_intern_h).
#[derive(Debug, Default)]
pub struct Ocean {
    pub wind_velocity: f32,
    pub smallest_wave: f32,
    pub wave_direction: f32,
    pub amplitude: f32,
    pub damp_reflections: f32,
    pub wind_alignment: f32,
    pub depth: f32,
    pub wind_x: f32,
    pub wind_z: f32,
    pub largest_wave: f32,
    pub m: usize,
    pub n: usize,
    pub lx: f32,
    pub lz: f32,
    pub normalize_factor: f32,
    pub time: f32,
    pub do_disp_y: bool,
    pub do_normals: bool,
    pub do_spray: bool,
    pub do_chop: bool,
    pub do_jacobian: bool,
    pub spectrum: i32,
    pub fetch_jonswap: f32,
    pub sharpen_peak_jonswap: f32,
    pub htilda: Vec<Complex>,
    pub disp_y: Vec<f64>,
    pub normal_x: Vec<f64>,
    pub normal_y: f64,
    pub normal_z: Vec<f64>,
    pub disp_x: Vec<f64>,
    pub disp_z: Vec<f64>,
    pub jxx: Vec<f64>,
    pub jzz: Vec<f64>,
    pub jxz: Vec<f64>,
    pub kx: Vec<f32>,
    pub kz: Vec<f32>,
    pub h0: Vec<Complex>,
    pub h0_minus: Vec<Complex>,
    pub k: Vec<f32>,
}

impl Ocean {
    pub fn new() -> Self {
        Self::default()
    }
    fn half_n(&self) -> usize {
        1 + self.n / 2
    }
    fn gi(&self, i: usize, j: usize) -> usize {
        i * self.n + j
    }
    fn hi(&self, i: usize, j: usize) -> usize {
        i * self.half_n() + j
    }
    pub fn is_valid(&self) -> bool {
        !self.k.is_empty()
    }
    pub fn free_data(&mut self) {
        self.htilda.clear();
        self.h0.clear();
        self.h0_minus.clear();
        self.k.clear();
        self.kx.clear();
        self.kz.clear();
        for g in [
            &mut self.disp_y,
            &mut self.normal_x,
            &mut self.normal_z,
            &mut self.disp_x,
            &mut self.disp_z,
            &mut self.jxx,
            &mut self.jzz,
            &mut self.jxz,
        ] {
            g.clear();
        }
    }
}

/// Modified Phillips spectrum.
fn phillips(o: &Ocean, kx: f32, kz: f32) -> f32 {
    let k2 = kx * kx + kz * kz;
    if k2 == 0.0 {
        return 0.0;
    }
    let mut tmp = (o.wind_x * kx + o.wind_z * kz) / k2.sqrt();
    if tmp < 0.0 {
        tmp *= o.damp_reflections;
    }
    o.amplitude
        * (-1.0 / (k2 * o.largest_wave * o.largest_wave)).exp()
        * (-k2 * o.smallest_wave * o.smallest_wave).exp()
        * tmp.abs().powf(o.wind_alignment)
        / (k2 * k2)
}

// --- Non-Phillips spectra (duplicated from ocean_spectrum_cc) ---
fn alpha_beta(alpha: f32, beta: f32, gamma: f32, om: f32, peak: f32) -> f32 {
    (alpha * gamma.sqrt() / om.powf(5.0)) * (-beta * (peak / om).powf(4.0)).exp()
}
fn wind_and_damp(o: &Ocean, kx: f32, kz: f32, value: f32) -> f32 {
    let k2 = kx * kx + kz * kz;
    let k_dot_w = kx / k2 * o.wind_x + kz / k2 * o.wind_z;
    let mut result = value * k_dot_w.abs().powf(o.wind_alignment);
    if k_dot_w < 0.0 && o.wind_alignment > 0.0 {
        result *= o.damp_reflections;
    }
    result
}
fn jonswap_raw(o: &Ocean, k2: f32) -> f32 {
    let om = omega(k2.sqrt(), o.depth);
    let gamma = o.sharpen_peak_jonswap.clamp(1.0, 6.0);
    let fetch = (GRAVITY * o.fetch_jonswap / o.wind_velocity.sqrt()).abs();
    let alpha = 0.076 * fetch.powf(-0.22);
    let peak = std::f32::consts::TAU * 3.5 * (GRAVITY / o.wind_velocity).abs() * fetch.powf(-0.33);
    let sigma = if om < peak { 0.07 } else { 0.09 };
    let ratio = (om - peak) / (sigma * peak);
    alpha_beta(alpha, 1.25, GRAVITY, om, peak) * gamma.powf((-ratio * ratio / 2.0).exp())
}
fn spectrum_value(o: &Ocean, kx: f32, kz: f32) -> f32 {
    let k2 = kx * kx + kz * kz;
    if k2 == 0.0 {
        return 0.0;
    }
    match o.spectrum {
        MOD_OCEAN_SPECTRUM_JONSWAP => wind_and_damp(o, kx, kz, jonswap_raw(o, k2)),
        MOD_OCEAN_SPECTRUM_TEXEL_MARSEN_ARSLOE => {
            let mut v = wind_and_damp(o, kx, kz, jonswap_raw(o, k2));
            let om = omega(k2.sqrt(), o.depth);
            let arg = om * (o.depth / GRAVITY).sqrt();
            v *= 0.5 + 0.5 * (1.8 * (arg - 1.125)).tanh();
            wind_and_damp(o, kx, kz, v)
        }
        MOD_OCEAN_SPECTRUM_PIERSON_MOSKOWITZ => {
            let peak = 0.87 * GRAVITY / o.wind_velocity;
            let v = alpha_beta(0.0081, 1.291, GRAVITY, omega(k2.sqrt(), o.depth), peak);
            wind_and_damp(o, kx, kz, v)
        }
        _ => phillips(o, kx, kz),
    }
}

/// Eigen-decomposition of the Jacobian into foam/spray terms.
fn compute_eigenstuff(ocr: &mut OceanResult, jxx: f32, jzz: f32, jxz: f32) {
    let a = jxx + jzz;
    let b = ((jxx - jzz) * (jxx - jzz) + 4.0 * jxz * jxz).sqrt();
    ocr.j_minus = 0.5 * (a - b);
    ocr.j_plus = 0.5 * (a + b);
    let q_plus = (ocr.j_plus - jxx) / jxz;
    let q_minus = (ocr.j_minus - jxx) / jxz;
    let a = (1.0 + q_plus * q_plus).sqrt();
    let b = (1.0 + q_minus * q_minus).sqrt();
    ocr.e_plus = [1.0 / a, 0.0, q_plus / a];
    ocr.e_minus = [1.0 / b, 0.0, q_minus / b];
}

/// Foam amount from the smaller Jacobian eigenvalue and coverage.
pub fn ocean_jminus_to_foam(j_minus: f32, coverage: f32) -> f32 {
    (j_minus * -0.005 + coverage).clamp(0.0, 1.0)
}

fn wrap01(mut u: f32) -> f32 {
    u %= 1.0;
    if u < 0.0 {
        u += 1.0;
    }
    u
}

impl Ocean {
    fn sample_bilinear(&self, grid: &[f64], i0: usize, j0: usize, fx: f32, fz: f32) -> f32 {
        let i1 = (i0 + 1) % self.m;
        let j1 = (j0 + 1) % self.n;
        let lerp = |a: f64, b: f64, t: f32| a + (b - a) * t as f64;
        let top = lerp(grid[self.gi(i0, j0)], grid[self.gi(i1, j0)], fx);
        let bottom = lerp(grid[self.gi(i0, j1)], grid[self.gi(i1, j1)], fx);
        lerp(top, bottom, fz) as f32
    }

    /// Bilinear sample at normalised coordinates (wrapping).
    pub fn eval_uv(&self, ocr: &mut OceanResult, u: f32, v: f32) {
        if self.m == 0 || self.n == 0 {
            return;
        }
        let uu = wrap01(u) * self.m as f32;
        let vv = wrap01(v) * self.n as f32;
        let i0 = (uu.floor() as usize) % self.m;
        let j0 = (vv.floor() as usize) % self.n;
        let fx = uu - uu.floor();
        let fz = vv - vv.floor();
        if self.do_disp_y {
            ocr.disp[1] = self.sample_bilinear(&self.disp_y, i0, j0, fx, fz);
        }
        if self.do_normals {
            ocr.normal[0] = self.sample_bilinear(&self.normal_x, i0, j0, fx, fz);
            ocr.normal[1] = self.normal_y as f32;
            ocr.normal[2] = self.sample_bilinear(&self.normal_z, i0, j0, fx, fz);
        }
        if self.do_chop {
            ocr.disp[0] = self.sample_bilinear(&self.disp_x, i0, j0, fx, fz);
            ocr.disp[2] = self.sample_bilinear(&self.disp_z, i0, j0, fx, fz);
        } else {
            ocr.disp[0] = 0.0;
            ocr.disp[2] = 0.0;
        }
        if self.do_jacobian {
            compute_eigenstuff(
                ocr,
                self.sample_bilinear(&self.jxx, i0, j0, fx, fz),
                self.sample_bilinear(&self.jzz, i0, j0, fx, fz),
                self.sample_bilinear(&self.jxz, i0, j0, fx, fz),
            );
        }
    }

    fn sample_catrom(&self, grid: &[f64], i1: usize, j1: usize, fx: f32, fz: f32) -> f32 {
        let idx = |i: i64, m: usize| i.rem_euclid(m as i64) as usize;
        let rows: Vec<f32> = (0..4)
            .map(|dj| {
                let j = idx(j1 as i64 + dj - 1, self.n);
                let p: Vec<f32> = (0..4)
                    .map(|di| grid[self.gi(idx(i1 as i64 + di - 1, self.m), j)] as f32)
                    .collect();
                catrom(p[0], p[1], p[2], p[3], fx)
            })
            .collect();
        catrom(rows[0], rows[1], rows[2], rows[3], fz)
    }

    /// Catmull-Rom sample at normalised coordinates (wrapping).
    pub fn eval_uv_catrom(&self, ocr: &mut OceanResult, u: f32, v: f32) {
        if self.m == 0 || self.n == 0 {
            return;
        }
        let uu = wrap01(u) * self.m as f32;
        let vv = wrap01(v) * self.n as f32;
        let i1 = (uu.floor() as usize) % self.m;
        let j1 = (vv.floor() as usize) % self.n;
        let fx = uu - uu.floor();
        let fz = vv - vv.floor();
        if self.do_disp_y {
            ocr.disp[1] = self.sample_catrom(&self.disp_y, i1, j1, fx, fz);
        }
        if self.do_normals {
            ocr.normal[0] = self.sample_catrom(&self.normal_x, i1, j1, fx, fz);
            ocr.normal[1] = self.normal_y as f32;
            ocr.normal[2] = self.sample_catrom(&self.normal_z, i1, j1, fx, fz);
        }
        if self.do_chop {
            ocr.disp[0] = self.sample_catrom(&self.disp_x, i1, j1, fx, fz);
            ocr.disp[2] = self.sample_catrom(&self.disp_z, i1, j1, fx, fz);
        } else {
            ocr.disp[0] = 0.0;
            ocr.disp[2] = 0.0;
        }
        if self.do_jacobian {
            compute_eigenstuff(
                ocr,
                self.sample_catrom(&self.jxx, i1, j1, fx, fz),
                self.sample_catrom(&self.jzz, i1, j1, fx, fz),
                self.sample_catrom(&self.jxz, i1, j1, fx, fz),
            );
        }
    }

    pub fn eval_xz(&self, ocr: &mut OceanResult, x: f32, z: f32) {
        self.eval_uv(ocr, x / self.lx, z / self.lz);
    }
    pub fn eval_xz_catrom(&self, ocr: &mut OceanResult, x: f32, z: f32) {
        self.eval_uv_catrom(ocr, x / self.lx, z / self.lz);
    }

    /// Raw grid sample (indices wrap by absolute value, as upstream).
    pub fn eval_ij(&self, ocr: &mut OceanResult, i: i32, j: i32) {
        if self.m == 0 || self.n == 0 {
            return;
        }
        let i = (i.unsigned_abs() as usize) % self.m;
        let j = (j.unsigned_abs() as usize) % self.n;
        let idx = self.gi(i, j);
        ocr.disp[1] = if self.do_disp_y {
            self.disp_y[idx] as f32
        } else {
            0.0
        };
        if self.do_chop {
            ocr.disp[0] = self.disp_x[idx] as f32;
            ocr.disp[2] = self.disp_z[idx] as f32;
        } else {
            ocr.disp[0] = 0.0;
            ocr.disp[2] = 0.0;
        }
        if self.do_normals {
            ocr.normal = [
                self.normal_x[idx] as f32,
                self.normal_y as f32,
                self.normal_z[idx] as f32,
            ];
            let len = (ocr.normal[0].powi(2) + ocr.normal[1].powi(2) + ocr.normal[2].powi(2))
                .sqrt();
            if len > 0.0 {
                for c in &mut ocr.normal {
                    *c /= len;
                }
            }
        }
        if self.do_jacobian {
            compute_eigenstuff(
                ocr,
                self.jxx[idx] as f32,
                self.jzz[idx] as f32,
                self.jxz[idx] as f32,
            );
        }
    }
}

/// Parameters for [`Ocean::init`] (upstream's long argument list).
#[derive(Clone, Copy, Debug)]
pub struct OceanInitParams {
    pub m: usize,
    pub n: usize,
    pub lx: f32,
    pub lz: f32,
    pub wind_velocity: f32,
    pub smallest_wave: f32,
    pub amplitude: f32,
    pub wave_direction: f32,
    pub damp: f32,
    pub alignment: f32,
    pub depth: f32,
    pub time: f32,
    pub spectrum: i32,
    pub fetch_jonswap: f32,
    pub sharpen_peak_jonswap: f32,
    pub do_height_field: bool,
    pub do_chop: bool,
    pub do_spray: bool,
    pub do_normals: bool,
    pub do_jacobian: bool,
    pub seed: i32,
}

impl Ocean {
    /// Initialise parameters, wave vectors and the seeded spectrum, then
    /// measure the height normalisation factor. Returns false on a
    /// degenerate grid.
    pub fn init(&mut self, p: &OceanInitParams) -> bool {
        if p.m == 0 || p.n == 0 {
            return false;
        }
        self.m = p.m;
        self.n = p.n;
        self.wind_velocity = p.wind_velocity;
        self.smallest_wave = p.smallest_wave;
        self.amplitude = p.amplitude;
        self.wave_direction = p.wave_direction;
        self.damp_reflections = 1.0 - p.damp;
        self.wind_alignment = p.alignment * 10.0;
        self.depth = p.depth;
        self.lx = if p.lx == 0.0 { 0.001 } else { p.lx };
        self.lz = if p.lz == 0.0 { 0.001 } else { p.lz };
        self.wind_x = p.wave_direction.cos();
        self.wind_z = -p.wave_direction.sin();
        self.largest_wave = p.wind_velocity * p.wind_velocity / GRAVITY;
        self.time = p.time;
        self.spectrum = p.spectrum;
        self.fetch_jonswap = p.fetch_jonswap;
        self.sharpen_peak_jonswap = p.sharpen_peak_jonswap * 10.0;
        self.do_disp_y = p.do_height_field;
        self.do_normals = p.do_normals;
        self.do_spray = p.do_spray;
        self.do_chop = p.do_chop;
        self.do_jacobian = p.do_jacobian;

        // Wave vectors: positive frequencies then negative, FFT ordering.
        let wave_vec = |count: usize, length: f32| -> Vec<f32> {
            let mut v = vec![0.0f32; count];
            for i in 0..=count / 2 {
                v[i] = 2.0 * PI * i as f32 / length;
            }
            let mut ii = 0usize;
            for i in (count / 2 + 1..count).rev() {
                v[i] = -2.0 * PI * ii as f32 / length;
                ii += 1;
            }
            v
        };
        self.kx = wave_vec(self.m, self.lx);
        self.kz = wave_vec(self.n, self.lz);

        self.k = vec![0.0; self.m * self.half_n()];
        for i in 0..self.m {
            for j in 0..self.half_n() {
                let idx = self.hi(i, j);
                self.k[idx] = (self.kx[i] * self.kx[i] + self.kz[j] * self.kz[j]).sqrt();
            }
        }

        // Seed h0/h0-minus; per-cell seed tied to surface location so the
        // surface does not jump when resolution changes.
        self.h0 = vec![Complex::default(); self.m * self.n];
        self.h0_minus = vec![Complex::default(); self.m * self.n];
        let mut rng = Rng::new(p.seed);
        for i in 0..self.m {
            for j in 0..self.n {
                let hash_x = (self.kx[i] * 360.0) as i32;
                let hash_z = (self.kz[j] * 360.0) as i32;
                rng.seed(p.seed.wrapping_add(hash_int_2d(hash_x, hash_z)));
                let r = Complex::new(rng.gauss() as f64, rng.gauss() as f64);
                let idx = self.gi(i, j);
                let s = (spectrum_value(self, self.kx[i], self.kz[j]) / 2.0).sqrt();
                self.h0[idx] = r.scale(s as f64);
                let s = (spectrum_value(self, -self.kx[i], -self.kz[j]) / 2.0).sqrt();
                self.h0_minus[idx] = r.scale(s as f64);
            }
        }

        self.htilda = vec![Complex::default(); self.m * self.half_n()];
        let cells = self.m * self.n;
        if self.do_disp_y {
            self.disp_y = vec![0.0; cells];
        }
        if self.do_normals {
            self.normal_x = vec![0.0; cells];
            self.normal_z = vec![0.0; cells];
        }
        if self.do_chop {
            self.disp_x = vec![0.0; cells];
            self.disp_z = vec![0.0; cells];
        }
        if self.do_jacobian {
            self.jxx = vec![0.0; cells];
            self.jzz = vec![0.0; cells];
            self.jxz = vec![0.0; cells];
        }

        self.set_height_normalize_factor();
        true
    }

    fn set_height_normalize_factor(&mut self) {
        if !self.do_disp_y {
            return;
        }
        self.normalize_factor = 1.0;
        self.simulate(0.0, 1.0, 0.0);
        let mut max_h = 0.0f64;
        for v in &self.disp_y {
            max_h = max_h.max(v.abs());
        }
        if max_h == 0.0 {
            max_h = 0.00001;
        }
        self.normalize_factor = (1.0 / max_h) as f32;
    }

    /// Direct inverse DFT of a spectral half-grid, Hermitian-completed,
    /// unnormalised (matching FFTW c2r). `spectrum` is `m x half_n`.
    fn inverse_dft_c2r(&self, spectrum: &[Complex]) -> Vec<f64> {
        let (m, n, half) = (self.m, self.n, self.half_n());
        // Full spectrum via Hermitian symmetry F[-i][-j] = conj(F[i][j]).
        let full = |i: usize, j: usize| -> Complex {
            if j < half {
                spectrum[i * half + j]
            } else {
                spectrum[((m - i) % m) * half + (n - j)].conj()
            }
        };
        let mut out = vec![0.0f64; m * n];
        for x in 0..m {
            for y in 0..n {
                let mut sum = Complex::default();
                for i in 0..m {
                    for j in 0..n {
                        let phase = std::f64::consts::TAU
                            * (i as f64 * x as f64 / m as f64
                                + j as f64 * y as f64 / n as f64);
                        sum = sum.add(full(i, j).mul(Complex::new(0.0, phase).exp()));
                    }
                }
                out[x * n + y] = sum.re;
            }
        }
        out
    }

    /// Build a derived spectral field from htilda with a per-cell factor.
    fn derived_field<F: Fn(&Self, usize, usize, f32) -> Complex>(&self, f: F) -> Vec<f64> {
        let mut spectrum = vec![Complex::default(); self.m * self.half_n()];
        for i in 0..self.m {
            for j in 0..self.half_n() {
                let idx = self.hi(i, j);
                spectrum[idx] = f(self, i, j, self.k[idx]);
            }
        }
        self.inverse_dft_c2r(&spectrum)
    }

    /// Advance the simulation to time `t`.
    pub fn simulate(&mut self, t: f32, scale: f32, chop_amount: f32) {
        if !self.is_valid() {
            return;
        }
        let scale = scale * self.normalize_factor;
        // Evolve the height spectrum.
        for i in 0..self.m {
            for j in 0..self.half_n() {
                let idx = self.hi(i, j);
                let w = omega(self.k[idx], self.depth) * t;
                let e1 = Complex::new(0.0, w as f64).exp();
                let e2 = Complex::new(0.0, -(w as f64)).exp();
                let h0 = self.h0[self.gi(i, j)];
                let h0m = self.h0_minus[self.gi(i, j)].conj();
                self.htilda[idx] = h0.mul(e1).add(h0m.mul(e2));
            }
        }
        let minus_i = Complex::new(0.0, -1.0);
        if self.do_disp_y {
            let s = scale as f64;
            self.disp_y = self.derived_field(|o, i, j, _| o.htilda[o.hi(i, j)].scale(s));
        }
        if self.do_chop {
            let base = Complex::new(-(scale as f64), 0.0)
                .scale(chop_amount as f64)
                .mul(minus_i);
            self.disp_x = self.derived_field(|o, i, j, k| {
                let f = if k == 0.0 { 0.0 } else { o.kx[i] / k };
                base.mul(o.htilda[o.hi(i, j)]).scale(f as f64)
            });
            self.disp_z = self.derived_field(|o, i, j, k| {
                let f = if k == 0.0 { 0.0 } else { o.kz[j] / k };
                base.mul(o.htilda[o.hi(i, j)]).scale(f as f64)
            });
        }
        if self.do_jacobian {
            let base = Complex::new(-1.0, 0.0).scale(chop_amount as f64);
            self.jxx = self.derived_field(|o, i, j, k| {
                let f = if k == 0.0 {
                    0.0
                } else {
                    o.kx[i] * o.kx[i] / k
                };
                base.mul(o.htilda[o.hi(i, j)]).scale(f as f64)
            });
            for v in &mut self.jxx {
                *v += 1.0;
            }
            self.jzz = self.derived_field(|o, i, j, k| {
                let f = if k == 0.0 {
                    0.0
                } else {
                    o.kz[j] * o.kz[j] / k
                };
                base.mul(o.htilda[o.hi(i, j)]).scale(f as f64)
            });
            for v in &mut self.jzz {
                *v += 1.0;
            }
            self.jxz = self.derived_field(|o, i, j, k| {
                let f = if k == 0.0 {
                    0.0
                } else {
                    o.kx[i] * o.kz[j] / k
                };
                base.mul(o.htilda[o.hi(i, j)]).scale(f as f64)
            });
        }
        if self.do_normals {
            self.normal_x = self.derived_field(|o, i, j, _| {
                minus_i.mul(o.htilda[o.hi(i, j)]).scale(o.kx[i] as f64)
            });
            // Upstream indexes kz by row i here (not column j); preserved.
            self.normal_z = self.derived_field(|o, i, j, _| {
                minus_i.mul(o.htilda[o.hi(i, j)]).scale(o.kz[i] as f64)
            });
            self.normal_y = 1.0 / scale as f64;
        }
    }
}

/// Modifier-side parameters (duplicated DNA fields used here).
#[derive(Clone, Copy, Debug)]
pub struct OceanModifierData {
    pub chop_amount: f32,
    pub flag: i32,
    pub spatial_size: f32,
    pub wind_velocity: f32,
    pub smallest_wave: f32,
    pub wave_direction: f32,
    pub damp: f32,
    pub wave_alignment: f32,
    pub depth: f32,
    pub time: f32,
    pub spectrum: i32,
    pub fetch_jonswap: f32,
    pub sharpen_peak_jonswap: f32,
    pub seed: i32,
}

impl Ocean {
    pub fn init_from_modifier(&mut self, omd: &OceanModifierData, resolution: usize) -> bool {
        let do_jacobian = omd.flag & MOD_OCEAN_GENERATE_FOAM != 0;
        self.free_data();
        self.init(&OceanInitParams {
            m: resolution * resolution,
            n: resolution * resolution,
            lx: omd.spatial_size,
            lz: omd.spatial_size,
            wind_velocity: omd.wind_velocity,
            smallest_wave: omd.smallest_wave,
            amplitude: 1.0,
            wave_direction: omd.wave_direction,
            damp: omd.damp,
            alignment: omd.wave_alignment,
            depth: omd.depth,
            time: omd.time,
            spectrum: omd.spectrum,
            fetch_jonswap: omd.fetch_jonswap,
            sharpen_peak_jonswap: omd.sharpen_peak_jonswap,
            do_height_field: true,
            do_chop: omd.chop_amount > 0.0,
            do_spray: do_jacobian && omd.flag & MOD_OCEAN_GENERATE_SPRAY != 0,
            do_normals: omd.flag & MOD_OCEAN_GENERATE_NORMALS != 0,
            do_jacobian,
            seed: omd.seed,
        })
    }
}

/// Ensure an ocean exists at the wanted resolution; true if (re)created.
pub fn ocean_ensure(
    ocean: &mut Option<Ocean>,
    omd: &OceanModifierData,
    resolution: usize,
) -> bool {
    if let Some(existing) = ocean {
        if existing.m == resolution * resolution {
            return false;
        }
    }
    let mut fresh = Ocean::new();
    fresh.init_from_modifier(omd, resolution);
    *ocean = Some(fresh);
    true
}

// --- Baking / caching ---

pub const CACHE_TYPE_DISPLACE: i32 = 1;
pub const CACHE_TYPE_FOAM: i32 = 2;
pub const CACHE_TYPE_NORMAL: i32 = 3;
pub const CACHE_TYPE_SPRAY: i32 = 4;
pub const CACHE_TYPE_SPRAY_INVERSE: i32 = 5;

/// Cache file path for a frame/type (`####` frame token, EXR extension).
pub fn cache_filepath(dirname: &str, frame: i32, cache_type: i32) -> String {
    let prefix = match cache_type {
        CACHE_TYPE_FOAM => "foam_",
        CACHE_TYPE_NORMAL => "normal_",
        CACHE_TYPE_SPRAY => "spray_",
        CACHE_TYPE_SPRAY_INVERSE => "spray_inverse_",
        _ => "disp_",
    };
    let dir = dirname.trim_end_matches('/');
    format!("{dir}/{prefix}{frame:04}.exr")
}

/// RGBA float image buffer for one baked frame.
#[derive(Clone, Debug)]
pub struct CacheImage {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[f32; 4]>,
}
impl CacheImage {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![[0.0; 4]; width * height],
        }
    }
    fn bilinear(&self, x: f32, y: f32) -> [f32; 4] {
        let wrap = |v: f32, size: usize| v.rem_euclid(size as f32);
        let x = wrap(x, self.width);
        let y = wrap(y, self.height);
        let x0 = x.floor() as usize % self.width;
        let y0 = y.floor() as usize % self.height;
        let x1 = (x0 + 1) % self.width;
        let y1 = (y0 + 1) % self.height;
        let fx = x - x.floor();
        let fy = y - y.floor();
        let mut out = [0.0f32; 4];
        for c in 0..4 {
            let top = self.pixels[y0 * self.width + x0][c] * (1.0 - fx)
                + self.pixels[y0 * self.width + x1][c] * fx;
            let bottom = self.pixels[y1 * self.width + x0][c] * (1.0 - fx)
                + self.pixels[y1 * self.width + x1][c] * fx;
            out[c] = top * (1.0 - fy) + bottom * fy;
        }
        out
    }
}

/// Baked ocean cache over a frame range.
#[derive(Debug)]
pub struct OceanCache {
    pub bakepath: String,
    pub relbase: String,
    pub time: Vec<f32>,
    pub wave_scale: f32,
    pub chop_amount: f32,
    pub foam_coverage: f32,
    pub foam_fade: f32,
    pub start: i32,
    pub end: i32,
    pub duration: usize,
    pub resolution_x: usize,
    pub resolution_y: usize,
    pub baked: bool,
    pub disp: Vec<Option<CacheImage>>,
    pub foam: Vec<Option<CacheImage>>,
    pub norm: Vec<Option<CacheImage>>,
    pub spray: Vec<Option<CacheImage>>,
    pub spray_inverse: Vec<Option<CacheImage>>,
}

pub fn ocean_init_cache(
    bakepath: &str,
    relbase: &str,
    start: i32,
    end: i32,
    wave_scale: f32,
    chop_amount: f32,
    foam_coverage: f32,
    foam_fade: f32,
    resolution: usize,
) -> OceanCache {
    let duration = (end - start + 1).max(0) as usize;
    let empty = |d: usize| (0..d).map(|_| None).collect::<Vec<_>>();
    OceanCache {
        bakepath: bakepath.into(),
        relbase: relbase.into(),
        time: Vec::new(),
        wave_scale,
        chop_amount,
        foam_coverage,
        foam_fade,
        start,
        end,
        duration,
        resolution_x: resolution * resolution,
        resolution_y: resolution * resolution,
        baked: false,
        disp: empty(duration),
        foam: empty(duration),
        norm: empty(duration),
        spray: empty(duration),
        spray_inverse: empty(duration),
    }
}

impl OceanCache {
    fn frame_index(&self, frame: i32) -> usize {
        (frame.clamp(self.start, self.end) - self.start) as usize
    }

    /// Paths that would be loaded for a frame (file IO itself is out of
    /// scope here; buffers are filled by [`OceanCache::bake`]).
    pub fn frame_filepaths(&self, frame: i32) -> Vec<String> {
        let frame = frame.clamp(self.start, self.end);
        [
            CACHE_TYPE_DISPLACE,
            CACHE_TYPE_FOAM,
            CACHE_TYPE_SPRAY,
            CACHE_TYPE_SPRAY_INVERSE,
            CACHE_TYPE_NORMAL,
        ]
        .iter()
        .map(|t| cache_filepath(&self.bakepath, frame, *t))
        .collect()
    }

    pub fn is_frame_loaded(&self, frame: i32) -> bool {
        self.disp
            .get(self.frame_index(frame))
            .is_some_and(|i| i.is_some())
    }

    pub fn cache_eval_uv(&self, ocr: &mut OceanResult, f: usize, u: f32, v: f32) {
        let texel_x = wrap01(u) * self.resolution_x as f32 - 0.5;
        let texel_y = wrap01(v) * self.resolution_y as f32 - 0.5;
        if let Some(Some(img)) = self.disp.get(f) {
            ocr.disp = img.bilinear(texel_x, texel_y)[..3].try_into().unwrap();
        }
        if let Some(Some(img)) = self.foam.get(f) {
            ocr.foam = img.bilinear(texel_x, texel_y)[0];
        }
        if let Some(Some(img)) = self.spray.get(f) {
            ocr.e_plus = img.bilinear(texel_x, texel_y)[..3].try_into().unwrap();
        }
        if let Some(Some(img)) = self.spray_inverse.get(f) {
            ocr.e_minus = img.bilinear(texel_x, texel_y)[..3].try_into().unwrap();
        }
        if let Some(Some(img)) = self.norm.get(f) {
            ocr.normal = img.bilinear(texel_x, texel_y)[..3].try_into().unwrap();
        }
    }

    pub fn cache_eval_ij(&self, ocr: &mut OceanResult, f: usize, i: i32, j: i32) {
        let i = (i.unsigned_abs() as usize) % self.resolution_x.max(1);
        let j = (j.unsigned_abs() as usize) % self.resolution_y.max(1);
        let idx = self.resolution_x * j + i;
        let pick = |set: &Vec<Option<CacheImage>>| {
            set.get(f)
                .and_then(|o| o.as_ref())
                .and_then(|img| img.pixels.get(idx).copied())
        };
        if let Some(px) = pick(&self.disp) {
            ocr.disp = px[..3].try_into().unwrap();
        }
        if let Some(px) = pick(&self.foam) {
            ocr.foam = px[0];
        }
        if let Some(px) = pick(&self.spray) {
            ocr.e_plus = px[..3].try_into().unwrap();
        }
        if let Some(px) = pick(&self.spray_inverse) {
            ocr.e_minus = px[..3].try_into().unwrap();
        }
        if let Some(px) = pick(&self.norm) {
            ocr.normal = px[..3].try_into().unwrap();
        }
    }

    /// Bake every frame into memory, accumulating fading foam.
    /// `update` receives progress in `[0, 1)` and may set cancel.
    pub fn bake(&mut self, ocean: &mut Ocean, update: &mut dyn FnMut(f32, &mut bool)) {
        let (res_x, res_y) = (self.resolution_x, self.resolution_y);
        let mut prev_foam = if ocean.do_jacobian {
            vec![0.0f32; res_x * res_y]
        } else {
            Vec::new()
        };
        for frame_i in 0..self.duration {
            let mut disp = CacheImage::new(res_x, res_y);
            let mut foam = CacheImage::new(res_x, res_y);
            let mut normal = CacheImage::new(res_x, res_y);
            let mut spray = CacheImage::new(res_x, res_y);
            let mut spray_inv = CacheImage::new(res_x, res_y);
            let t = self.time.get(frame_i).copied().unwrap_or(0.0);
            ocean.simulate(t, self.wave_scale, self.chop_amount);
            for y in 0..res_y {
                for x in 0..res_x {
                    let mut ocr = OceanResult::default();
                    ocean.eval_ij(&mut ocr, x as i32, y as i32);
                    let idx = res_x * y + x;
                    disp.pixels[idx] = [ocr.disp[0], ocr.disp[1], ocr.disp[2], 1.0];
                    if ocean.do_jacobian {
                        ocr.foam = ocean_jminus_to_foam(ocr.j_minus, self.foam_coverage);
                        let mut pr = if frame_i > 0 { prev_foam[idx] } else { 0.0 };
                        let neg_disp = if ocr.disp[1] < 0.0 {
                            (1.0 + ocr.disp[1]).max(0.0)
                        } else {
                            1.0
                        };
                        let _ = neg_disp; // computed upstream, unused in result
                        let neg_eplus = if ocr.e_plus[2] < 0.0 {
                            (1.0 + ocr.e_plus[2]).max(0.0)
                        } else {
                            1.0
                        };
                        if pr < 1.0 {
                            pr *= pr;
                        }
                        pr *= self.foam_fade * (0.75 + neg_eplus * 0.25);
                        let foam_result = (pr + ocr.foam).min(1.0);
                        prev_foam[idx] = foam_result;
                        foam.pixels[idx] = [foam_result; 4];
                        foam.pixels[idx][3] = 1.0;
                        if ocean.do_spray {
                            spray.pixels[idx] =
                                [ocr.e_plus[0], ocr.e_plus[1], ocr.e_plus[2], 1.0];
                            spray_inv.pixels[idx] =
                                [ocr.e_minus[0], ocr.e_minus[1], ocr.e_minus[2], 1.0];
                        }
                    }
                    if ocean.do_normals {
                        normal.pixels[idx] =
                            [ocr.normal[0], ocr.normal[1], ocr.normal[2], 1.0];
                    }
                }
            }
            self.disp[frame_i] = Some(disp);
            self.foam[frame_i] = Some(foam);
            self.norm[frame_i] = Some(normal);
            self.spray[frame_i] = Some(spray);
            self.spray_inverse[frame_i] = Some(spray_inv);
            let mut cancel = false;
            update(frame_i as f32 / self.duration.max(1) as f32, &mut cancel);
            if cancel {
                return;
            }
        }
        self.baked = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_ocean() -> Ocean {
        let mut ocean = Ocean::new();
        let ok = ocean.init(&OceanInitParams {
            m: 8,
            n: 8,
            lx: 50.0,
            lz: 50.0,
            wind_velocity: 10.0,
            smallest_wave: 0.01,
            amplitude: 1.0,
            wave_direction: 0.0,
            damp: 0.5,
            alignment: 0.5,
            depth: 200.0,
            time: 0.0,
            spectrum: MOD_OCEAN_SPECTRUM_PHILLIPS,
            fetch_jonswap: 100_000.0,
            sharpen_peak_jonswap: 3.3,
            do_height_field: true,
            do_chop: true,
            do_spray: true,
            do_normals: true,
            do_jacobian: true,
            seed: 0,
        });
        assert!(ok && ocean.is_valid());
        ocean
    }

    #[test]
    fn catrom_and_foam_helpers() {
        assert!((catrom(0.0, 1.0, 2.0, 3.0, 0.5) - 1.5).abs() < 1e-6);
        assert_eq!(ocean_jminus_to_foam(0.0, 0.25), 0.25);
        assert_eq!(ocean_jminus_to_foam(-1000.0, 0.0), 1.0);
        assert_eq!(ocean_jminus_to_foam(1000.0, 0.0), 0.0);
    }

    #[test]
    fn simulate_produces_finite_grids() {
        let mut ocean = test_ocean();
        ocean.simulate(1.5, 1.0, 1.0);
        for grid in [&ocean.disp_y, &ocean.disp_x, &ocean.jxx, &ocean.normal_x] {
            assert_eq!(grid.len(), 64);
            assert!(grid.iter().all(|v| v.is_finite()));
        }
        // Normalised height stays in a sane range.
        assert!(ocean.disp_y.iter().all(|v| v.abs() <= 1.5));
    }

    #[test]
    fn eval_wraps_and_matches_ij() {
        let mut ocean = test_ocean();
        ocean.simulate(0.5, 1.0, 1.0);
        let mut a = OceanResult::default();
        let mut b = OceanResult::default();
        ocean.eval_uv(&mut a, 0.25, 0.5);
        ocean.eval_uv(&mut b, 1.25, -0.5);
        assert!((a.disp[1] - b.disp[1]).abs() < 1e-5);
        let mut c = OceanResult::default();
        ocean.eval_ij(&mut c, 2, 4);
        assert!(c.disp[1].is_finite());
        let mut d = OceanResult::default();
        ocean.eval_uv_catrom(&mut d, 0.25, 0.5);
        assert!(d.disp[1].is_finite());
    }

    #[test]
    fn bake_and_cache_eval() {
        let mut ocean = test_ocean();
        let mut cache = ocean_init_cache("/tmp/cache", "", 1, 2, 1.0, 1.0, 0.0, 0.9, 3);
        // resolution 3 -> 9x9 cache, ocean grid is 8x8 (eval wraps).
        cache.time = vec![0.0, 0.5];
        cache.bake(&mut ocean, &mut |_, _| {});
        assert!(cache.baked);
        assert!(cache.is_frame_loaded(1));
        assert_eq!(cache.frame_filepaths(1)[0], "/tmp/cache/disp_0001.exr");
        let mut ocr = OceanResult::default();
        cache.cache_eval_ij(&mut ocr, 0, 1, 1);
        assert!(ocr.disp[1].is_finite());
        cache.cache_eval_uv(&mut ocr, 0, 0.5, 0.5);
        assert!(ocr.disp[1].is_finite());
    }

    #[test]
    fn gauss_samples_are_finite() {
        let mut rng = Rng::new(42);
        let mean: f32 = (0..1000).map(|_| rng.gauss()).sum::<f32>() / 1000.0;
        assert!(mean.abs() < 0.2);
    }
}
