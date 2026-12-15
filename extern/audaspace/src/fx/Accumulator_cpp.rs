//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/Accumulator.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/Accumulator.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 54;

/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Effect parameters; `create_reader` binds them to a source buffer.
#[derive(Clone, Debug)]
pub struct Accumulator {
    data: Vec<f32>, specs: Specs,
    additive: bool,
}
impl Accumulator {
    pub fn new(data: Vec<f32>, specs: Specs, additive: bool) -> Self {
        
        Self { data, specs, additive }
    }
    pub fn get_additive(&self) -> bool { self.additive }
    pub fn set_additive(&mut self, v: bool) { self.additive = v; }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn create_reader(&self) -> AccumulatorReader {
        AccumulatorReader::new(self.data.clone(), self.specs, self.additive)
    }

    /// The accumulator filter function applied to one sample.
    pub fn accumulator_filter(sum: f32, sample: f32) -> f32 { sum + sample }
    pub fn accumulator_filter_additive(sum: f32, sample: f32) -> f32 { sum + 2.0 * sample }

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
pub struct AccumulatorReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    additive: bool,
    sums: Vec<f32>,
}
impl AccumulatorReader {
    pub fn new(data: Vec<f32>, specs: Specs, additive: bool) -> Self {
        Self { data, pos: 0, specs,     sums: vec![0.0; 8], additive, }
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
            
            // Running sum per channel; additive mode also passes the input.
            let acc = &mut self.sums[channel % self.sums.len()];
            *acc += s;
            s = if self.additive { s + *acc } else { *acc };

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

    #[test] fn accumulates() {
        let e = Accumulator::new(vec![1.0,1.0,1.0], Specs::new(48000,1), false);
        let mut r=e.create_reader(); let mut out=[0.0;3]; r.read(&mut out);
        assert_eq!(out,[1.0,2.0,3.0]);
    }
}
