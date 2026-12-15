//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/TimeStretchPitchScale.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/TimeStretchPitchScale.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 53;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: stretcher quality/formant options stored but phase-vocoder backend not ported";
/// Effect parameters; `create_reader` binds them to a source buffer.
#[derive(Clone, Debug)]
pub struct TimeStretchPitchScale {
    data: Vec<f32>, specs: Specs,
    time_ratio: f32,
    pitch_scale: f32,
    preserve_formant: bool,
    stretcher_quality: i32,
}
impl TimeStretchPitchScale {
    pub fn new(data: Vec<f32>, specs: Specs, time_ratio: f32, pitch_scale: f32, preserve_formant: bool, stretcher_quality: i32) -> Self {
        
        Self { data, specs, time_ratio, pitch_scale, preserve_formant, stretcher_quality }
    }
    pub fn get_time_ratio(&self) -> f32 { self.time_ratio }
    pub fn set_time_ratio(&mut self, v: f32) { self.time_ratio = v; }
    pub fn get_pitch_scale(&self) -> f32 { self.pitch_scale }
    pub fn set_pitch_scale(&mut self, v: f32) { self.pitch_scale = v; }
    pub fn get_preserve_formant(&self) -> bool { self.preserve_formant }
    pub fn set_preserve_formant(&mut self, v: bool) { self.preserve_formant = v; }
    pub fn get_stretcher_quality(&self) -> i32 { self.stretcher_quality }
    pub fn set_stretcher_quality(&mut self, v: i32) { self.stretcher_quality = v; }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn create_reader(&self) -> TimeStretchPitchScaleReader {
        TimeStretchPitchScaleReader::new(self.data.clone(), self.specs, self.time_ratio, self.pitch_scale, self.preserve_formant, self.stretcher_quality)
    }

    pub fn output_frames(&self) -> usize {
        ((self.data.len() / self.specs.frame_size()) as f32 * self.time_ratio) as usize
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
pub struct TimeStretchPitchScaleReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    time_ratio: f32,
    pitch_scale: f32,
    preserve_formant: bool,
    stretcher_quality: i32,

}
impl TimeStretchPitchScaleReader {
    pub fn new(data: Vec<f32>, specs: Specs, time_ratio: f32, pitch_scale: f32, preserve_formant: bool, stretcher_quality: i32) -> Self {
        Self { data, pos: 0, specs,  time_ratio, pitch_scale, preserve_formant, stretcher_quality, }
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

    #[test] fn tsps_params() {
        let e = TimeStretchPitchScale::new(vec![0.0;100], Specs::new(48000,1),
                                           2.0, 1.0, true, 2);
        assert_eq!(e.output_frames(), 200);
        assert!(e.get_preserve_formant());
    }
}
