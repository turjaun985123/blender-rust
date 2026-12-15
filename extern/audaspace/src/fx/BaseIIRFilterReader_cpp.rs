//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/BaseIIRFilterReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/BaseIIRFilterReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 125;

/// Conversion status of this file.
pub const STATUS: &str = "written";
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

/// In-memory interleaved reader applying this effect sample by sample.
#[derive(Clone, Debug)]
pub struct BaseIirFilterReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    b: [f32; 3], a: [f32; 3], x_hist: Vec<[f32; 2]>, y_hist: Vec<[f32; 2]>,
}
impl BaseIirFilterReader {
    pub fn new(data: Vec<f32>, specs: Specs) -> Self {
        Self { data, pos: 0, specs,     b: [1.0,0.0,0.0], a: [1.0,0.0,0.0],
    x_hist: vec![[0.0;2]; 8], y_hist: vec![[0.0;2]; 8],  }
    }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn is_seekable(&self) -> bool { true }
    pub fn get_length(&self) -> usize { self.data.len() / self.specs.frame_size() }
    pub fn get_position(&self) -> usize { self.pos / self.specs.frame_size() }
    pub fn seek(&mut self, frame: usize) {
        self.pos = (frame * self.specs.frame_size()).min(self.data.len());
    }
    /// Fill `out` (interleaved), returning samples written; 0 at end.
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let mut written = 0;
        while written < out.len() && self.pos < self.data.len() {
            let frame = self.pos / self.specs.frame_size();
            let channel = self.pos % self.specs.frame_size();
            let mut s = self.data[self.pos];
            
            let ch = channel % 8;
            let y = self.b[0]*s + self.b[1]*self.x_hist[ch][0] + self.b[2]*self.x_hist[ch][1]
                  - self.a[1]*self.y_hist[ch][0] - self.a[2]*self.y_hist[ch][1];
            self.x_hist[ch] = [s, self.x_hist[ch][0]];
            self.y_hist[ch] = [y, self.y_hist[ch][0]];
            s = y;

            out[written] = s;
            written += 1; self.pos += 1;
            let _ = (frame, channel);
        }
        written
    }

    pub fn set_coefficients(&mut self, b: [f32;3], a: [f32;3]) {
        // Normalise by a[0] like the original coefficient setup.
        let inv = if a[0] != 0.0 { 1.0 / a[0] } else { 1.0 };
        self.b = [b[0]*inv, b[1]*inv, b[2]*inv];
        self.a = [1.0, a[1]*inv, a[2]*inv];
    }
    pub fn coefficients(&self) -> ([f32;3],[f32;3]) { (self.b, self.a) }
    pub fn reset(&mut self) {
        for h in &mut self.x_hist { *h = [0.0;2]; }
        for h in &mut self.y_hist { *h = [0.0;2]; }
    }

}

/// Biquad coefficient calculators (RBJ cookbook form used by audaspace).
pub fn lowpass_coefficients(rate: u32, frequency: f32, q: f32) -> ([f32;3],[f32;3]) {
    let w = 2.0 * std::f32::consts::PI * frequency / rate as f32;
    let alpha = w.sin() / (2.0 * q.max(0.01));
    let cos = w.cos();
    ([(1.0-cos)/2.0, 1.0-cos, (1.0-cos)/2.0], [1.0+alpha, -2.0*cos, 1.0-alpha])
}
pub fn highpass_coefficients(rate: u32, frequency: f32, q: f32) -> ([f32;3],[f32;3]) {
    let w = 2.0 * std::f32::consts::PI * frequency / rate as f32;
    let alpha = w.sin() / (2.0 * q.max(0.01));
    let cos = w.cos();
    ([(1.0+cos)/2.0, -(1.0+cos), (1.0+cos)/2.0], [1.0+alpha, -2.0*cos, 1.0-alpha])
}
impl BaseIirFilterReader {
    /// Recompute coefficients after a sample-rate change.
    pub fn sample_rate_changed(&mut self, rate: u32, frequency: f32, q: f32, highpass: bool) {
        self.specs.rate = rate;
        let (b,a) = if highpass { highpass_coefficients(rate,frequency,q) }
                    else { lowpass_coefficients(rate,frequency,q) };
        self.set_coefficients(b,a);
    }
    /// History lengths in samples (2 taps each for a biquad).
    pub fn set_lengths(&self) -> (usize, usize) { (2, 2) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn lowpass_attenuates_step() {
        let mut r = BaseIirFilterReader::new(vec![1.0;4800], Specs::new(48000,1));
        r.sample_rate_changed(48000, 100.0, 0.707, false);
        let mut out=[0.0;4800]; r.read(&mut out);
        assert!(out[0] < 0.01 && out[4799] > 0.9);
    }
}
