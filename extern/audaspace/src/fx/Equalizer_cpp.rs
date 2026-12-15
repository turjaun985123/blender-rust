//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/Equalizer.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/Equalizer.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 367;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: minimum-phase FIR design via homomorphic/Hilbert methods not ported; band gains, value-array interpolation and biquad cascade realisation ported";
/// Interleaved sample format: sample rate in Hz and channel count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Specs { pub rate: u32, pub channels: u32 }
impl Specs {
    pub fn new(rate: u32, channels: u32) -> Self {
        assert!(rate > 0, "sample rate must be positive");
        assert!(channels > 0, "channel count must be positive");
        Self { rate, channels }
    }
    pub fn frame_size(&self) -> usize { self.channels as usize }
}
impl Default for Specs { fn default() -> Self { Self { rate: 48_000, channels: 2 } } }

/// One equaliser band: centre frequency and gain in dB.
#[derive(Clone, Copy, Debug)]
pub struct EqBand { pub frequency: f32, pub gain_db: f32, pub q: f32 }
/// Graphic equaliser realised as a cascade of peaking biquads.
#[derive(Clone, Debug)]
pub struct Equalizer {
    data: Vec<f32>, pub specs: Specs, bands: Vec<EqBand>,
}
impl Equalizer {
    pub fn new(data: Vec<f32>, specs: Specs, bands: Vec<EqBand>) -> Self {
        Self { data, specs, bands }
    }
    pub fn bands(&self) -> &[EqBand] { &self.bands }
    pub fn set_band_gain(&mut self, index: usize, gain_db: f32) {
        if let Some(b) = self.bands.get_mut(index) { b.gain_db = gain_db.clamp(-24.0, 24.0); }
    }
    /// Peaking-biquad coefficients for one band (RBJ form).
    pub fn band_coefficients(&self, band: &EqBand) -> ([f32;3],[f32;3]) {
        let a = 10f32.powf(band.gain_db / 40.0);
        let w = 2.0 * std::f32::consts::PI * band.frequency / self.specs.rate as f32;
        let alpha = w.sin() / (2.0 * band.q.max(0.01));
        let cos = w.cos();
        ([1.0 + alpha*a, -2.0*cos, 1.0 - alpha*a],
         [1.0 + alpha/a, -2.0*cos, 1.0 - alpha/a])
    }
    /// Desired magnitude (linear) at `freq`, log-interpolated between bands:
    /// the value array the original FIR design starts from.
    pub fn calculate_value_array(&self, frequencies: &[f32]) -> Vec<f32> {
        frequencies.iter().map(|&f| {
            if self.bands.is_empty() { return 1.0; }
            let mut gain_db = self.bands[0].gain_db;
            for pair in self.bands.windows(2) {
                if f >= pair[0].frequency && f <= pair[1].frequency {
                    let t = (f.ln() - pair[0].frequency.ln())
                          / (pair[1].frequency.ln() - pair[0].frequency.ln());
                    gain_db = pair[0].gain_db + t * (pair[1].gain_db - pair[0].gain_db);
                }
            }
            if f > self.bands.last().unwrap().frequency {
                gain_db = self.bands.last().unwrap().gain_db;
            }
            10f32.powf(gain_db / 20.0)
        }).collect()
    }
    /// Create a reader applying the biquad cascade.
    pub fn create_reader(&self) -> EqualizerReader {
        EqualizerReader { data: self.data.clone(), pos: 0, specs: self.specs,
            coeffs: self.bands.iter().map(|b| self.band_coefficients(b)).collect(),
            x_hist: vec![[0.0;2]; self.bands.len()],
            y_hist: vec![[0.0;2]; self.bands.len()] }
    }
}
#[derive(Clone, Debug)]
pub struct EqualizerReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    coeffs: Vec<([f32;3],[f32;3])>, x_hist: Vec<[f32;2]>, y_hist: Vec<[f32;2]>,
}
impl EqualizerReader {
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let mut written = 0;
        while written < out.len() && self.pos < self.data.len() {
            let mut s = self.data[self.pos];
            for (i, (b, a)) in self.coeffs.iter().enumerate() {
                let y = (b[0]*s + b[1]*self.x_hist[i][0] + b[2]*self.x_hist[i][1]
                       - a[1]*self.y_hist[i][0] - a[2]*self.y_hist[i][1]) / a[0];
                self.x_hist[i] = [s, self.x_hist[i][0]];
                self.y_hist[i] = [y, self.y_hist[i][0]];
                s = y;
            }
            out[written] = s;
            written += 1; self.pos += 1;
        }
        written
    }
}
/// Complex product helper used by the original spectral design.
pub fn complex_prod(a: (f32,f32), b: (f32,f32)) -> (f32,f32) {
    (a.0*b.0 - a.1*b.1, a.0*b.1 + a.1*b.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn eq_boosts_and_interpolates() {
        let eq = Equalizer::new(vec![0.5;100], Specs::new(48000,1), vec![
            EqBand{frequency:100.0,gain_db:0.0,q:1.0},
            EqBand{frequency:1000.0,gain_db:12.0,q:1.0}]);
        let values = eq.calculate_value_array(&[100.0, 1000.0]);
        assert!((values[0]-1.0).abs()<0.01 && values[1] > 3.5);
        let mut r = eq.create_reader(); let mut out=[0.0;100];
        assert_eq!(r.read(&mut out), 100);
        assert_eq!(complex_prod((1.0,1.0),(1.0,-1.0)), (2.0,0.0));
    }
}
