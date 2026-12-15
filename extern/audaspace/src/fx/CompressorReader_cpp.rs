//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/CompressorReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/CompressorReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 192;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: sidechain reader input not ported; threshold/ratio/knee gain computer with attack/release smoothing ported";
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

pub fn linear_to_db(v: f32) -> f32 { 20.0 * v.max(1e-9).log10() }
pub fn db_to_linear(db: f32) -> f32 { 10f32.powf(db / 20.0) }
/// Dynamics compressor reader.
#[derive(Clone, Debug)]
pub struct CompressorReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    pub threshold_db: f32, pub ratio: f32, pub attack: f32,
    pub release: f32, pub makeup_db: f32, pub knee_db: f32,
    gain: f32,
}
impl CompressorReader {
    pub fn new(data: Vec<f32>, specs: Specs, threshold_db: f32, ratio: f32,
               attack: f32, release: f32, makeup_db: f32, knee_db: f32) -> Self {
        Self { data, pos: 0, specs, threshold_db, ratio: ratio.max(1.0),
               attack, release, makeup_db, knee_db: knee_db.max(0.0), gain: 1.0 }
    }
    /// Static gain reduction (dB, <= 0) for an input level in dB.
    pub fn gain_reduction_db(&self, level_db: f32) -> f32 {
        let over = level_db - self.threshold_db;
        let slope = 1.0 / self.ratio - 1.0;
        if self.knee_db > 0.0 && over.abs() < self.knee_db / 2.0 {
            // Soft knee: quadratic interpolation around the threshold.
            slope * (over + self.knee_db / 2.0).powi(2) / (2.0 * self.knee_db)
        } else if over > 0.0 { slope * over } else { 0.0 }
    }
    pub fn is_seekable(&self) -> bool { true }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn seek(&mut self, frame: usize) {
        self.pos = (frame * self.specs.frame_size()).min(self.data.len());
        self.gain = 1.0;
    }
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let mut written = 0;
        while written < out.len() && self.pos < self.data.len() {
            let s = self.data[self.pos];
            let target = db_to_linear(self.gain_reduction_db(linear_to_db(s.abs()))
                                      + self.makeup_db);
            // Attack when gain must fall, release when it recovers.
            let time = if target < self.gain { self.attack } else { self.release };
            let coeff = 1.0 - (-1.0 / (time.max(1e-6) * self.specs.rate as f32)).exp();
            self.gain += coeff * (target - self.gain);
            out[written] = s * self.gain;
            written += 1; self.pos += 1;
        }
        written
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn compresses_loud_signal() {
        assert!((linear_to_db(1.0)).abs() < 1e-6);
        assert!((db_to_linear(-6.0) - 0.501).abs() < 0.01);
        let mut r = CompressorReader::new(vec![1.0;4800], Specs::new(48000,1),
                                          -20.0, 4.0, 0.001, 0.1, 0.0, 0.0);
        let mut out=[0.0;4800]; r.read(&mut out);
        // 20 dB over threshold at 4:1 -> 15 dB reduction -> ~0.18.
        assert!(out[4799] > 0.1 && out[4799] < 0.3);
    }
}
