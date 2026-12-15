//! Rust port of upstream Blender file `extern/audaspace/include/fx/CompressorReader.h`.
//!
//! The CompressorReader class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/CompressorReader.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 76;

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


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `CompressorReader` (upstream bases: EffectReader).
#[derive(Clone)]
pub struct CompressorReader {
    pub sidechain_reader: Option<ReaderHandle>,
    pub makeup_gain: f32,
    pub threshold_db: f32,
    pub compression_slope: f32,
    pub alpha_attack: f32,
    pub alpha_release: f32,
    pub knee_width_half_db: f32,
    pub buffer: Vec<f32>,
    pub gain_reduction_db: Vec<f32>,
    pub reader: Option<ReaderHandle>,
    pub threshold: f32,
    pub ratio: f32,
    pub attack: f32,
    pub release: f32,
    pub knee: f32,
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
impl CompressorReader {
    pub const MINIMUM_AMPLITUDE: f32 = 1e-6;
    pub fn new(reader: Option<ReaderHandle>, sidechain_reader: Option<ReaderHandle>, threshold: f32, ratio: f32, attack: f32, release: f32, makeup_gain: f32, knee: f32) -> Self {
        Self {
                    sidechain_reader: sidechain_reader,
                    makeup_gain: makeup_gain.clamp(-24.0, 24.0),
                    threshold_db: threshold,
                    compression_slope: if ratio > 1.0 { 1.0 - 1.0 / ratio } else { 0.0 },
                    alpha_attack: (-1.0 / (attack.max(0.0001) as f64 * 48000.0)).exp() as f32,
                    alpha_release: (-1.0 / (release.max(0.0001) as f64 * 48000.0)).exp() as f32,
                    knee_width_half_db: knee.max(0.0) / 2.0,
                    buffer: Vec::new(),
                    gain_reduction_db: Vec::new(),
                    reader: reader.clone(),
                    threshold: 0.0,
                    ratio: 1.0,
                    attack: 0.0,
                    release: 0.0,
                    knee: 0.0,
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
    pub fn linear_to_db(linear: f32) -> f32 {
        20.0 * linear.max(1e-6).log10()
    }
    pub fn db_to_linear(db: f32) -> f32 {
        10f32.powf(db / 20.0)
    }
    pub fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) {
        let ch = self.specs.channel_count().max(1);
        let rate = self.specs.rate;
        let mut frames = ((*length).max(0) as usize).min(buffer.len() / ch);
        if let Some(inner) = &self.reader { let mut inner_len = frames as i32; let mut inner_eos = false; inner.lock().unwrap().read(&mut inner_len, &mut inner_eos, &mut buffer[..frames*ch]); if inner_eos { *eos = true; } if inner_len < frames as i32 { frames = inner_len.max(0) as usize; } }
        let makeup = 10f32.powf(self.makeup_gain / 20.0); for f in 0..frames { let peak = (0..ch).map(|c| buffer[f*ch+c].abs()).fold(1e-6f32, f32::max); let db = 20.0 * peak.log10(); let over = db - self.threshold_db; let knee = self.knee_width_half_db * 2.0; let slope = self.compression_slope.clamp(0.0, 1.0); let reduction = if over <= -knee / 2.0 { 0.0 } else if over >= knee / 2.0 { over * slope } else { slope * (over + knee / 2.0).powi(2) / (2.0 * knee.max(0.001)) }; let target = 10f32.powf(-reduction / 20.0); let coeff = if target < self.gain { self.alpha_attack } else { self.alpha_release }; self.gain = coeff * self.gain + (1.0 - coeff) * target; for c in 0..ch { buffer[f*ch+c] *= self.gain * makeup; } }
        self.position += frames as i64;
        *length = frames as i32;
    }
    pub fn seek(&mut self, position: i32) {
        self.position = (position as i64).max(0); if let Some(inner) = &self.reader { inner.lock().unwrap().seek(position); }
    }
    pub fn is_seekable(&self) -> bool {
        self.reader.as_ref().map(|r| r.lock().unwrap().is_seekable()).unwrap_or(true)
    }
    pub fn get_length(&self) -> i32 { self.reader.as_ref().map(|r| r.lock().unwrap().get_length()).unwrap_or(-1) }
    pub fn get_position(&self) -> i32 { self.position as i32 }
    pub fn get_specs(&self) -> Specs { self.specs }
}
impl Default for CompressorReader {
    fn default() -> Self {
        Self {
            sidechain_reader: None,
            makeup_gain: 0.0,
            threshold_db: 0.0,
            compression_slope: 0.0,
            alpha_attack: 0.0,
            alpha_release: 0.0,
            knee_width_half_db: 0.0,
            buffer: Vec::new(),
            gain_reduction_db: Vec::new(),
            reader: None,
            threshold: 0.0,
            ratio: 1.0,
            attack: 0.0,
            release: 0.0,
            knee: 0.0,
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

impl IReader for CompressorReader {
    fn is_seekable(&self) -> bool { CompressorReader::is_seekable(self) }
    fn seek(&mut self, position: i32) { CompressorReader::seek(self, position) }
    fn get_length(&self) -> i32 { CompressorReader::get_length(self) }
    fn get_position(&self) -> i32 { CompressorReader::get_position(self) }
    fn get_specs(&self) -> Specs { CompressorReader::get_specs(self) }
    fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) { CompressorReader::read(self, length, eos, buffer) }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = CompressorReader::new(None, None, -12.0, 1.0, 0.5, 0.5, 0.5, 0.5);
    }

    #[test]
    fn read_produces_finite_samples() {
        let mut value = CompressorReader::new(None, None, -12.0, 1.0, 0.5, 0.5, 0.5, 0.5);
        let mut buffer = vec![0.25f32; 16];
        let (mut length, mut eos) = (8, false);
        value.read(&mut length, &mut eos, &mut buffer);
        assert!(buffer.iter().all(|s| s.is_finite()));
    }
}
