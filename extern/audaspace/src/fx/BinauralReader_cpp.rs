//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/BinauralReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/BinauralReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 255;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: HRTF interpolation by source angle and background thread not ported; per-ear convolution with chosen impulse responses ported";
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

/// Reader convolving its source with an impulse response
/// per ear (binaural).
#[derive(Clone, Debug)]
pub struct BinauralReader {
    data: Vec<f32>, pos: usize, specs: Specs,
    impulse_left: Vec<f32>, impulse_right: Vec<f32>, rendered: Vec<f32>,
}
impl BinauralReader {
    pub fn new(data: Vec<f32>, specs: Specs, impulse_left: Vec<f32>, impulse_right: Vec<f32>) -> Self {
        let mut r = Self { data, pos: 0, specs, impulse_left, impulse_right, rendered: Vec::new() };
        r.load_buffer(); r
    }
    /// Render the whole convolution up front (original: background thread).
    pub fn load_buffer(&mut self) {
        let channels = divide_by_channel(&self.data, self.specs.frame_size());
        let mut out_channels = Vec::new();
        for (i, ch) in channels.iter().enumerate() {
            let ir = if i == 0 { &self.impulse_left } else { &self.impulse_right };
            out_channels.push(convolve(ch, ir));
        }
        self.rendered = join_by_channel(&out_channels);
    }
    pub fn is_seekable(&self) -> bool { true }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn get_length(&self) -> usize { self.rendered.len() / self.specs.frame_size() }
    pub fn get_position(&self) -> usize { self.pos / self.specs.frame_size() }
    pub fn seek(&mut self, frame: usize) {
        self.pos = (frame * self.specs.frame_size()).min(self.rendered.len());
    }
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let n = out.len().min(self.rendered.len() - self.pos);
        out[..n].copy_from_slice(&self.rendered[self.pos..self.pos + n]);
        self.pos += n; n
    }
    pub fn check_source(&self) -> bool { !self.data.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn convolved_reader() {
        let mut r = BinauralReader::new(vec![1.0,0.0], Specs::new(48000,1),
                                 vec![1.0,0.5], vec![1.0]);
        let mut out=[0.0;3]; assert_eq!(r.read(&mut out),3);
        assert_eq!(out,[1.0,0.5,0.0]);
        r.seek(1); assert_eq!(r.get_position(),1);
    }
}
