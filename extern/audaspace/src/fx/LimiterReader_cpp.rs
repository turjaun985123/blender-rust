//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/LimiterReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/LimiterReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 139;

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
pub struct LimiterReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    start: f32, end: f32,
}
impl LimiterReader {
    pub fn new(data: Vec<f32>, specs: Specs, start: f32, end: f32) -> Self {
        Self { data, pos: 0, specs,     start: 0.0, end: f32::INFINITY, start, end, }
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
            
            // Keep only [start, end) seconds; silence outside.
            let t = frame as f32 / self.specs.rate as f32;
            if t < self.start || t >= self.end { s = 0.0; }

            out[written] = s;
            written += 1; self.pos += 1;
            let _ = (frame, channel);
        }
        written
    }

    pub fn limited_length(&self) -> usize {
        let frames = self.get_length() as f32;
        let end = (self.end * self.specs.rate as f32).min(frames);
        let start = (self.start * self.specs.rate as f32).min(end);
        (end - start).max(0.0) as usize
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn limits_range() {
        let mut r = LimiterReader::new(vec![1.0;30], Specs::new(10,1), 1.0, 2.0);
        let mut out=[0.0;30]; r.read(&mut out);
        assert_eq!(out[0],0.0); assert_eq!(out[15],1.0); assert_eq!(out[25],0.0);
        assert_eq!(r.limited_length(),10);
    }
}
