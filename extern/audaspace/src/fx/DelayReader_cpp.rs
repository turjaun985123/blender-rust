//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/DelayReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/DelayReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 87;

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

/// Reader that prepends silence: output is delayed by `delay` seconds.
#[derive(Clone, Debug)]
pub struct DelayReader {
    data: Vec<f32>, pos: i64, specs: Specs, delay_frames: usize,
}
impl DelayReader {
    pub fn new(data: Vec<f32>, specs: Specs, delay_seconds: f32) -> Self {
        let delay_frames = (delay_seconds.max(0.0) * specs.rate as f32) as usize;
        Self { data, pos: -(delay_frames as i64), specs, delay_frames }
    }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn get_length(&self) -> usize {
        self.delay_frames + self.data.len() / self.specs.frame_size()
    }
    pub fn get_position(&self) -> usize { (self.pos + self.delay_frames as i64).max(0) as usize }
    pub fn seek(&mut self, frame: usize) {
        self.pos = frame as i64 - self.delay_frames as i64;
    }
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let ch = self.specs.frame_size();
        let mut written = 0;
        while written < out.len() {
            if self.pos < 0 {
                out[written] = 0.0;
                if written % ch == ch - 1 { self.pos += 1; }
                written += 1;
            } else {
                let idx = self.pos as usize * ch + written % ch;
                if idx >= self.data.len() { break; }
                out[written] = self.data[idx];
                if written % ch == ch - 1 { self.pos += 1; }
                written += 1;
            }
        }
        written
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn delays_output() {
        let mut r = DelayReader::new(vec![1.0,2.0], Specs::new(10,1), 0.2);
        let mut out=[9.0;4]; assert_eq!(r.read(&mut out),4);
        assert_eq!(out,[0.0,0.0,1.0,2.0]);
        assert_eq!(r.get_length(),4);
    }
}
