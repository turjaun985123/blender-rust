//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/Compressor.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/Compressor.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 71;

/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Effect parameters; `create_reader` binds them to a source buffer.
#[derive(Clone, Debug)]
pub struct Compressor {
    data: Vec<f32>, specs: Specs,
    threshold: f32,
    ratio: f32,
    attack: f32,
    release: f32,
    makeup_gain: f32,
    knee: f32,
}
impl Compressor {
    pub fn new(data: Vec<f32>, specs: Specs, threshold: f32, ratio: f32, attack: f32, release: f32, makeup_gain: f32, knee: f32) -> Self {
        
        Self { data, specs, threshold, ratio, attack, release, makeup_gain, knee }
    }
    pub fn get_threshold(&self) -> f32 { self.threshold }
    pub fn set_threshold(&mut self, v: f32) { self.threshold = v; }
    pub fn get_ratio(&self) -> f32 { self.ratio }
    pub fn set_ratio(&mut self, v: f32) { self.ratio = v; }
    pub fn get_attack(&self) -> f32 { self.attack }
    pub fn set_attack(&mut self, v: f32) { self.attack = v; }
    pub fn get_release(&self) -> f32 { self.release }
    pub fn set_release(&mut self, v: f32) { self.release = v; }
    pub fn get_makeup_gain(&self) -> f32 { self.makeup_gain }
    pub fn set_makeup_gain(&mut self, v: f32) { self.makeup_gain = v; }
    pub fn get_knee(&self) -> f32 { self.knee }
    pub fn set_knee(&mut self, v: f32) { self.knee = v; }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn create_reader(&self) -> CompressorReader {
        CompressorReader::new(self.data.clone(), self.specs, self.threshold, self.ratio, self.attack, self.release, self.makeup_gain, self.knee)
    }

    pub fn get_sidechain(&self) -> bool { false }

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
pub struct CompressorReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    threshold: f32,
    ratio: f32,
    attack: f32,
    release: f32,
    makeup_gain: f32,
    knee: f32,
    gain: f32,
}
impl CompressorReader {
    pub fn new(data: Vec<f32>, specs: Specs, threshold: f32, ratio: f32, attack: f32, release: f32, makeup_gain: f32, knee: f32) -> Self {
        Self { data, pos: 0, specs,     gain: 1.0, threshold, ratio, attack, release, makeup_gain, knee, }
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
            
            let level_db = 20.0 * s.abs().max(1e-9).log10();
            let over = level_db - self.threshold;
            let reduction = if over > 0.0 { over * (1.0/self.ratio.max(1.0) - 1.0) } else { 0.0 };
            let target = 10f32.powf((reduction + self.makeup_gain) / 20.0);
            let time = if target < self.gain { self.attack } else { self.release };
            let coeff = 1.0 - (-1.0/(time.max(1e-6)*self.specs.rate as f32)).exp();
            self.gain += coeff * (target - self.gain);
            s *= self.gain;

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

    #[test] fn compressor_reduces() {
        let e = Compressor::new(vec![1.0;4800], Specs::new(48000,1),
                                -20.0, 4.0, 0.001, 0.1, 0.0, 0.0);
        assert_eq!(e.get_ratio(), 4.0);
        let mut r=e.create_reader(); let mut out=[0.0;4800]; r.read(&mut out);
        assert!(out[4799] < 0.3);
    }
}
