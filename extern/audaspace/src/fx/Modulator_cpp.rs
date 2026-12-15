//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/Modulator.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/Modulator.cpp";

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

/// Ring-modulation effect holding carrier and modulator buffers.
#[derive(Clone, Debug)]
pub struct Modulator { data: Vec<f32>, modulator: Vec<f32>, pub specs: Specs }
impl Modulator {
    pub fn new(data: Vec<f32>, modulator: Vec<f32>, specs: Specs) -> Self {
        Self { data, modulator, specs }
    }
    pub fn create_reader(&self) -> Vec<f32> {
        self.data.iter().zip(self.modulator.iter()).map(|(a, b)| a * b).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn modulator_effect() {
        let m = Modulator::new(vec![2.0], vec![0.25], Specs::default());
        assert_eq!(m.create_reader(), vec![0.5]);
    }
}
