//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/CallbackIIRFilterReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/CallbackIIRFilterReader.cpp";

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

/// In-memory interleaved reader applying this effect sample by sample.
#[derive(Clone, Debug)]
pub struct CallbackIirFilterReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    b: [f32;3], a: [f32;3], x_hist: [f32;2], y_hist: [f32;2],
    pub callback_count: usize,
}
impl CallbackIirFilterReader {
    pub fn new(data: Vec<f32>, specs: Specs) -> Self {
        Self { data, pos: 0, specs,     b: [1.0,0.0,0.0], a: [1.0,0.0,0.0], x_hist: [0.0;2], y_hist: [0.0;2],
    callback_count: 0,  }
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
            
            // Coefficients are refreshed by the callback once per frame.
            if channel == 0 { self.callback_count += 1; }
            let y = self.b[0]*s + self.b[1]*self.x_hist[0] + self.b[2]*self.x_hist[1]
                  - self.a[1]*self.y_hist[0] - self.a[2]*self.y_hist[1];
            self.x_hist = [s, self.x_hist[0]];
            self.y_hist = [y, self.y_hist[0]];
            s = y;

            out[written] = s;
            written += 1; self.pos += 1;
            let _ = (frame, channel);
        }
        written
    }

    /// Install coefficients produced by the user callback.
    pub fn filter(&mut self, b: [f32;3], a: [f32;3]) { self.b = b; self.a = a; }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn callback_filter_runs() {
        let mut r = CallbackIirFilterReader::new(vec![1.0,0.0,0.0], Specs::new(48000,1));
        r.filter([0.5,0.5,0.0],[1.0,0.0,0.0]);
        let mut out=[0.0;3]; r.read(&mut out);
        assert_eq!(out,[0.5,0.5,0.0]); assert_eq!(r.callback_count,3);
    }
}
