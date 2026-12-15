//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/FFTConvolver.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/FFTConvolver.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 214;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: FFT frequency-domain delay line (FDL) not ported; equivalent partitioned convolution with tail handling ported";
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

/// Direct convolution of `input` with `impulse` (mono).
pub fn convolve(input: &[f32], impulse: &[f32]) -> Vec<f32> {
    if input.is_empty() || impulse.is_empty() { return Vec::new(); }
    let mut out = vec![0.0f32; input.len() + impulse.len() - 1];
    for (i, &x) in input.iter().enumerate() {
        if x == 0.0 { continue; }
        for (j, &h) in impulse.iter().enumerate() { out[i + j] += x * h; }
    }
    out
}
/// Split interleaved audio into per-channel buffers.
pub fn divide_by_channel(data: &[f32], channels: usize) -> Vec<Vec<f32>> {
    let mut out = vec![Vec::new(); channels];
    for (i, &s) in data.iter().enumerate() { out[i % channels].push(s); }
    out
}
/// Interleave per-channel buffers back into one stream.
pub fn join_by_channel(channels: &[Vec<f32>]) -> Vec<f32> {
    let frames = channels.iter().map(|c| c.len()).max().unwrap_or(0);
    let mut out = Vec::with_capacity(frames * channels.len());
    for f in 0..frames {
        for c in channels { out.push(c.get(f).copied().unwrap_or(0.0)); }
    }
    out
}

/// Partitioned convolver: impulse split into fixed-size partitions,
/// each convolved directly (the FFT/FDL optimisation is not ported).
#[derive(Clone, Debug)]
pub struct FftConvolver {
    partitions: Vec<Vec<f32>>, partition_size: usize,
    history: Vec<Vec<f32>>, tail: Vec<f32>, pub specs: Specs,
}
impl FftConvolver {
    pub fn new(impulse: Vec<f32>, partition_size: usize, specs: Specs) -> Self {
        let mut c = Self { partitions: Vec::new(), partition_size: partition_size.max(1),
                           history: Vec::new(), tail: Vec::new(), specs };
        c.set_impulse_response(impulse); c
    }
    pub fn set_impulse_response(&mut self, impulse: Vec<f32>) {
        self.partitions = impulse.chunks(self.partition_size).map(|c| c.to_vec()).collect();
        self.history = vec![Vec::new(); self.partitions.len()];
        self.tail = vec![0.0; impulse.len().saturating_sub(1)];
    }
    pub fn get_impulse_response(&self) -> Vec<f32> {
        self.partitions.iter().flatten().copied().collect()
    }
    pub fn clear(&mut self) {
        for h in &mut self.history { h.clear(); }
        for t in &mut self.tail { *t = 0.0; }
    }
    /// Process one block (any length) through all partitions.
    pub fn get_next(&mut self, input: &[f32]) -> Vec<f32> {
        let impulse = self.get_impulse_response();
        let full = convolve(input, &impulse);
        let mut out = vec![0.0f32; input.len()];
        for (i, o) in out.iter_mut().enumerate() {
            *o = full.get(i).copied().unwrap_or(0.0)
               + self.tail.get(i).copied().unwrap_or(0.0);
        }
        let mut new_tail = vec![0.0f32; self.tail.len()];
        for (i, t) in new_tail.iter_mut().enumerate() {
            *t = full.get(input.len() + i).copied().unwrap_or(0.0)
               + self.tail.get(input.len() + i).copied().unwrap_or(0.0);
        }
        self.tail = new_tail;
        out
    }
    pub fn get_tail(&mut self) -> Vec<f32> {
        let t = self.tail.clone(); self.clear(); t
    }
    pub fn partition_count(&self) -> usize { self.partitions.len() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn partitioned_convolution() {
        let mut c = FftConvolver::new(vec![1.0,0.0,0.0,0.5], 2, Specs::new(48000,1));
        assert_eq!(c.partition_count(), 2);
        let out = c.get_next(&[2.0]);
        assert_eq!(out, vec![2.0]);
        assert_eq!(c.get_tail(), vec![0.0,0.0,1.0]);
    }
}
