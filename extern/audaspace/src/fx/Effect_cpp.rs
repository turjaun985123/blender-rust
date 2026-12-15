//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/Effect.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/Effect.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;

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

/// Base effect: wraps a source sound (buffer + specs) for readers.
#[derive(Clone, Debug)]
pub struct Effect { data: Vec<f32>, specs: Specs }
impl Effect {
    pub fn new(data: Vec<f32>, specs: Specs) -> Self { Self { data, specs } }
    pub fn get_sound(&self) -> &[f32] { &self.data }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn length_frames(&self) -> usize { self.data.len() / self.specs.frame_size() }
    pub fn duration_seconds(&self) -> f64 {
        self.length_frames() as f64 / self.specs.rate as f64
    }
    /// Identity reader data (subclasses transform it).
    pub fn create_reader(&self) -> Vec<f32> { self.data.clone() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn base_effect() {
        let e = Effect::new(vec![0.0;96000], Specs::new(48000,2));
        assert_eq!(e.duration_seconds(), 1.0);
        assert_eq!(e.create_reader().len(), 96000);
    }
}
