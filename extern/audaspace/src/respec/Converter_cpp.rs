//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/respec/Converter.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/respec/Converter.cpp";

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

/// Target format for conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleFormat { U8, S16, S32, Float }
/// Converter effect: f32 source to a target sample format.
#[derive(Clone, Debug)]
pub struct Converter { data: Vec<f32>, pub specs: Specs, format: SampleFormat }
impl Converter {
    pub fn new(data: Vec<f32>, specs: Specs, format: SampleFormat) -> Self {
        Self { data, specs, format }
    }
    pub fn get_format(&self) -> SampleFormat { self.format }
    pub fn create_reader(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for &s in &self.data {
            let v = s.clamp(-1.0, 1.0);
            match self.format {
                SampleFormat::U8 => out.push(((v*127.0)+128.0) as u8),
                SampleFormat::S16 => out.extend_from_slice(&((v*32767.0) as i16).to_le_bytes()),
                SampleFormat::S32 => out.extend_from_slice(&((v*2147483647.0) as i32).to_le_bytes()),
                SampleFormat::Float => out.extend_from_slice(&s.to_le_bytes()),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn converter_effect() {
        let c = Converter::new(vec![1.0,-1.0], Specs::default(), SampleFormat::S16);
        let bytes = c.create_reader();
        assert_eq!(i16::from_le_bytes([bytes[0],bytes[1]]), 32767);
        assert_eq!(i16::from_le_bytes([bytes[2],bytes[3]]), -32767);
    }
}
