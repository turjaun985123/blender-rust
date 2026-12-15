//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/generator/Silence.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/generator/Silence.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 32;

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

/// Silence sound of a given length (or infinite when length is None).
#[derive(Clone, Debug)]
pub struct Silence { pub specs: Specs, length_frames: Option<usize> }
impl Silence {
    pub fn new(specs: Specs, length_frames: Option<usize>) -> Self {
        Self { specs, length_frames }
    }
    pub fn get_length(&self) -> Option<usize> { self.length_frames }
    pub fn create_reader(&self, frames: usize) -> Vec<f32> {
        let n = self.length_frames.map(|l| l.min(frames)).unwrap_or(frames);
        vec![0.0; n * self.specs.frame_size()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn silence_sound() {
        let s = Silence::new(Specs::new(48000,2), Some(10));
        assert_eq!(s.create_reader(100).len(), 20);
    }
}
