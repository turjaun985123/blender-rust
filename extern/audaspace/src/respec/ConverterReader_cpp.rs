//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/respec/ConverterReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/respec/ConverterReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 68;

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

/// Sample format of the source stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleFormat { U8, S16, S32, Float }
impl SampleFormat {
    pub fn bytes(self) -> usize {
        match self { Self::U8=>1, Self::S16=>2, Self::S32|Self::Float=>4 }
    }
    pub fn decode(self, b: &[u8]) -> f32 {
        match self {
            Self::U8 => (b[0] as f32 - 128.0) / 128.0,
            Self::S16 => i16::from_le_bytes([b[0],b[1]]) as f32 / 32768.0,
            Self::S32 => i32::from_le_bytes([b[0],b[1],b[2],b[3]]) as f32 / 2147483648.0,
            Self::Float => f32::from_le_bytes([b[0],b[1],b[2],b[3]]),
        }
    }
}
/// Reader converting a byte stream of `format` samples to f32.
#[derive(Clone, Debug)]
pub struct ConverterReader {
    data: Vec<u8>, pos: usize, specs: Specs, format: SampleFormat,
}
impl ConverterReader {
    pub fn new(data: Vec<u8>, specs: Specs, format: SampleFormat) -> Self {
        Self { data, pos: 0, specs, format }
    }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let bps = self.format.bytes();
        let mut written = 0;
        while written < out.len() && self.pos + bps <= self.data.len() {
            out[written] = self.format.decode(&self.data[self.pos..self.pos+bps]);
            self.pos += bps;
            written += 1;
        }
        written
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn converts_s16() {
        let data = 16384i16.to_le_bytes().to_vec();
        let mut r = ConverterReader::new(data, Specs::new(48000,1), SampleFormat::S16);
        let mut out=[0.0;1]; r.read(&mut out);
        assert_eq!(out,[0.5]);
    }
}
