//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/PeakDetectorReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/PeakDetectorReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 69;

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
pub struct PeakDetectorReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    peak: f32,
}
impl PeakDetectorReader {
    pub fn new(data: Vec<f32>, specs: Specs) -> Self {
        Self { data, pos: 0, specs,     peak: 0.0,  }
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
            if s.abs() > self.peak { self.peak = s.abs(); }
            out[written] = s;
            written += 1; self.pos += 1;
            let _ = (frame, channel);
        }
        written
    }

    pub fn peak(&self) -> f32 { self.peak }
    pub fn reset_peak(&mut self) { self.peak = 0.0; }
    pub fn peak_db(&self) -> f32 { 20.0 * self.peak.max(1e-9).log10() }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn detects_peak() {
        let mut r = PeakDetectorReader::new(vec![0.1,-0.8,0.3], Specs::new(48000,1));
        let mut out=[0.0;3]; r.read(&mut out);
        assert_eq!(r.peak(),0.8);
        r.reset_peak(); assert_eq!(r.peak(),0.0);
    }
}
