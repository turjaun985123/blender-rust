//! Rust port of upstream Blender file `extern/audaspace/include/respec/JOSResample.h`.
//!
//! The JOSResample class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/respec/JOSResample.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;

/// Conversion status of this file.
pub const STATUS: &str = "written";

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

/// Sound factory (ISound.h).
pub trait ISound: Send + Sync { fn create_reader(&self) -> Option<ReaderHandle>; }
pub type SoundHandle = Arc<dyn ISound>;


/// Sample format; low nibble of the upstream value is the byte size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleFormat { Invalid, U8, S16, S24, S32, Float32, Float64 }
impl SampleFormat {
    pub fn byte_size(&self) -> usize { match self { Self::Invalid => 0, Self::U8 => 1, Self::S16 => 2, Self::S24 => 3, Self::S32 | Self::Float32 => 4, Self::Float64 => 8 } }
    pub fn is_float(&self) -> bool { matches!(self, Self::Float32 | Self::Float64) }
}


/// Device format + stream specification (Specification.h `DeviceSpecs`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeviceSpecs { pub format: SampleFormat, pub specs: Specs }
impl Default for DeviceSpecs { fn default() -> Self { Self { format: SampleFormat::Float32, specs: Specs::default() } } }
impl DeviceSpecs {
    pub fn new(format: SampleFormat, rate: f64, channels: Channels) -> Self { Self { format, specs: Specs::new(rate, channels) } }
    pub fn rate(&self) -> f64 { self.specs.rate }
    pub fn channels(&self) -> Channels { self.specs.channels }
    pub fn bytes_per_frame(&self) -> usize { self.format.byte_size() * self.specs.channel_count() }
}


/// Resampling quality preset (Specification.h `ResampleQuality`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResampleQuality { Fastest, Low, Medium, High }
impl ResampleQuality { pub fn filter_len(&self) -> usize { match self { Self::Fastest => 2, Self::Low => 16, Self::Medium => 32, Self::High => 64 } } }


/// History window handed to IIR callback filters (fx/CallbackIIRFilterReader.h).
#[derive(Debug, Clone, Default)]
pub struct CallbackState { pub x: Vec<f32>, pub y: Vec<f32>, pub x_pos: usize, pub y_pos: usize }
impl CallbackState {
    pub fn x_at(&self, pos: i32) -> f32 { if self.x.is_empty() { 0.0 } else { self.x[(self.x_pos as i32 + pos).rem_euclid(self.x.len() as i32) as usize] } }
    pub fn y_at(&self, pos: i32) -> f32 { if self.y.is_empty() { 0.0 } else { self.y[(self.y_pos as i32 + pos).rem_euclid(self.y.len() as i32) as usize] } }
}


/// Windowed-sinc (Julius O. Smith style) resample of one block.
pub fn windowed_sinc_resample(buffer: &mut [f32], frames: usize, channels: usize, factor: f64, half_len: usize) {
    if channels == 0 || (factor - 1.0).abs() < 1e-9 { return; }
    let src: Vec<f32> = buffer.to_vec();
    let cutoff = if factor > 1.0 { 1.0 / factor } else { 1.0 };
    for f in 0..frames {
        let center = f as f64 * factor;
        for c in 0..channels {
            let mut acc = 0.0f64; let mut norm = 0.0f64;
            for k in -(half_len as i64)..=(half_len as i64) {
                let idx = center.floor() as i64 + k;
                if idx < 0 || idx as usize >= frames { continue; }
                let x = (center - idx as f64) * cutoff;
                let sinc = if x.abs() < 1e-9 { 1.0 } else { (std::f64::consts::PI * x).sin() / (std::f64::consts::PI * x) };
                let win = 0.5 + 0.5 * (std::f64::consts::PI * k as f64 / half_len.max(1) as f64).cos();
                let w = sinc * win * cutoff;
                acc += src[idx as usize * channels + c] as f64 * w;
                norm += w;
            }
            buffer[f*channels+c] = if norm.abs() > 1e-9 { (acc / norm) as f32 } else { 0.0 };
        }
    }
}


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `JOSResample` (upstream bases: SpecsChanger).
#[derive(Clone)]
pub struct JOSResample {
    pub quality: ResampleQuality,
    pub sound: Option<SoundHandle>,
    pub specs: DeviceSpecs,
}
impl JOSResample {
    pub fn new(sound: Option<SoundHandle>, specs: DeviceSpecs, quality: ResampleQuality) -> Self {
        Self {
                    quality: quality,
                    sound: sound,
                    specs: specs,
                }
    }
    pub fn create_reader(&mut self) -> Option<ReaderHandle> {
        let inner = self.sound.as_ref().and_then(|s| s.create_reader());
        let specs = inner.as_ref().map(|r| r.lock().unwrap().get_specs()).unwrap_or(self.specs.specs);
        Some(Arc::new(Mutex::new(JOSResampleReaderState::new(inner, None, self.clone(), specs))))
    }
}
impl Default for JOSResample {
    fn default() -> Self {
        Self {
            quality: ResampleQuality::High,
            sound: None,
            specs: DeviceSpecs::default(),
        }
    }
}

