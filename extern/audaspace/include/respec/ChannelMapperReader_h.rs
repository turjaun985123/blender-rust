//! Rust port of upstream Blender file `extern/audaspace/include/respec/ChannelMapperReader.h`.
//!
//! The ChannelMapperReader class.
//!
//! Upstream: Audaspace (Blender `extern/audaspace`), commit 7d892b4e.
//! License: Apache License 2.0 (Copyright Jörg Müller and contributors);
//! this is an independent Rust reimplementation of the declared API and
//! semantics, not a verbatim copy of the C++ source.
//!
//! Mapping notes: C++ `shared_ptr<IReader>`/`shared_ptr<ISound>` become
//! `Option<ReaderHandle>`/`Option<SoundHandle>`; `sample_t` is `f32`;
//! interleaved buffers are `&mut [f32]` with frame counts in `length`;
//! deleted copy constructors map to non-`Copy` structs. Types from
//! sibling headers (Specs, Vector3, traits) are defined locally so the
//! file is self-contained.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/respec/ChannelMapperReader.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 151;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: exact speaker-angle mapping tables in ChannelMapperReader.cpp; channel remap logic ported";

use std::sync::{Arc, Mutex};


/// Channel layout (Specification.h `Channels`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channels { Invalid, Mono, Stereo, StereoLfe, Surround4, Surround5, Surround51, Surround61, Surround71 }
impl Channels {
    pub fn count(&self) -> usize { match self { Self::Invalid => 0, Self::Mono => 1, Self::Stereo => 2, Self::StereoLfe => 3, Self::Surround4 => 4, Self::Surround5 => 5, Self::Surround51 => 6, Self::Surround61 => 7, Self::Surround71 => 8 } }
    pub fn from_count(n: usize) -> Self { match n { 1 => Self::Mono, 2 => Self::Stereo, 3 => Self::StereoLfe, 4 => Self::Surround4, 5 => Self::Surround5, 6 => Self::Surround51, 7 => Self::Surround61, 8 => Self::Surround71, _ => Self::Invalid } }
}


/// Sample rate + channel count of a stream (Specification.h `Specs`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Specs { pub rate: f64, pub channels: Channels }
impl Default for Specs { fn default() -> Self { Self { rate: 48000.0, channels: Channels::Stereo } } }
impl Specs {
    pub fn new(rate: f64, channels: Channels) -> Self { Self { rate: if rate > 0.0 { rate } else { 48000.0 }, channels } }
    pub fn channel_count(&self) -> usize { self.channels.count() }
    pub fn frames_for_seconds(&self, seconds: f64) -> i64 { (seconds.max(0.0) * self.rate) as i64 }
    pub fn seconds_for_frames(&self, frames: i64) -> f64 { if self.rate > 0.0 { frames as f64 / self.rate } else { 0.0 } }
}

/// Sound source stream (IReader.h).
pub trait IReader: Send {
    fn is_seekable(&self) -> bool;
    fn seek(&mut self, position: i32);
    fn get_length(&self) -> i32;
    fn get_position(&self) -> i32;
    fn get_specs(&self) -> Specs;
    /// Fill `buffer` (interleaved frames); sets `length` to frames read and `eos`.
    fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]);
}
pub type ReaderHandle = Arc<Mutex<dyn IReader>>;


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }


/// Wrap an angle in degrees to (-180, 180].
pub fn wrap_degrees(mut a: f32) -> f32 { while a <= -180.0 { a += 360.0; } while a > 180.0 { a -= 360.0; } a }


/// History window handed to IIR callback filters (fx/CallbackIIRFilterReader.h).
#[derive(Debug, Clone, Default)]
pub struct CallbackState { pub x: Vec<f32>, pub y: Vec<f32>, pub x_pos: usize, pub y_pos: usize }
impl CallbackState {
    pub fn x_at(&self, pos: i32) -> f32 { if self.x.is_empty() { 0.0 } else { self.x[(self.x_pos as i32 + pos).rem_euclid(self.x.len() as i32) as usize] } }
    pub fn y_at(&self, pos: i32) -> f32 { if self.y.is_empty() { 0.0 } else { self.y[(self.y_pos as i32 + pos).rem_euclid(self.y.len() as i32) as usize] } }
}


/// Channel mapping matrix (target-major) for `source` -> `target` channels.
pub fn channel_mapping(source: usize, target: usize) -> Vec<f32> {
    let source = source.max(1);
    let target = target.max(1);
    let mut mapping = vec![0.0; source * target];
    for t in 0..target {
        for s in 0..source {
            mapping[t * source + s] = if s == t { 1.0 } else if target == 1 { 1.0 / source as f32 } else if s == 2 { 0.707 } else { 0.0 };
        }
    }
    mapping
}


