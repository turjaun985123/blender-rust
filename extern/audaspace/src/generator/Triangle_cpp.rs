//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/generator/Triangle.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/generator/Triangle.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;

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

/// Triangle wave sound: frequency plus specs, creates generator readers.
#[derive(Clone, Debug)]
pub struct Triangle { frequency: f32, pub specs: Specs }
impl Triangle {
    pub fn new(frequency: f32, specs: Specs) -> Self {
        Self { frequency: frequency.max(0.0), specs }
    }
    pub fn get_frequency(&self) -> f32 { self.frequency }
    pub fn set_frequency(&mut self, f: f32) { if f >= 0.0 { self.frequency = f; } }
    /// Period in frames.
    pub fn period_frames(&self) -> f64 {
        if self.frequency > 0.0 { self.specs.rate as f64 / self.frequency as f64 }
        else { f64::INFINITY }
    }
    /// Render `frames` frames of the waveform.
    pub fn create_reader(&self, frames: usize) -> Vec<f32> {
        let ch = self.specs.frame_size();
        let mut out = vec![0.0f32; frames * ch];
        for f in 0..frames {
            let phase = (f as f64 * self.frequency as f64
                         / self.specs.rate as f64).fract();
            let value: f32 = { (1.0 - 4.0 * (phase - 0.5).abs()) as f32 };
            for c in 0..ch { out[f * ch + c] = value; }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn triangle_sound() {
        let s = Triangle::new(480.0, Specs::new(48000,2));
        assert_eq!(s.period_frames(), 100.0);
        assert_eq!(s.create_reader(10).len(), 20);
    }
}
