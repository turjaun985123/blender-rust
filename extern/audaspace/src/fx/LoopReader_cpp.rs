//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/LoopReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/LoopReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 91;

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

/// Reader repeating its source a fixed number of times (-1 = forever).
#[derive(Clone, Debug)]
pub struct LoopReader {
    data: Vec<f32>, pos: usize, specs: Specs, loops_left: i32, total_loops: i32,
}
impl LoopReader {
    pub fn new(data: Vec<f32>, specs: Specs, loop_count: i32) -> Self {
        Self { data, pos: 0, specs, loops_left: loop_count, total_loops: loop_count }
    }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn is_seekable(&self) -> bool { self.total_loops >= 0 }
    pub fn get_length(&self) -> usize {
        if self.total_loops < 0 { usize::MAX }
        else { (self.data.len() / self.specs.frame_size()) * (self.total_loops as usize + 1) }
    }
    pub fn get_position(&self) -> usize { self.pos / self.specs.frame_size() }
    pub fn seek(&mut self, frame: usize) {
        let frame_len = (self.data.len() / self.specs.frame_size()).max(1);
        self.pos = (frame % frame_len) * self.specs.frame_size();
        if self.total_loops >= 0 {
            self.loops_left = self.total_loops - (frame / frame_len) as i32;
        }
    }
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        if self.data.is_empty() { return 0; }
        let mut written = 0;
        while written < out.len() {
            if self.pos >= self.data.len() {
                if self.loops_left == 0 { break; }
                if self.loops_left > 0 { self.loops_left -= 1; }
                self.pos = 0;
            }
            out[written] = self.data[self.pos];
            written += 1; self.pos += 1;
        }
        written
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn loops_twice() {
        let mut r = LoopReader::new(vec![1.0,2.0], Specs::new(48000,1), 1);
        let mut out=[0.0;6]; assert_eq!(r.read(&mut out),4);
        assert_eq!(&out[..4],[1.0,2.0,1.0,2.0]);
        assert_eq!(r.get_length(),4);
    }
}