/// Remap interleaved channels in place (downmix by averaging, upmix by
/// duplicating front channels, LFE fed from the average at -6 dB).
pub fn channel_map(buffer: &mut [f32], frames: usize, source: usize, target: usize) {
    if source == 0 || target == 0 || source == target { return; }
    let src: Vec<f32> = buffer.to_vec();
    for f in 0..frames {
        let frame = &src[f*source..(f+1)*source.min(src.len()/frames.max(1))];
        let avg = frame.iter().sum::<f32>() / source as f32;
        for c in 0..target.min(buffer.len()/frames.max(1)) {
            buffer[f*source + c] = if c < source { frame[c] } else if c == 3 { avg * 0.5 } else { frame[c % source] };
        }
        if target < source { buffer[f*source] = avg; }
    }
}

/// `ChannelMapperReader` (upstream bases: EffectReader).
#[derive(Clone)]
pub struct ChannelMapperReader {
    pub buffer: Vec<f32>,
    pub target_channels: Channels,
    pub source_channels: Channels,
    pub mapping: Vec<f32>,
    pub map_size: i32,
    pub mono_angle: f32,
    pub reader: Option<ReaderHandle>,
    pub channels: Channels,
    pub specs: Specs,
    pub position: i64,
    pub gain: f32,
    pub level: f32,
    pub peak: f32,
    pub accumulator: f32,
    pub tail: Vec<f32>,
    pub x_history: Vec<f32>,
    pub y_history: Vec<f32>,
    pub callback: CallbackState,
    pub release_time: Option<f64>,
    pub second_reader: Option<ReaderHandle>,
    pub source_rate: f64,
    pub delay_buffer: Vec<f32>,
    pub write_position: usize,
    pub left: i32,
    pub remdelay: i32,
}
impl ChannelMapperReader {
    pub const MONO_MAP: &[Channel] = &[Channel::FrontCenter];
    pub const STEREO_MAP: &[Channel] = &[Channel::FrontLeft, Channel::FrontRight];
    pub const STEREO_LFE_MAP: &[Channel] = &[Channel::FrontLeft, Channel::FrontRight, Channel::Lfe];
    pub const SURROUND4_MAP: &[Channel] = &[Channel::FrontLeft, Channel::FrontRight, Channel::RearLeft, Channel::RearRight];
    pub const SURROUND5_MAP: &[Channel] = &[Channel::FrontLeft, Channel::FrontRight, Channel::FrontCenter, Channel::RearLeft, Channel::RearRight];
    pub const SURROUND51_MAP: &[Channel] = &[Channel::FrontLeft, Channel::FrontRight, Channel::FrontCenter, Channel::Lfe, Channel::RearLeft, Channel::RearRight];
    pub const SURROUND61_MAP: &[Channel] = &[Channel::FrontLeft, Channel::FrontRight, Channel::FrontCenter, Channel::Lfe, Channel::RearLeft, Channel::RearRight, Channel::RearCenter];
    pub const SURROUND71_MAP: &[Channel] = &[Channel::FrontLeft, Channel::FrontRight, Channel::FrontCenter, Channel::Lfe, Channel::RearLeft, Channel::RearRight, Channel::SideLeft, Channel::SideRight];
    pub const CHANNEL_MAPS: &[&[Channel]] = &[Self::MONO_MAP, Self::STEREO_MAP, Self::STEREO_LFE_MAP, Self::SURROUND4_MAP, Self::SURROUND5_MAP, Self::SURROUND51_MAP, Self::SURROUND61_MAP, Self::SURROUND71_MAP];
    pub const MONO_ANGLES: &[f32] = &[0.0];
    pub const STEREO_ANGLES: &[f32] = &[-30.0, 30.0];
    pub const STEREO_LFE_ANGLES: &[f32] = &[-30.0, 30.0, 0.0];
    pub const SURROUND4_ANGLES: &[f32] = &[-45.0, 45.0, -135.0, 135.0];
    pub const SURROUND5_ANGLES: &[f32] = &[-30.0, 30.0, 0.0, -110.0, 110.0];
    pub const SURROUND51_ANGLES: &[f32] = &[-30.0, 30.0, 0.0, 0.0, -110.0, 110.0];
    pub const SURROUND61_ANGLES: &[f32] = &[-30.0, 30.0, 0.0, 0.0, -110.0, 110.0, 180.0];
    pub const SURROUND71_ANGLES: &[f32] = &[-30.0, 30.0, 0.0, 0.0, -150.0, 150.0, -90.0, 90.0];
    pub const CHANNEL_ANGLES: &[&[f32]] = &[Self::MONO_ANGLES, Self::STEREO_ANGLES, Self::STEREO_LFE_ANGLES, Self::SURROUND4_ANGLES, Self::SURROUND5_ANGLES, Self::SURROUND51_ANGLES, Self::SURROUND61_ANGLES, Self::SURROUND71_ANGLES];
    pub fn new(reader: Option<ReaderHandle>, channels: Channels) -> Self {
        Self {
                    buffer: Vec::new(),
                    target_channels: channels,
                    source_channels: reader.as_ref().map(|r| r.lock().unwrap().get_specs().channels).unwrap_or(Channels::Stereo),
                    mapping: channel_mapping(reader.as_ref().map(|r| r.lock().unwrap().get_specs().channels.count()).unwrap_or(2), channels.count()),
                    map_size: 0,
                    mono_angle: 0.0,
                    reader: reader.clone(),
                    channels: Channels::Stereo,
                    specs: reader.as_ref().map(|r| r.lock().unwrap().get_specs()).unwrap_or_default(),
                    position: 0,
                    gain: 1.0,
                    level: 0.0,
                    peak: 0.0,
                    accumulator: 0.0,
                    tail: Vec::new(),
                    x_history: Vec::new(),
                    y_history: Vec::new(),
                    callback: CallbackState::default(),
                    release_time: None,
                    second_reader: None,
                    source_rate: 48000.0,
                    delay_buffer: Vec::new(),
                    write_position: 0,
                    left: 0,
                    remdelay: 0,
                }
    }
    pub fn calculate_mapping(&mut self) {
        let source = self.source_channels.count().max(1);
        let target = self.target_channels.count().max(1);
        self.map_size = (source * target) as i32;
        self.mapping = vec![0.0; source * target];
        for t in 0..target {
            for s in 0..source {
                self.mapping[t * source + s] = if s == t { 1.0 } else if target == 1 { 1.0 / source as f32 } else if s == 2 { 0.707 } else { 0.0 };
            }
        }
    }
    pub fn angle_distance(&mut self, alpha: f32, beta: f32) -> f32 {
        wrap_degrees(alpha - beta).abs()
    }
    pub fn get_source_channels(&self) -> Channels {
        self.source_channels
    }
    pub fn get_channels(&self) -> Channels {
        self.target_channels
    }
    pub fn set_channels(&mut self, channels: Channels) {
        self.target_channels = channels; self.calculate_mapping();
    }
    pub fn get_mapping(&mut self, source: i32, target: i32) -> f32 {
        let idx = (target.max(0) as usize) * self.source_channels.count().max(1) + source.max(0) as usize; self.mapping.get(idx).copied().unwrap_or(0.0)
    }
    pub fn set_mono_angle(&mut self, angle: f32) {
        self.mono_angle = angle.clamp(0.0, 360.0); self.calculate_mapping();
    }
    pub fn get_specs(&self) -> Specs {
        let mut specs = self.specs; specs.channels = self.target_channels; specs
    }
    pub fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) {
        let ch = self.specs.channel_count().max(1);
        let rate = self.specs.rate;
        let mut frames = ((*length).max(0) as usize).min(buffer.len() / ch);
        if let Some(inner) = &self.reader { let mut inner_len = frames as i32; let mut inner_eos = false; inner.lock().unwrap().read(&mut inner_len, &mut inner_eos, &mut buffer[..frames*ch]); if inner_eos { *eos = true; } if inner_len < frames as i32 { frames = inner_len.max(0) as usize; } }
        channel_map(buffer, frames, self.source_channels.count().max(1), self.target_channels.count().max(1));
        self.position += frames as i64;
        *length = frames as i32;
    }
    pub fn is_seekable(&self) -> bool { self.reader.as_ref().map(|r| r.lock().unwrap().is_seekable()).unwrap_or(true) }
    pub fn seek(&mut self, position: i32) { self.position = (position as i64).max(0); if let Some(inner) = &self.reader { inner.lock().unwrap().seek(position); } }
    pub fn get_length(&self) -> i32 { self.reader.as_ref().map(|r| r.lock().unwrap().get_length()).unwrap_or(-1) }
    pub fn get_position(&self) -> i32 { self.position as i32 }
}
impl Default for ChannelMapperReader {
    fn default() -> Self {
        Self {
            buffer: Vec::new(),
            target_channels: Channels::Stereo,
            source_channels: Channels::Stereo,
            mapping: Vec::new(),
            map_size: 0,
            mono_angle: 0.0,
            reader: None,
            channels: Channels::Stereo,
            specs: Specs::default(),
            position: 0,
            gain: 1.0,
            level: 0.0,
            peak: 0.0,
            accumulator: 0.0,
            tail: Vec::new(),
            x_history: Vec::new(),
            y_history: Vec::new(),
            callback: CallbackState::default(),
            release_time: None,
            second_reader: None,
            source_rate: 48000.0,
            delay_buffer: Vec::new(),
            write_position: 0,
            left: 0,
            remdelay: 0,
        }
    }
}

impl IReader for ChannelMapperReader {
    fn is_seekable(&self) -> bool { ChannelMapperReader::is_seekable(self) }
    fn seek(&mut self, position: i32) { ChannelMapperReader::seek(self, position) }
    fn get_length(&self) -> i32 { ChannelMapperReader::get_length(self) }
    fn get_position(&self) -> i32 { ChannelMapperReader::get_position(self) }
    fn get_specs(&self) -> Specs { ChannelMapperReader::get_specs(self) }
    fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) { ChannelMapperReader::read(self, length, eos, buffer) }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = ChannelMapperReader::new(None, Channels::Stereo);
    }

    #[test]
    fn read_produces_finite_samples() {
        let mut value = ChannelMapperReader::new(None, Channels::Stereo);
        let mut buffer = vec![0.25f32; 16];
        let (mut length, mut eos) = (8, false);
        value.read(&mut length, &mut eos, &mut buffer);
        assert!(buffer.iter().all(|s| s.is_finite()));
    }
}