/// Reader created by `JOSResample::create_reader`: pulls the inner reader
/// (if any) and applies the effect transform in place.
pub struct JOSResampleReaderState {
    pub inner: Option<ReaderHandle>,
    pub second_reader: Option<ReaderHandle>,
    pub params: JOSResample,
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
    pub left: i32,
    pub remdelay: i32,
    pub source_rate: f64,
    pub delay_buffer: Vec<f32>,
    pub write_position: usize,
    pub sample: f32,
}
impl JOSResampleReaderState {
    pub fn new(inner: Option<ReaderHandle>, second_reader: Option<ReaderHandle>, params: JOSResample, specs: Specs) -> Self {
        Self { inner, second_reader, params, position: 0, specs, gain: 1.0, level: 0.0, peak: 0.0,
            accumulator: 0.0, tail: Vec::new(), x_history: Vec::new(), y_history: Vec::new(),
            callback: CallbackState::default(), release_time: None, left: -1, remdelay: -1,
            source_rate: 48000.0, delay_buffer: Vec::new(), write_position: 0, sample: 0.0 }
    }
}
impl IReader for JOSResampleReaderState {
    fn is_seekable(&self) -> bool { self.inner.as_ref().map(|r| r.lock().unwrap().is_seekable()).unwrap_or(true) }
    fn seek(&mut self, position: i32) {
        self.position = (position as i64).max(0);
        self.release_time = None;
        if let Some(inner) = &self.inner { inner.lock().unwrap().seek(position); }
    }
    fn get_length(&self) -> i32 { self.inner.as_ref().map(|r| r.lock().unwrap().get_length()).unwrap_or(-1) }
    fn get_position(&self) -> i32 { self.position as i32 }
    fn get_specs(&self) -> Specs { self.specs }
    fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) {
        let ch = self.specs.channel_count().max(1);
        let rate = self.specs.rate;
        let mut frames = ((*length).max(0) as usize).min(buffer.len() / ch);
        if let Some(inner) = &self.inner {
            let mut inner_len = frames as i32;
            let mut inner_eos = false;
            inner.lock().unwrap().read(&mut inner_len, &mut inner_eos, &mut buffer[..frames*ch]);
            if inner_eos { *eos = true; }
            if inner_len < frames as i32 { frames = inner_len.max(0) as usize; }
        }
        windowed_sinc_resample(buffer, frames, ch, self.source_rate / rate, self.params.quality.filter_len());
        self.position += frames as i64;
        *length = frames as i32;
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = JOSResample::new(None, DeviceSpecs::default(), ResampleQuality::High);
    }

    #[test]
    fn create_reader_works() {
        let mut value = JOSResample::new(None, DeviceSpecs::default(), ResampleQuality::High);
        let _reader = value.create_reader();
    }
}
