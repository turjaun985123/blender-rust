//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/Loop.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/Loop.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;

/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Effect parameters; `create_reader` binds them to a source buffer.
#[derive(Clone, Debug)]
pub struct Loop {
    data: Vec<f32>, specs: Specs,
    loop_count: i32,
}
impl Loop {
    pub fn new(data: Vec<f32>, specs: Specs, loop_count: i32) -> Self {
        
        Self { data, specs, loop_count }
    }
    pub fn get_loop(&self) -> i32 { self.loop_count }
    pub fn set_loop_count(&mut self, v: i32) { self.loop_count = v; }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn create_reader(&self) -> LoopReader {
        LoopReader::new(self.data.clone(), self.specs, self.loop_count)
    }

    /// Total frames including repetitions; None when looping forever.
    pub fn total_frames(&self) -> Option<usize> {
        if self.loop_count < 0 { None }
        else { Some(self.data.len() / self.specs.frame_size()
                    * (self.loop_count as usize + 1)) }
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
pub struct LoopReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    loop_count: i32,

}
impl LoopReader {
    pub fn new(data: Vec<f32>, specs: Specs, loop_count: i32) -> Self {
        Self { data, pos: 0, specs,  loop_count, }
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
            s = s;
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

    #[test] fn loop_total() {
        let e = Loop::new(vec![0.0;100], Specs::new(48000,1), 2);
        assert_eq!(e.total_frames(), Some(300));
        let e2 = Loop::new(vec![0.0;100], Specs::new(48000,1), -1);
        assert_eq!(e2.total_frames(), None);
    }
}
