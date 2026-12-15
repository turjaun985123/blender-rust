//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/BinauralSound.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/BinauralSound.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 60;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: HRTF set storage by angle not ported; source position and reader creation ported";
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

/// Binaural sound: mono source plus azimuth/elevation for HRTF rendering.
#[derive(Clone, Debug)]
pub struct BinauralSound {
    data: Vec<f32>, pub specs: Specs,
    azimuth: f32, elevation: f32, hrtf_count: usize,
}
impl BinauralSound {
    pub fn new(data: Vec<f32>, specs: Specs) -> Self {
        Self { data, specs, azimuth: 0.0, elevation: 0.0, hrtf_count: 0 }
    }
    pub fn set_source(&mut self, azimuth_deg: f32, elevation_deg: f32) {
        self.azimuth = azimuth_deg.rem_euclid(360.0);
        self.elevation = elevation_deg.clamp(-90.0, 90.0);
    }
    pub fn get_source(&self) -> (f32, f32) { (self.azimuth, self.elevation) }
    pub fn set_hrtfs(&mut self, count: usize) { self.hrtf_count = count; }
    pub fn get_hrtfs(&self) -> usize { self.hrtf_count }
    /// Interaural level difference approximation: sine of azimuth.
    pub fn ear_gains(&self) -> (f32, f32) {
        let pan = (self.azimuth.to_radians()).sin().clamp(-1.0, 1.0);
        let angle = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
        (angle.cos(), angle.sin())
    }
    /// Create a stereo reader with simple ear gains applied.
    pub fn create_reader(&self) -> Vec<f32> {
        let (l, r) = self.ear_gains();
        let mut out = Vec::with_capacity(self.data.len() * 2);
        for &s in &self.data { out.push(s * l); out.push(s * r); }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn binaural_gains() {
        let mut b = BinauralSound::new(vec![1.0], Specs::new(48000,1));
        b.set_source(90.0, 0.0);
        let (l, r) = b.ear_gains();
        assert!(r > l);
        assert_eq!(b.create_reader().len(), 2);
    }
}
