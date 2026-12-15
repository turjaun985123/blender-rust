//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_ocean.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Ocean surface simulation (FFT heightfield) interface and cache.
//! Omissions: the FFT simulation itself; spectrum models are
//! implemented in closed form, sampling reads a supplied heightfield.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_ocean.h";
pub const ORIGINAL_LINES: u32 = 167;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, Default)]
pub struct OceanResult {
    pub disp: [f32; 3], pub normal: [f32; 3], pub foam: f32,
    pub jminus: f32, pub jplus: f32, pub eminus: [f32; 3], pub eplus: [f32; 3],
}
#[derive(Clone, Debug, Default)]
pub struct OceanCache {
    pub bakepath: String, pub relbase: String,
    pub time: Vec<f32>,
    pub wave_scale: f32, pub chop_amount: f32,
    pub foam_coverage: f32, pub foam_fade: f32,
    pub start: i32, pub end: i32, pub duration: i32,
    pub resolution_x: i32, pub resolution_y: i32,
    pub baked: bool,
    pub frame_count: usize,
}
impl OceanCache {
    pub fn init(bakepath: &str, relbase: &str, start: i32, end: i32, wave_scale: f32,
                chop_amount: f32, foam_coverage: f32, foam_fade: f32, resolution: i32) -> Self {
        Self { bakepath: bakepath.into(), relbase: relbase.into(),
            time: (start..=end).map(|f| f as f32).collect(),
            wave_scale, chop_amount, foam_coverage, foam_fade,
            start, end, duration: end - start + 1,
            resolution_x: resolution, resolution_y: resolution,
            baked: false, frame_count: 0 }
    }
    pub fn frame_index(&self, frame: i32) -> Option<usize> {
        if frame < self.start || frame > self.end { None } else { Some((frame - self.start) as usize) }
    }
}
#[derive(Clone, Debug)]
pub struct Ocean {
    pub m: i32, pub n: i32, pub lx: f32, pub lz: f32,
    pub wind_velocity: f32, pub smallest_wave: f32, pub amplitude: f32,
    pub wind_direction: f32, pub damp: f32, pub alignment: f32,
    pub depth: f32, pub time: f32, pub spectrum: i32,
    pub fetch_jonswap: f32, pub sharpen_peak_jonswap: f32,
    pub do_height_field: bool, pub do_chop: bool, pub do_spray: bool,
    pub do_normals: bool, pub do_jacobian: bool, pub seed: i32,
    pub heights: Vec<f32>, pub valid: bool,
}
impl Default for Ocean {
    fn default() -> Self {
        Self { m: 0, n: 0, lx: 0.0, lz: 0.0, wind_velocity: 0.0, smallest_wave: 0.0,
            amplitude: 0.0, wind_direction: 0.0, damp: 0.0, alignment: 0.0, depth: 0.0,
            time: 0.0, spectrum: 0, fetch_jonswap: 0.0, sharpen_peak_jonswap: 0.0,
            do_height_field: false, do_chop: false, do_spray: false, do_normals: false,
            do_jacobian: false, seed: 0, heights: Vec::new(), valid: false }
    }
}
impl Ocean {
    pub fn add() -> Self { Self::default() }
    #[allow(clippy::too_many_arguments)]
    pub fn init(&mut self, m: i32, n: i32, lx: f32, lz: f32, v: f32, l: f32, a: f32,
                w: f32, damp: f32, alignment: f32, depth: f32, time: f32, spectrum: i32,
                fetch: f32, sharpen: f32, height: bool, chop: bool, spray: bool,
                normals: bool, jacobian: bool, seed: i32) -> bool {
        if m <= 0 || n <= 0 || lx <= 0.0 || lz <= 0.0 { self.valid = false; return false; }
        *self = Self { m, n, lx, lz, wind_velocity: v, smallest_wave: l, amplitude: a,
            wind_direction: w, damp, alignment, depth, time, spectrum,
            fetch_jonswap: fetch, sharpen_peak_jonswap: sharpen,
            do_height_field: height, do_chop: chop, do_spray: spray,
            do_normals: normals, do_jacobian: jacobian, seed,
            heights: vec![0.0; (m * n) as usize], valid: true };
        true
    }
    pub fn is_valid(&self) -> bool { self.valid }
    pub fn free_data(&mut self) { self.heights.clear(); self.valid = false; }
    /// Bilinear height sample in uv space (wrapping).
    pub fn eval_uv(&self, u: f32, v: f32) -> OceanResult {
        let mut r = OceanResult { normal: [0.0, 0.0, 1.0], jminus: 1.0, jplus: 1.0, ..Default::default() };
        if !self.valid || self.heights.is_empty() { return r; }
        let x = u.rem_euclid(1.0) * self.m as f32;
        let y = v.rem_euclid(1.0) * self.n as f32;
        let (x0, y0) = (x.floor() as i32, y.floor() as i32);
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let at = |i: i32, j: i32| self.heights[((j.rem_euclid(self.n)) * self.m + i.rem_euclid(self.m)) as usize];
        let h = (at(x0, y0) * (1.0 - fx) + at(x0 + 1, y0) * fx) * (1.0 - fy)
              + (at(x0, y0 + 1) * (1.0 - fx) + at(x0 + 1, y0 + 1) * fx) * fy;
        r.disp = [0.0, 0.0, h];
        r
    }
    pub fn eval_xz(&self, x: f32, z: f32) -> OceanResult {
        self.eval_uv(x / self.lx.max(1e-6), z / self.lz.max(1e-6))
    }
    pub fn eval_ij(&self, i: i32, j: i32) -> OceanResult {
        let mut r = OceanResult { normal: [0.0, 0.0, 1.0], jminus: 1.0, jplus: 1.0, ..Default::default() };
        if self.valid && i >= 0 && j >= 0 && i < self.m && j < self.n {
            r.disp[2] = self.heights[(j * self.m + i) as usize];
        }
        r
    }
}
pub fn bke_ocean_jminus_to_foam(jminus: f32, coverage: f32) -> f32 {
    // Foam appears where the Jacobian compresses below the coverage threshold.
    (coverage - jminus).clamp(0.0, 1.0)
}
const G: f32 = 9.81;
/// Pierson-Moskowitz spectrum (fully developed sea).
pub fn bli_ocean_spectrum_piersonmoskowitz(ocean: &Ocean, kx: f32, kz: f32) -> f32 {
    let k = (kx * kx + kz * kz).sqrt();
    if k < 1e-6 || ocean.wind_velocity <= 0.0 { return 0.0; }
    let l = ocean.wind_velocity * ocean.wind_velocity / G;
    let kl = k * l;
    ocean.amplitude * (-0.74 / (kl * kl)).exp() / k.powi(4)
}
/// JONSWAP spectrum with fetch-limited peak sharpening.
pub fn bli_ocean_spectrum_jonswap(ocean: &Ocean, kx: f32, kz: f32) -> f32 {
    let base = bli_ocean_spectrum_piersonmoskowitz(ocean, kx, kz);
    let k = (kx * kx + kz * kz).sqrt();
    if k < 1e-6 { return 0.0; }
    let omega = (G * k).sqrt();
    let omega_p = 22.0 * (G * G / (ocean.fetch_jonswap.max(1.0) * ocean.wind_velocity.max(0.1))).powf(1.0 / 3.0);
    let sigma = if omega <= omega_p { 0.07 } else { 0.09 };
    let r = (-(omega - omega_p).powi(2) / (2.0 * sigma * sigma * omega_p * omega_p)).exp();
    base * ocean.sharpen_peak_jonswap.max(1.0).powf(r)
}
/// TMA (Texel-Marsen-Arsloe) shallow-water extension of JONSWAP.
pub fn bli_ocean_spectrum_texelmarsenarsloe(ocean: &Ocean, kx: f32, kz: f32) -> f32 {
    let k = (kx * kx + kz * kz).sqrt();
    let omega = (G * k).sqrt();
    let wh = omega * (ocean.depth.max(0.0) / G).sqrt();
    let phi = if wh <= 1.0 { 0.5 * wh * wh } else if wh < 2.0 { 1.0 - 0.5 * (2.0 - wh).powi(2) } else { 1.0 };
    bli_ocean_spectrum_jonswap(ocean, kx, kz) * phi
}
#[cfg(test)]
mod tests { use super::*; #[test] fn ocean_sample_and_foam() {
    let mut o = Ocean::add();
    assert!(o.init(4, 4, 10.0, 10.0, 5.0, 0.1, 1.0, 0.0, 0.5, 1.0, 100.0, 0.0, 0,
                   1000.0, 3.3, true, true, false, true, true, 1));
    o.heights.iter_mut().for_each(|h| *h = 2.0);
    assert!((o.eval_uv(0.3, 0.7).disp[2] - 2.0).abs() < 1e-5);
    assert_eq!(bke_ocean_jminus_to_foam(0.0, 0.5), 0.5);
    assert!(bli_ocean_spectrum_piersonmoskowitz(&o, 0.1, 0.0) > 0.0);
} }
