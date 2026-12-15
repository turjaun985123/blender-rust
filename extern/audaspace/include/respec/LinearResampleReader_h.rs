//! Rust port of upstream Blender file `extern/audaspace/include/respec/LinearResampleReader.h`.
//!
//! The LinearResampleReader class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/respec/LinearResampleReader.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 80;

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


/// History window handed to IIR callback filters (fx/CallbackIIRFilterReader.h).
#[derive(Debug, Clone, Default)]
pub struct CallbackState { pub x: Vec<f32>, pub y: Vec<f32>, pub x_pos: usize, pub y_pos: usize }
impl CallbackState {
    pub fn x_at(&self, pos: i32) -> f32 { if self.x.is_empty() { 0.0 } else { self.x[(self.x_pos as i32 + pos).rem_euclid(self.x.len() as i32) as usize] } }
    pub fn y_at(&self, pos: i32) -> f32 { if self.y.is_empty() { 0.0 } else { self.y[(self.y_pos as i32 + pos).rem_euclid(self.y.len() as i32) as usize] } }
}

/// Resampling reader descriptor (respec/ResampleReader.h).
#[derive(Debug, Clone, Copy)] pub struct ResampleReader { pub rate: f64 }
impl Default for ResampleReader { fn default() -> Self { Self { rate: 48000.0 } } }


/// Linear-interpolation resample of one block; `factor` = source/target rate.
pub fn linear_resample(buffer: &mut [f32], frames: usize, channels: usize, factor: f64) {
    if channels == 0 || (factor - 1.0).abs() < 1e-9 { return; }
    let src: Vec<f32> = buffer.to_vec();
    for f in 0..frames {
        let pos = f as f64 * factor;
        let i = pos.floor() as usize;
        let frac = (pos - i as f64) as f32;
        for c in 0..channels {
            let a = src.get(i*channels+c).copied().unwrap_or(0.0);
            let b = src.get((i+1)*channels+c).copied().unwrap_or(a);
            buffer[f*channels+c] = a + (b - a) * frac;
        }
    }
}


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `LinearResampleReader` (upstream bases: ResampleReader).
#[derive(Clone)]
pub struct LinearResampleReader {
    pub channels: Channels,
    pub cache_pos: f32,
    pub buffer: Vec<f32>,
    pub cache: Vec<f32>,
    pub cache_ok: bool,
    pub reader: Option<ReaderHandle>,
    pub target_rate: f64,
    pub rate: f64,
    pub length: i32,
    pub position: i32,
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
impl LinearResampleReader {
    pub fn new(reader: Option<ReaderHandle>, rate: f64) -> Self {
        Self {
                    channels: Channels::Stereo,
                    cache_pos: 0.0,
                    buffer: Vec::new(),
                    cache: Vec::new(),
                    cache_ok: false,
                    reader: reader,
                    target_rate: rate,
                    rate: 48000.0,
                    length: -1,
                    position: 0,
                    specs: Specs::new(rate, Channels::Stereo),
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
    pub fn seek(&mut self, position: i32) {
        self.position = (position as i64).max(0); if let Some(inner) = &self.reader { inner.lock().unwrap().seek(position); }
    }
    pub fn get_length(&self) -> i32 {
        self.reader.as_ref().map(|r| r.lock().unwrap().get_length()).unwrap_or(-1)
    }
    pub fn get_position(&self) -> i32 {
        self.position
    }
    pub fn get_specs(&self) -> Specs {
        self.specs
    }
    pub fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) {
        let ch = self.specs.channel_count().max(1);
        let rate = self.specs.rate;
        let mut frames = ((*length).max(0) as usize).min(buffer.len() / ch);
        if let Some(inner) = &self.reader { let mut inner_len = frames as i32; let mut inner_eos = false; inner.lock().unwrap().read(&mut inner_len, &mut inner_eos, &mut buffer[..frames*ch]); if inner_eos { *eos = true; } if inner_len < frames as i32 { frames = inner_len.max(0) as usize; } }
        linear_resample(buffer, frames, ch, self.source_rate / rate);
        self.position += frames as i64;
        *length = frames as i32;
    }
    pub fn is_seekable(&self) -> bool { self.reader.as_ref().map(|r| r.lock().unwrap().is_seekable()).unwrap_or(true) }
}
impl Default for LinearResampleReader {
    fn default() -> Self {
        Self {
            channels: Channels::Stereo,
            cache_pos: 0.0,
            buffer: Vec::new(),
            cache: Vec::new(),
            cache_ok: false,
            reader: None,
            target_rate: 48000.0,
            rate: 48000.0,
            length: -1,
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

impl IReader for LinearResampleReader {
    fn is_seekable(&self) -> bool { LinearResampleReader::is_seekable(self) }
    fn seek(&mut self, position: i32) { LinearResampleReader::seek(self, position) }
    fn get_length(&self) -> i32 { LinearResampleReader::get_length(self) }
    fn get_position(&self) -> i32 { LinearResampleReader::get_position(self) }
    fn get_specs(&self) -> Specs { LinearResampleReader::get_specs(self) }
    fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) { LinearResampleReader::read(self, length, eos, buffer) }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = LinearResampleReader::new(None, 48000.0);
    }

    #[test]
    fn read_produces_finite_samples() {
        let mut value = LinearResampleReader::new(None, 48000.0);
        let mut buffer = vec![0.25f32; 16];
        let (mut length, mut eos) = (8, false);
        value.read(&mut length, &mut eos, &mut buffer);
        assert!(buffer.iter().all(|s| s.is_finite()));
    }
}
