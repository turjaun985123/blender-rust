//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/respec/ChannelMapper.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/respec/ChannelMapper.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;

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

/// Channel mapper effect: source layout to target layout.
#[derive(Clone, Debug)]
pub struct ChannelMapper {
    data: Vec<f32>, source_channels: u32, pub specs: Specs,
}
impl ChannelMapper {
    pub fn new(data: Vec<f32>, source_channels: u32, specs: Specs) -> Self {
        Self { data, source_channels, specs }
    }
    pub fn get_source_channels(&self) -> u32 { self.source_channels }
    /// Downmix/upmix by averaging to mono then duplicating, or direct
    /// copy when layouts match. Full angle mapping: ChannelMapperReader.
    pub fn create_reader(&self) -> Vec<f32> {
        let src = self.source_channels as usize;
        let dst = self.specs.frame_size();
        let frames = self.data.len() / src;
        let mut out = vec![0.0f32; frames * dst];
        for f in 0..frames {
            if src == dst {
                out[f*dst..(f+1)*dst].copy_from_slice(&self.data[f*src..(f+1)*src]);
            } else {
                let mono: f32 = self.data[f*src..(f+1)*src].iter().sum::<f32>() / src as f32;
                for c in 0..dst { out[f*dst + c] = mono; }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn channel_mapper_downmix() {
        let m = ChannelMapper::new(vec![1.0, 0.0], 2, Specs::new(48000,1));
        assert_eq!(m.create_reader(), vec![0.5]);
    }
}
