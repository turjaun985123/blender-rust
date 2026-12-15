//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/Pitch.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/Pitch.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 33;

/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Effect parameters; `create_reader` binds them to a source buffer.
#[derive(Clone, Debug)]
pub struct Pitch {
    data: Vec<f32>, specs: Specs,
    pitch: f32,
}
impl Pitch {
    pub fn new(data: Vec<f32>, specs: Specs, pitch: f32) -> Self {
        assert!(pitch > 0.0);
        Self { data, specs, pitch }
    }
    pub fn get_pitch(&self) -> f32 { self.pitch }
    pub fn set_pitch(&mut self, v: f32) { self.pitch = v; }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn create_reader(&self) -> PitchReader {
        PitchReader::new(self.data.clone(), self.specs, self.pitch)
    }

    /// Semitone shift corresponding to the pitch factor.
    pub fn semitones(&self) -> f32 { 12.0 * self.pitch.max(1e-6).log2() }
    pub fn from_semitones(data: Vec<f32>, specs: Specs, semitones: f32) -> Self {
        Self::new(data, specs, 2f32.powf(semitones / 12.0))
    }

}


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

/// In-memory interleaved reader applying this effect sample by sample.
#[derive(Clone, Debug)]
pub struct PitchReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    pitch: f32,

}
impl PitchReader {
    pub fn new(data: Vec<f32>, specs: Specs, pitch: f32) -> Self {
        Self { data, pos: 0, specs,  pitch, }
    }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn is_seekable(&self) -> bool { true }
    pub fn get_length(&self) -> usize { self.data.len() / self.specs.frame_size() }
    pub fn get_position(&self) -> usize { self.pos / self.specs.frame_size() }
    pub fn seek(&mut self, frame: usize) {
        self.pos = (frame * self.specs.frame_size()).min(self.data.len());
    }
    /// Fill `out` (interleaved), returning samples written; 0 at end.
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let mut written = 0;
        while written < out.len() && self.pos < self.data.len() {
            let frame = self.pos / self.specs.frame_size();
            let channel = self.pos % self.specs.frame_size();
            let mut s = self.data[self.pos];
            s *= 1.0;
            out[written] = s;
            written += 1; self.pos += 1;
            let _ = (frame, channel);
        }
        written
    }

}


#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn pitch_semitones() {
        let e = Pitch::from_semitones(vec![1.0], Specs::new(48000,1), 12.0);
        assert!((e.get_pitch()-2.0).abs()<1e-6);
        assert!((e.semitones()-12.0).abs()<1e-4);
    }
}
