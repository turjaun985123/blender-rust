//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/PitchReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/PitchReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 44;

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

/// Pitch reader: resamples by linear interpolation at `pitch` rate.
#[derive(Clone, Debug)]
pub struct PitchReader {
    data: Vec<f32>, pos: f64, specs: Specs, pitch: f32,
}
impl PitchReader {
    pub fn new(data: Vec<f32>, specs: Specs, pitch: f32) -> Self {
        Self { data, pos: 0.0, specs, pitch: pitch.max(0.01) }
    }
    pub fn get_pitch(&self) -> f32 { self.pitch }
    pub fn set_pitch(&mut self, p: f32) { if p > 0.0 { self.pitch = p; } }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn get_length(&self) -> usize {
        ((self.data.len() / self.specs.frame_size()) as f64 / self.pitch as f64) as usize
    }
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let ch = self.specs.frame_size();
        let frames = self.data.len() / ch;
        let mut written = 0;
        while written + ch <= out.len() && self.pos < frames as f64 {
            let idx = self.pos as usize;
            let frac = (self.pos - idx as f64) as f32;
            for c in 0..ch {
                let a = self.data[idx * ch + c];
                let b = if idx + 1 < frames { self.data[(idx + 1) * ch + c] } else { a };
                out[written + c] = a + (b - a) * frac;
            }
            written += ch;
            self.pos += self.pitch as f64;
        }
        written
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn pitch_doubles_speed() {
        let mut r = PitchReader::new(vec![0.0,1.0,2.0,3.0], Specs::new(48000,1), 2.0);
        let mut out=[9.0;4]; assert_eq!(r.read(&mut out),2);
        assert_eq!(&out[..2],[0.0,2.0]);
        assert_eq!(r.get_length(),2);
    }
}
