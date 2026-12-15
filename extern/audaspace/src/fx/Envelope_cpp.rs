//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/Envelope.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/Envelope.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 71;

/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Effect parameters; `create_reader` binds them to a source buffer.
#[derive(Clone, Debug)]
pub struct Envelope {
    data: Vec<f32>, specs: Specs,
    attack: f32,
    release: f32,
    threshold: f32,
}
impl Envelope {
    pub fn new(data: Vec<f32>, specs: Specs, attack: f32, release: f32, threshold: f32) -> Self {
        
        Self { data, specs, attack, release, threshold }
    }
    pub fn get_attack(&self) -> f32 { self.attack }
    pub fn set_attack(&mut self, v: f32) { self.attack = v; }
    pub fn get_release(&self) -> f32 { self.release }
    pub fn set_release(&mut self, v: f32) { self.release = v; }
    pub fn get_threshold(&self) -> f32 { self.threshold }
    pub fn set_threshold(&mut self, v: f32) { self.threshold = v; }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn create_reader(&self) -> EnvelopeReader {
        EnvelopeReader::new(self.data.clone(), self.specs, self.attack, self.release, self.threshold)
    }

    /// One envelope-filter step.
    pub fn envelope_filter(level: f32, sample: f32, coeff: f32) -> f32 {
        level + coeff.clamp(0.0,1.0) * (sample.abs() - level)
    }
    pub fn end_envelope_filter(level: f32) -> bool { level < 1e-6 }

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
pub struct EnvelopeReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    attack: f32,
    release: f32,
    threshold: f32,
    level: f32,
}
impl EnvelopeReader {
    pub fn new(data: Vec<f32>, specs: Specs, attack: f32, release: f32, threshold: f32) -> Self {
        Self { data, pos: 0, specs,     level: 0.0, attack, release, threshold, }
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
            
            // Envelope follower: fast attack, slow release; gates below threshold.
            let coeff = if s.abs() > self.level { self.attack } else { self.release };
            self.level += coeff.clamp(0.0,1.0) * (s.abs() - self.level);
            s = if self.level >= self.threshold { s } else { 0.0 };

            out[written] = s;
            written += 1; self.pos += 1;
            let _ = (frame, channel);
        }
        written
    }

}


/// Parameters bundle mirroring the original EnvelopeParameters struct.
#[derive(Clone, Copy, Debug)]
pub struct EnvelopeParameters { pub attack: f32, pub release: f32, pub threshold: f32 }

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn envelope_gates_quiet() {
        let e = Envelope::new(vec![0.001;10], Specs::new(48000,1), 0.5, 0.1, 0.1);
        let mut r=e.create_reader(); let mut out=[9.0;10]; r.read(&mut out);
        assert!(out.iter().all(|&v| v == 0.0));
        assert!(Envelope::end_envelope_filter(0.0));
    }
}
