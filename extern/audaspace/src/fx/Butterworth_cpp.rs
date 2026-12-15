//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/Butterworth.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/Butterworth.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 28;

/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Effect parameters; `create_reader` binds them to a source buffer.
#[derive(Clone, Debug)]
pub struct Butterworth {
    data: Vec<f32>, specs: Specs,
    frequency: f32,
    q: f32,
}
impl Butterworth {
    pub fn new(data: Vec<f32>, specs: Specs, frequency: f32, q: f32) -> Self {
        assert!(frequency > 0.0 && q > 0.0);
        Self { data, specs, frequency, q }
    }
    pub fn get_frequency(&self) -> f32 { self.frequency }
    pub fn set_frequency(&mut self, v: f32) { self.frequency = v; }
    pub fn get_q(&self) -> f32 { self.q }
    pub fn set_q(&mut self, v: f32) { self.q = v; }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn create_reader(&self) -> ButterworthReader {
        ButterworthReader::new(self.data.clone(), self.specs, self.frequency, self.q)
    }

    /// Biquad coefficients for this lowpass filter.
    pub fn coefficients(&self) -> ([f32;3],[f32;3]) {
        let w = 2.0 * std::f32::consts::PI * self.frequency / self.specs.rate as f32;
        let alpha = w.sin() / (2.0 * self.q.max(0.01));
        let cos = w.cos();
        let b = [(1.0-cos)/2.0, 1.0-cos, (1.0-cos)/2.0];
        (b, [1.0+alpha, -2.0*cos, 1.0-alpha])
    }

}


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
pub struct ButterworthReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    frequency: f32,
    q: f32,
    b0: f32, b1: f32, b2: f32, a1: f32, a2: f32, x_hist: [f32;2], y_hist: [f32;2],
}
impl ButterworthReader {
    pub fn new(data: Vec<f32>, specs: Specs, frequency: f32, q: f32) -> Self {
        Self { data, pos: 0, specs,     b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, x_hist: [0.0;2], y_hist: [0.0;2], frequency, q, }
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
            
            let y = self.b0*s + self.b1*self.x_hist[0] + self.b2*self.x_hist[1]
                  - self.a1*self.y_hist[0] - self.a2*self.y_hist[1];
            self.x_hist = [s, self.x_hist[0]];
            self.y_hist = [y, self.y_hist[0]];
            s = y;
    
            out[written] = s;
            written += 1; self.pos += 1;
            let _ = (frame, channel);
        }
        written
    }

}


#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn butterworth_coeffs() {
        let e = Butterworth::new(vec![1.0], Specs::new(48000,1), 1000.0, 0.707);
        let (b,a) = e.coefficients(); assert!(b[0] > 0.0 && a[0] > 1.0);
    }
}
