//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/ImpulseResponse.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/ImpulseResponse.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 97;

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

/// A measured impulse response, optionally processed (trimmed/normalised).
#[derive(Clone, Debug)]
pub struct ImpulseResponse { data: Vec<f32>, specs: Specs }
impl ImpulseResponse {
    pub fn new(data: Vec<f32>, specs: Specs) -> Self { Self { data, specs } }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn get_length(&self) -> usize { self.data.len() / self.specs.frame_size() }
    pub fn get_channel(&self, channel: usize) -> Vec<f32> {
        self.data.iter().skip(channel).step_by(self.specs.frame_size()).copied().collect()
    }
    pub fn peak(&self) -> f32 { self.data.iter().fold(0.0f32, |m, s| m.max(s.abs())) }
    pub fn energy(&self) -> f32 { self.data.iter().map(|s| s * s).sum() }
    /// Trim leading/trailing silence below `threshold` and normalise peak to 1.
    pub fn process_impulse_response(&mut self, threshold: f32) {
        let ch = self.specs.frame_size();
        let frames = self.get_length();
        let frame_peak = |f: usize| (0..ch)
            .map(|c| self.data[f * ch + c].abs()).fold(0.0f32, f32::max);
        let mut start = 0;
        while start < frames && frame_peak(start) < threshold { start += 1; }
        let mut end = frames;
        while end > start && frame_peak(end - 1) < threshold { end -= 1; }
        self.data = self.data[start * ch..end * ch].to_vec();
        let peak = self.peak();
        if peak > 0.0 { for s in &mut self.data { *s /= peak; } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn trims_and_normalises() {
        let mut ir = ImpulseResponse::new(vec![0.0, 0.001, 0.5, 0.0], Specs::new(48000,1));
        ir.process_impulse_response(0.01);
        assert_eq!(ir.get_length(), 1);
        assert_eq!(ir.peak(), 1.0);
    }
}
