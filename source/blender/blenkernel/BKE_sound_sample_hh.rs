//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_sound_sample.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Frequency sampler over a sound (windowed FFT magnitude queries).
//! Omissions: Audaspace reader cache; windowing, interpolation and
//! cumulative-amplitude sampling are implemented over supplied spectra.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_sound_sample.hh";
pub const ORIGINAL_LINES: u32 = 133;
pub const STATUS: &str = "written-partial";


use std::collections::HashMap;
use std::hash::{Hash, Hasher};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WindowFunction { Hann, Hamming, Blackman, Rectangular }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterpolationMethod { Linear, CatmullRom, BSpline }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SamplerKey { pub window_function: WindowFunction, pub fft_size: i32,
    pub channel: Option<i32> }
impl SamplerKey {
    pub fn hash_value(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.window_function.hash(&mut h); self.fft_size.hash(&mut h);
        self.channel.unwrap_or(-1).hash(&mut h); h.finish()
    }
}
#[derive(Clone, Debug, Default)]
pub struct WindowWeights { pub weights: Vec<f32>, pub weights_sum: f32 }
pub fn window_weights(kind: WindowFunction, size: usize) -> WindowWeights {
    let mut weights = Vec::with_capacity(size);
    for i in 0..size {
        let x = if size > 1 { i as f32 / (size - 1) as f32 } else { 0.0 };
        let w = match kind {
            WindowFunction::Rectangular => 1.0,
            WindowFunction::Hann => 0.5 - 0.5 * (2.0 * std::f32::consts::PI * x).cos(),
            WindowFunction::Hamming => 0.54 - 0.46 * (2.0 * std::f32::consts::PI * x).cos(),
            WindowFunction::Blackman => 0.42 - 0.5 * (2.0 * std::f32::consts::PI * x).cos()
                + 0.08 * (4.0 * std::f32::consts::PI * x).cos(),
        };
        weights.push(w);
    }
    let weights_sum = weights.iter().sum();
    WindowWeights { weights, weights_sum }
}
pub fn interpolate(values: &[f32], pos: f32, method: InterpolationMethod) -> f32 {
    if values.is_empty() { return 0.0; }
    let pos = pos.clamp(0.0, (values.len() - 1) as f32);
    let i = pos.floor() as usize;
    let t = pos - i as f32;
    let at = |j: i32| values[j.clamp(0, values.len() as i32 - 1) as usize];
    match method {
        InterpolationMethod::Linear => at(i as i32) * (1.0 - t) + at(i as i32 + 1) * t,
        InterpolationMethod::CatmullRom => {
            let (p0, p1, p2, p3) = (at(i as i32 - 1), at(i as i32), at(i as i32 + 1), at(i as i32 + 2));
            0.5 * (2.0 * p1 + (-p0 + p2) * t + (2.0*p0 - 5.0*p1 + 4.0*p2 - p3) * t * t
                + (-p0 + 3.0*p1 - 3.0*p2 + p3) * t * t * t)
        }
        InterpolationMethod::BSpline => {
            let (p0, p1, p2, p3) = (at(i as i32 - 1), at(i as i32), at(i as i32 + 1), at(i as i32 + 2));
            ((1.0-t).powi(3) * p0 + (3.0*t.powi(3) - 6.0*t*t + 4.0) * p1
                + (-3.0*t.powi(3) + 3.0*t*t + 3.0*t + 1.0) * p2 + t.powi(3) * p3) / 6.0
        }
    }
}
/// Sampler over precomputed per-window cumulative amplitude spectra.
pub struct BSoundFrequencySampler {
    pub key: SamplerKey, pub samples_per_second: i32,
    pub window_stride: usize, pub weights: WindowWeights,
    windows: Vec<Option<Vec<f32>>>, pub samplerate: i32,
}
impl BSoundFrequencySampler {
    pub fn new(key: SamplerKey, samplerate: i32, window_stride: usize) -> Self {
        let weights = window_weights(key.window_function, key.fft_size.max(0) as usize);
        Self { key, samples_per_second: samplerate, window_stride: window_stride.max(1),
            weights, windows: Vec::new(), samplerate }
    }
    pub fn set_window_spectrum(&mut self, window: usize, magnitudes: &[f32]) {
        if window >= self.windows.len() { self.windows.resize_with(window + 1, || None); }
        let mut cum = Vec::with_capacity(magnitudes.len());
        let mut acc = 0.0f32;
        for m in magnitudes { acc += m; cum.push(acc); }
        self.windows[window] = Some(cum);
    }
    fn cumulative_at(&self, window: usize, frequency: f32, method: InterpolationMethod) -> f32 {
        let Some(Some(cum)) = self.windows.get(window) else { return 0.0 };
        if cum.is_empty() || self.samplerate <= 0 { return 0.0; }
        let bin = frequency * self.key.fft_size as f32 / self.samplerate as f32;
        interpolate(cum, bin, method)
    }
    /// Average amplitude in [low, high] Hz at `time` seconds.
    pub fn sample(&self, time: f32, low: f32, high: f32,
                  _time_interp: InterpolationMethod, freq_interp: InterpolationMethod) -> f32 {
        if high <= low { return 0.0; }
        let window = ((time * self.samples_per_second as f32) / self.window_stride as f32)
            .floor().max(0.0) as usize;
        let total = self.cumulative_at(window, high, freq_interp)
            - self.cumulative_at(window, low, freq_interp);
        total / (high - low)
    }
}
pub type SamplerCache = HashMap<SamplerKey, BSoundFrequencySampler>;
#[cfg(test)]
mod tests { use super::*;
    #[test] fn windows_and_sample() {
        let w = window_weights(WindowFunction::Hann, 5);
        assert!(w.weights[2] > 0.99 && w.weights[0].abs() < 1e-6);
        let key = SamplerKey { window_function: WindowFunction::Hann, fft_size: 4, channel: None };
        let mut s = BSoundFrequencySampler::new(key, 4, 4);
        s.set_window_spectrum(0, &[1.0, 1.0, 1.0, 1.0]);
        assert!(s.sample(0.0, 0.0, 2.0, InterpolationMethod::Linear, InterpolationMethod::Linear) > 0.0);
        assert_eq!(interpolate(&[0.0, 2.0], 0.5, InterpolationMethod::Linear), 1.0);
    }
}
