//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/MutableReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/MutableReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 64;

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
pub struct MutableReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    gain: f32,
}
impl MutableReader {
    pub fn new(data: Vec<f32>, specs: Specs) -> Self {
        Self { data, pos: 0, specs,     gain: 1.0,  }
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
            s *= self.gain;
            out[written] = s;
            written += 1; self.pos += 1;
            let _ = (frame, channel);
        }
        written
    }

    /// Swap the underlying source mid-playback, keeping position.
    pub fn set_data(&mut self, data: Vec<f32>) {
        self.data = data;
        self.pos = self.pos.min(self.data.len());
    }
    pub fn set_gain(&mut self, g: f32) { self.gain = g; }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn mutable_source() {
        let mut r = MutableReader::new(vec![1.0,1.0], Specs::new(48000,1));
        let mut out=[0.0;1]; r.read(&mut out);
        r.set_data(vec![2.0,2.0]);
        r.read(&mut out); assert_eq!(out,[2.0]);
    }
}
