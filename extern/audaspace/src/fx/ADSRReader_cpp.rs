//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/ADSRReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/ADSRReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 115;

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
pub struct AdsrReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    attack: f32, decay: f32, sustain: f32, release: f32,
    state: u8, level: f32, released: bool,
}
impl AdsrReader {
    pub fn new(data: Vec<f32>, specs: Specs, attack: f32, decay: f32, sustain: f32, release: f32) -> Self {
        Self { data, pos: 0, specs,     state: 0, level: 0.0, released: false, attack, decay, sustain: sustain.clamp(0.0,1.0), release, }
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
            
            // ADSR state machine, advanced once per frame (channel 0).
            if channel == 0 {
                let dt = 1.0 / self.specs.rate as f32;
                match self.state {
                    0 => { self.level += dt / self.attack.max(1e-6);
                           if self.level >= 1.0 { self.level = 1.0; self.state = 1; } }
                    1 => { self.level -= dt * (1.0 - self.sustain) / self.decay.max(1e-6);
                           if self.level <= self.sustain { self.level = self.sustain; self.state = 2; } }
                    2 => { if self.released { self.state = 3; } }
                    _ => { self.level -= dt * self.sustain.max(0.001) / self.release.max(1e-6);
                           if self.level < 0.0 { self.level = 0.0; } }
                }
            }
            s *= self.level;

            out[written] = s;
            written += 1; self.pos += 1;
            let _ = (frame, channel);
        }
        written
    }

    pub fn release(&mut self) { self.released = true; if self.state < 3 { self.state = 3; } }
    pub fn level(&self) -> f32 { self.level }
    pub fn state(&self) -> u8 { self.state }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn envelope_rises_then_releases() {
        let mut r = AdsrReader::new(vec![1.0;4800], Specs::new(48000,1), 0.01, 0.01, 0.5, 0.01);
        let mut out=[0.0;4800]; r.read(&mut out);
        assert!(out[4799] > 0.4 && out[4799] < 0.6);
        r.release();
        let mut r2 = AdsrReader::new(vec![1.0;4800], Specs::new(48000,1), 0.001,0.001,0.5,0.01);
        let mut o2=[0.0;2400]; r2.read(&mut o2); r2.release();
        let mut o3=[0.0;2400]; r2.read(&mut o3);
        assert!(o3[2399] < 0.05);
    }
}
