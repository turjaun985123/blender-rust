//! Rust port of upstream Blender file `extern/audaspace/include/generator/TriangleReader.h`.
//!
//! The TriangleReader class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/generator/TriangleReader.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 86;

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


/// Oscillator waveform value at phase in [0, 1).
pub fn waveform(kind: &str, phase: f64) -> f64 {
    match kind {
        "square" => if phase < 0.5 { 1.0 } else { -1.0 },
        "saw" => 2.0 * phase - 1.0,
        "tri" => if phase < 0.5 { 4.0 * phase - 1.0 } else { 3.0 - 4.0 * phase },
        "silence" => 0.0,
        _ => (2.0 * std::f64::consts::PI * phase).sin(),
    }
}


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `TriangleReader` (upstream bases: IReader).
#[derive(Clone)]
pub struct TriangleReader {
    pub frequency: f32,
    pub position: i64,
    pub sample: f32,
    pub sample_rate: f64,
    pub length: i32,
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
impl TriangleReader {
    pub fn new(frequency: f32, sample_rate: f64) -> Self {
        Self {
                    frequency: frequency.clamp(1.0, 96000.0),
                    position: 0,
                    sample: 0.0,
                    sample_rate: if sample_rate > 0.0 { sample_rate } else { 48000.0 },
                    length: -1,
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
    pub fn set_frequency(&mut self, frequency: f32) {
        self.frequency = frequency.clamp(1.0, 96000.0);
    }
    pub fn is_seekable(&self) -> bool {
        true
    }
    pub fn seek(&mut self, position: i32) {
        self.position = (position as i64).max(0);
    }
    pub fn get_length(&self) -> i32 {
        -1
    }
    pub fn get_position(&self) -> i32 {
        self.position as i32
    }
    pub fn get_specs(&self) -> Specs {
        self.specs
    }
    pub fn read(&mut self, length: &mut i32, _eos: &mut bool, buffer: &mut [f32]) {
        let ch = self.specs.channel_count().max(1);
        let rate = self.specs.rate;
        let mut frames = ((*length).max(0) as usize).min(buffer.len() / ch);
        for f in 0..frames { let phase = ((self.position as i64 + f as i64) as f64 * self.frequency as f64 / rate).fract(); let v = waveform("tri", phase) as f32; for c in 0..ch { buffer[f*ch+c] = v; } } self.sample = buffer.last().copied().unwrap_or(0.0);
        self.position += frames as i64;
        *length = frames as i32;
    }
}
impl Default for TriangleReader {
    fn default() -> Self {
        Self {
            frequency: 440.0,
            position: 0,
            sample: 0.0,
            sample_rate: 48000.0,
            length: -1,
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

impl IReader for TriangleReader {
    fn is_seekable(&self) -> bool { TriangleReader::is_seekable(self) }
    fn seek(&mut self, position: i32) { TriangleReader::seek(self, position) }
    fn get_length(&self) -> i32 { TriangleReader::get_length(self) }
    fn get_position(&self) -> i32 { TriangleReader::get_position(self) }
    fn get_specs(&self) -> Specs { TriangleReader::get_specs(self) }
    fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) { TriangleReader::read(self, length, eos, buffer) }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = TriangleReader::new(440.0, 48000.0);
    }

    #[test]
    fn read_produces_finite_samples() {
        let mut value = TriangleReader::new(440.0, 48000.0);
        let mut buffer = vec![0.25f32; 16];
        let (mut length, mut eos) = (8, false);
        value.read(&mut length, &mut eos, &mut buffer);
        assert!(buffer.iter().all(|s| s.is_finite()));
    }
}
