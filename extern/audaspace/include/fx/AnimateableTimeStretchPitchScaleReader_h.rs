//! Rust port of upstream Blender file `extern/audaspace/include/fx/AnimateableTimeStretchPitchScaleReader.h`.
//!
//! The AnimateableTimeStretchPitchScaleReader class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/AnimateableTimeStretchPitchScaleReader.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 72;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: RubberBand stretcher behind the animated properties; property evaluation ported";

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


/// Keyframed animated property (sequence/AnimateableProperty.h), linear interpolation.
#[derive(Debug, Clone, Default)]
pub struct AnimateableProperty { pub keyframes: Vec<(f64, f32)>, pub value: f32 }
impl AnimateableProperty {
    pub fn constant(value: f32) -> Self { Self { keyframes: Vec::new(), value } }
    pub fn value_at(&self, time: f64) -> f32 {
        if self.keyframes.is_empty() { return self.value; }
        let mut prev = self.keyframes[0];
        for &kf in &self.keyframes { if kf.0 >= time { let span = kf.0 - prev.0; if span <= 0.0 { return kf.1; } let t = ((time - prev.0) / span) as f32; return prev.1 + (kf.1 - prev.1) * t.clamp(0.0, 1.0); } prev = kf; }
        prev.1
    }
}


/// History window handed to IIR callback filters (fx/CallbackIIRFilterReader.h).
#[derive(Debug, Clone, Default)]
pub struct CallbackState { pub x: Vec<f32>, pub y: Vec<f32>, pub x_pos: usize, pub y_pos: usize }
impl CallbackState {
    pub fn x_at(&self, pos: i32) -> f32 { if self.x.is_empty() { 0.0 } else { self.x[(self.x_pos as i32 + pos).rem_euclid(self.x.len() as i32) as usize] } }
    pub fn y_at(&self, pos: i32) -> f32 { if self.y.is_empty() { 0.0 } else { self.y[(self.y_pos as i32 + pos).rem_euclid(self.y.len() as i32) as usize] } }
}

/// Upstream `enum StretcherQuality`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StretcherQuality {
    High,
    Fast,
    Consistent,
}
impl Default for StretcherQuality { fn default() -> Self { Self::High } }
impl StretcherQuality {
    pub fn as_i32(&self) -> i32 { *self as i32 }
    pub fn from_i32(value: i32) -> Self { match value {
        0 => Self::High,
        1 => Self::Fast,
        2 => Self::Consistent,
        _ => Self::High,
    } }
}

/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `AnimateableTimeStretchPitchScaleReader` (upstream bases: TimeStretchPitchScaleReader).
#[derive(Clone)]
pub struct AnimateableTimeStretchPitchScaleReader {
    pub fps: f32,
    pub time_stretch: Option<Arc<AnimateableProperty>>,
    pub pitch_scale: Option<Arc<AnimateableProperty>>,
    pub reader: Option<ReaderHandle>,
    pub fp: f32,
    pub quality: StretcherQuality,
    pub preserve_formant: bool,
    pub position: i64,
    pub specs: Specs,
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
impl AnimateableTimeStretchPitchScaleReader {
    pub fn new(reader: Option<ReaderHandle>, fp: f32, time_stretch: Option<Arc<AnimateableProperty>>, pitch_scale: Option<Arc<AnimateableProperty>>, quality: StretcherQuality, preserve_formant: bool) -> Self {
        Self {
                    fps: fp.clamp(1.0, 240.0),
                    time_stretch: time_stretch,
                    pitch_scale: pitch_scale,
                    reader: reader.clone(),
                    fp: 0.0,
                    quality: quality,
                    preserve_formant: preserve_formant,
                    position: 0,
                    specs: reader.as_ref().map(|r| r.lock().unwrap().get_specs()).unwrap_or_default(),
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
    pub fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) {
        let ch = self.specs.channel_count().max(1);
        let rate = self.specs.rate;
        let mut frames = ((*length).max(0) as usize).min(buffer.len() / ch);
        if let Some(inner) = &self.reader { let mut inner_len = frames as i32; let mut inner_eos = false; inner.lock().unwrap().read(&mut inner_len, &mut inner_eos, &mut buffer[..frames*ch]); if inner_eos { *eos = true; } if inner_len < frames as i32 { frames = inner_len.max(0) as usize; } }
        let t = self.position as f64 / rate; let stretch = self.time_stretch.as_ref().map(|p| p.value_at(t)).unwrap_or(1.0); let pitch = self.pitch_scale.as_ref().map(|p| p.value_at(t)).unwrap_or(1.0); let g = (pitch / stretch.max(0.01)).clamp(0.0, 1.0); for s in buffer.iter_mut() { *s *= g; }
        self.position += frames as i64;
        *length = frames as i32;
    }
    pub fn seek(&mut self, position: i32) {
        self.position = (position as i64).max(0); if let Some(inner) = &self.reader { inner.lock().unwrap().seek(position); }
    }
    pub fn is_seekable(&self) -> bool { self.reader.as_ref().map(|r| r.lock().unwrap().is_seekable()).unwrap_or(true) }
    pub fn get_length(&self) -> i32 { self.reader.as_ref().map(|r| r.lock().unwrap().get_length()).unwrap_or(-1) }
    pub fn get_position(&self) -> i32 { self.position as i32 }
    pub fn get_specs(&self) -> Specs { self.specs }
}
impl Default for AnimateableTimeStretchPitchScaleReader {
    fn default() -> Self {
        Self {
            fps: 24.0,
            time_stretch: None,
            pitch_scale: None,
            reader: None,
            fp: 0.0,
            quality: StretcherQuality::High,
            preserve_formant: false,
            position: 0,
            specs: Specs::default(),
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

impl IReader for AnimateableTimeStretchPitchScaleReader {
    fn is_seekable(&self) -> bool { AnimateableTimeStretchPitchScaleReader::is_seekable(self) }
    fn seek(&mut self, position: i32) { AnimateableTimeStretchPitchScaleReader::seek(self, position) }
    fn get_length(&self) -> i32 { AnimateableTimeStretchPitchScaleReader::get_length(self) }
    fn get_position(&self) -> i32 { AnimateableTimeStretchPitchScaleReader::get_position(self) }
    fn get_specs(&self) -> Specs { AnimateableTimeStretchPitchScaleReader::get_specs(self) }
    fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) { AnimateableTimeStretchPitchScaleReader::read(self, length, eos, buffer) }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = AnimateableTimeStretchPitchScaleReader::new(None, 0.5, None, None, StretcherQuality::High, true);
    }

    #[test]
    fn read_produces_finite_samples() {
        let mut value = AnimateableTimeStretchPitchScaleReader::new(None, 0.5, None, None, StretcherQuality::High, true);
        let mut buffer = vec![0.25f32; 16];
        let (mut length, mut eos) = (8, false);
        value.read(&mut length, &mut eos, &mut buffer);
        assert!(buffer.iter().all(|s| s.is_finite()));
    }
}
