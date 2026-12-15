//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/Reverse.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/Reverse.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 32;

/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Effect parameters; `create_reader` binds them to a source buffer.
#[derive(Clone, Debug)]
pub struct Reverse {
    data: Vec<f32>, specs: Specs,
    enabled: bool,
}
impl Reverse {
    pub fn new(data: Vec<f32>, specs: Specs, enabled: bool) -> Self {
        
        Self { data, specs, enabled }
    }
    pub fn get_enabled(&self) -> bool { self.enabled }
    pub fn set_enabled(&mut self, v: bool) { self.enabled = v; }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn create_reader(&self) -> ReverseReader {
        ReverseReader::new(self.data.clone(), self.specs, self.enabled)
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
pub struct ReverseReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    enabled: bool,

}
impl ReverseReader {
    pub fn new(data: Vec<f32>, specs: Specs, enabled: bool) -> Self {
        Self { data, pos: 0, specs,  enabled, }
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
            
            let frames = self.data.len() / self.specs.frame_size();
            if self.enabled && frames > 0 {
                let src = frames - 1 - frame.min(frames - 1);
                s = self.data[src * self.specs.frame_size() + channel];
            }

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

    #[test] fn reverse_effect() {
        let e = Reverse::new(vec![1.0,2.0,3.0], Specs::new(48000,1), true);
        let mut r=e.create_reader(); let mut out=[0.0;3]; r.read(&mut out);
        assert_eq!(out,[3.0,2.0,1.0]);
    }
}
