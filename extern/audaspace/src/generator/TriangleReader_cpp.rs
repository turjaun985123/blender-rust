//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/generator/TriangleReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/generator/TriangleReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 83;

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

/// Waveform generator reader (infinite length, seekable by phase).
#[derive(Clone, Debug)]
pub struct TriangleReader {
    specs: Specs, position: usize,
    frequency: f32, phase: f64,
}
impl TriangleReader {
    pub fn new(specs: Specs, frequency: f32) -> Self {
        Self { specs, position: 0,     phase: 0.0, frequency, }
    }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn is_seekable(&self) -> bool { true }
    pub fn get_length(&self) -> usize { usize::MAX }
    pub fn get_position(&self) -> usize { self.position }
    pub fn seek(&mut self, frame: usize) {
        self.position = frame;
        self.phase = (frame as f64 * self.frequency as f64 / self.specs.rate as f64).fract();
    }

    pub fn set_frequency(&mut self, f: f32) { if f > 0.0 { self.frequency = f; } }
    pub fn get_frequency(&self) -> f32 { self.frequency }
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let ch = self.specs.frame_size();
        let frames = out.len() / ch;
        for f in 0..frames {
            let phase = self.phase;
            let value: f32 = { (1.0 - 4.0 * (phase - 0.5).abs()) as f32 };
            for c in 0..ch { out[f * ch + c] = value; }
            self.phase = (self.phase + self.frequency as f64 / self.specs.rate as f64).fract();
            self.position += 1;
        }
        frames * ch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn triangle_generates() {
        let mut r = TriangleReader::new(Specs::new(48000,1), 480.0);
        let mut out=[0.0;100]; assert_eq!(r.read(&mut out),100);
        assert!(out.iter().all(|v| v.abs() <= 1.0));
        r.seek(0); assert_eq!(r.get_position(),0);
    }
}
