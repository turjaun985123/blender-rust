//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/ADSR.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/ADSR.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 73;

/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Effect parameters; `create_reader` binds them to a source buffer.
#[derive(Clone, Debug)]
pub struct Adsr {
    data: Vec<f32>, specs: Specs,
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
}
impl Adsr {
    pub fn new(data: Vec<f32>, specs: Specs, attack: f32, decay: f32, sustain: f32, release: f32) -> Self {
        assert!(attack >= 0.0 && decay >= 0.0 && release >= 0.0); assert!((0.0..=1.0).contains(&sustain));
        Self { data, specs, attack, decay, sustain, release }
    }
    pub fn get_attack(&self) -> f32 { self.attack }
    pub fn set_attack(&mut self, v: f32) { self.attack = v; }
    pub fn get_decay(&self) -> f32 { self.decay }
    pub fn set_decay(&mut self, v: f32) { self.decay = v; }
    pub fn get_sustain(&self) -> f32 { self.sustain }
    pub fn set_sustain(&mut self, v: f32) { self.sustain = v; }
    pub fn get_release(&self) -> f32 { self.release }
    pub fn set_release(&mut self, v: f32) { self.release = v; }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn create_reader(&self) -> AdsrReader {
        AdsrReader::new(self.data.clone(), self.specs, self.attack, self.decay, self.sustain, self.release)
    }

    /// Total envelope time excluding the sustain hold.
    pub fn envelope_time(&self) -> f32 { self.attack + self.decay + self.release }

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
pub struct AdsrReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    level: f32, state: u8,
}
impl AdsrReader {
    pub fn new(data: Vec<f32>, specs: Specs, attack: f32, decay: f32, sustain: f32, release: f32) -> Self {
        Self { data, pos: 0, specs,     level: 0.0, state: 0, attack, decay, sustain, release, }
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
            
            if channel == 0 {
                let dt = 1.0 / self.specs.rate as f32;
                match self.state {
                    0 => { self.level += dt / self.attack.max(1e-6);
                           if self.level >= 1.0 { self.level = 1.0; self.state = 1; } }
                    1 => { self.level -= dt * (1.0 - self.sustain) / self.decay.max(1e-6);
                           if self.level <= self.sustain { self.level = self.sustain; self.state = 2; } }
                    _ => { self.level = self.sustain; }
                }
            }
            s *= self.level;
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

    #[test] fn adsr_params_and_reader() {
        let e = Adsr::new(vec![1.0;480], Specs::new(48000,1), 0.001, 0.001, 0.5, 0.1);
        assert_eq!(e.get_sustain(), 0.5);
        let mut r = e.create_reader(); let mut out=[0.0;480]; r.read(&mut out);
        assert!(out[479] > 0.4);
    }
}
