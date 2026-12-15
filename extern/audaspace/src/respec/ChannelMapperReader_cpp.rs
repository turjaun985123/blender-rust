//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/respec/ChannelMapperReader.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/respec/ChannelMapperReader.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 388;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full 7.1 speaker-angle mapping table not ported; angle-distance mapping for common layouts (mono/stereo/5.1), mono angle and remapping logic ported";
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

pub fn deg2rad(deg: f32) -> f32 { deg * std::f32::consts::PI / 180.0 }
/// Speaker azimuths (degrees) for common channel counts.
pub fn speaker_angles(channels: u32) -> Vec<f32> {
    match channels {
        1 => vec![0.0],
        2 => vec![-30.0, 30.0],
        3 => vec![-30.0, 30.0, 0.0],
        4 => vec![-30.0, 30.0, -110.0, 110.0],
        6 => vec![-30.0, 30.0, 0.0, 0.0, -110.0, 110.0], // 5.1 (LFE at 0)
        8 => vec![-30.0, 30.0, 0.0, 0.0, -110.0, 110.0, -60.0, 60.0],
        n => (0..n).map(|i| -180.0 + 360.0 * i as f32 / n as f32).collect(),
    }
}
/// Smallest absolute angular distance between two azimuths.
pub fn angle_distance(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(360.0);
    if d > 180.0 { 360.0 - d } else { d }
}
/// Reader remapping source channels to a target layout by speaker angle:
/// each target channel takes the nearest source channel, weighted by
/// cosine of the angle difference.
#[derive(Clone, Debug)]
pub struct ChannelMapperReader {
    data: Vec<f32>, pos: usize, specs: Specs, source_channels: u32,
    mapping: Vec<Vec<(usize, f32)>>, mono_angle: f32,
}
impl ChannelMapperReader {
    pub fn new(data: Vec<f32>, source_channels: u32, target: Specs) -> Self {
        let mut r = Self { data, pos: 0, specs: target, source_channels,
                           mapping: Vec::new(), mono_angle: 0.0 };
        r.calculate_mapping();
        r
    }
    pub fn get_source_channels(&self) -> u32 { self.source_channels }
    pub fn get_channels(&self) -> u32 { self.specs.channels }
    pub fn set_channels(&mut self, channels: u32) {
        self.specs.channels = channels;
        self.calculate_mapping();
    }
    pub fn set_mono_angle(&mut self, angle: f32) {
        self.mono_angle = angle;
        self.calculate_mapping();
    }
    pub fn get_mapping(&self) -> &[Vec<(usize, f32)>] { &self.mapping }
    pub fn calculate_mapping(&mut self) {
        let src_angles = if self.source_channels == 1 {
            vec![self.mono_angle]
        } else { speaker_angles(self.source_channels) };
        let dst_angles = speaker_angles(self.specs.channels);
        self.mapping = dst_angles.iter().map(|&dst| {
            // Weight every source by cos(angle diff), keep positive weights,
            // normalise so total power is preserved approximately.
            let mut weights: Vec<(usize, f32)> = src_angles.iter().enumerate()
                .map(|(i, &src)| (i, deg2rad(angle_distance(src, dst)).cos()))
                .filter(|(_, w)| *w > 0.01)
                .collect();
            if weights.is_empty() {
                let nearest = src_angles.iter().enumerate()
                    .min_by(|a, b| angle_distance(*a.1, dst)
                        .partial_cmp(&angle_distance(*b.1, dst)).unwrap())
                    .map(|(i, _)| i).unwrap_or(0);
                weights.push((nearest, 1.0));
            }
            let sum: f32 = weights.iter().map(|(_, w)| w).sum();
            for (_, w) in &mut weights { *w /= sum; }
            weights
        }).collect();
    }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn read(&mut self, out: &mut [f32]) -> usize {
        let src_ch = self.source_channels as usize;
        let dst_ch = self.specs.frame_size();
        let mut written = 0;
        while written + dst_ch <= out.len() && self.pos + src_ch <= self.data.len() {
            for (c, weights) in self.mapping.iter().enumerate() {
                out[written + c] = weights.iter()
                    .map(|(src, w)| self.data[self.pos + src] * w).sum();
            }
            written += dst_ch;
            self.pos += src_ch;
        }
        written
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn mono_to_stereo_and_stereo_to_mono() {
        let mut r = ChannelMapperReader::new(vec![1.0, 1.0], 1, Specs::new(48000,2));
        let mut out=[0.0;4]; assert_eq!(r.read(&mut out),4);
        assert!(out.iter().all(|&v| (v-1.0).abs() < 1e-6));
        let mut m = ChannelMapperReader::new(vec![1.0, 0.0], 2, Specs::new(48000,1));
        let mut mono=[0.0;1]; m.read(&mut mono);
        assert!(mono[0] > 0.3 && mono[0] < 0.7);
        assert_eq!(angle_distance(350.0, 10.0), 20.0);
    }
}
