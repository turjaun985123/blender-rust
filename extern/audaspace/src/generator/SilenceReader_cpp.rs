//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/generator/SilenceReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/generator/SilenceReader.cpp";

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

/// Waveform generator reader (infinite length, seekable by phase).
#[derive(Clone, Debug)]
pub struct SilenceReader {
    specs: Specs, position: usize,
    phase: f64,
}
impl SilenceReader {
    pub fn new(specs: Specs) -> Self {
        Self { specs, position: 0,     phase: 0.0,  }
    }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn is_seekable(&self) -> bool { true }
    pub fn get_length(&self) -> usize { usize::MAX }
    pub fn get_position(&self) -> usize { self.position }
    pub fn seek(&mut self, frame: usize) {
        self.position = frame;
        self.phase = 0.0;
    }
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let ch = self.specs.frame_size();
        let frames = out.len() / ch;
        for f in 0..frames {
            let phase = self.phase;
            let value: f32 = { 0.0 };
            for c in 0..ch { out[f * ch + c] = value; }
            
            self.position += 1;
        }
        frames * ch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn silence_is_silent() {
        let mut r = SilenceReader::new(Specs::new(48000,2));
        let mut out=[9.0;8]; assert_eq!(r.read(&mut out),8);
        assert!(out.iter().all(|&v| v == 0.0));
    }
}
