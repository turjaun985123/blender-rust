//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/ReverseReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/ReverseReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 88;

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

/// Reader playing its source backwards, frame by frame.
#[derive(Clone, Debug)]
pub struct ReverseReader { data: Vec<f32>, pos: usize, specs: Specs }
impl ReverseReader {
    pub fn new(data: Vec<f32>, specs: Specs) -> Self {
        Self { data, pos: 0, specs }
    }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn get_length(&self) -> usize { self.data.len() / self.specs.frame_size() }
    pub fn get_position(&self) -> usize { self.pos / self.specs.frame_size() }
    pub fn seek(&mut self, frame: usize) {
        self.pos = (frame * self.specs.frame_size()).min(self.data.len());
    }
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let ch = self.specs.frame_size();
        let frames = self.get_length();
        let mut written = 0;
        while written + ch <= out.len() && self.get_position() < frames {
            let src_frame = frames - 1 - self.get_position();
            out[written..written + ch]
                .copy_from_slice(&self.data[src_frame * ch..(src_frame + 1) * ch]);
            written += ch;
            self.pos += ch;
        }
        written
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn reverses_frames() {
        let mut r = ReverseReader::new(vec![1.0,10.0,2.0,20.0], Specs::new(48000,2));
        let mut out=[0.0;4]; r.read(&mut out);
        assert_eq!(out,[2.0,20.0,1.0,10.0]);
    }
}
