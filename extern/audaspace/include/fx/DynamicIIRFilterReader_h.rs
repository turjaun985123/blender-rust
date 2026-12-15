//! Rust port of upstream Blender file `extern/audaspace/include/fx/DynamicIIRFilterReader.h`.
//!
//! The DynamicIIRFilterReader class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/DynamicIIRFilterReader.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 60;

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

/// Dynamic IIR coefficient calculator (fx/IDynamicIIRFilterCalculator.h).
pub trait IDynamicIIRFilterCalculator: Send + Sync {
    fn recalculate_coefficients(&self, rate: f64, b: &mut Vec<f32>, a: &mut Vec<f32>);
}
pub type CalculatorHandle = Arc<dyn IDynamicIIRFilterCalculator>;


/// History window handed to IIR callback filters (fx/CallbackIIRFilterReader.h).
#[derive(Debug, Clone, Default)]
pub struct CallbackState { pub x: Vec<f32>, pub y: Vec<f32>, pub x_pos: usize, pub y_pos: usize }
impl CallbackState {
    pub fn x_at(&self, pos: i32) -> f32 { if self.x.is_empty() { 0.0 } else { self.x[(self.x_pos as i32 + pos).rem_euclid(self.x.len() as i32) as usize] } }
    pub fn y_at(&self, pos: i32) -> f32 { if self.y.is_empty() { 0.0 } else { self.y[(self.y_pos as i32 + pos).rem_euclid(self.y.len() as i32) as usize] } }
}


/// Direct-form IIR filtering, per channel, with carried history.
/// `b` feed-forward, `a` feedback (a[0] normalizes). Empty = passthrough.
pub fn iir_process(buffer: &mut [f32], channels: usize, b: &[f32], a: &[f32], x_hist: &mut Vec<f32>, y_hist: &mut Vec<f32>) {
    if channels == 0 || b.is_empty() { return; }
    let a0 = if a.is_empty() || a[0] == 0.0 { 1.0 } else { a[0] };
    let frames = buffer.len() / channels;
    for f in 0..frames {
        for c in 0..channels {
            let idx = f * channels + c;
            let x = buffer[idx];
            let mut y = b[0] * x;
            for (i, &bi) in b.iter().enumerate().skip(1) {
                let back = (i - 1) * channels + c;
                if back < x_hist.len() { y += bi * x_hist[x_hist.len() - 1 - back]; }
            }
            for (i, &ai) in a.iter().enumerate().skip(1) {
                let back = (i - 1) * channels + c;
                if back < y_hist.len() { y -= ai * y_hist[y_hist.len() - 1 - back]; }
            }
            y /= a0;
            x_hist.push(x); y_hist.push(y);
            buffer[idx] = y;
        }
    }
    let keep = (b.len().max(a.len()) + 1) * channels;
    if x_hist.len() > keep { x_hist.drain(..x_hist.len() - keep); }
    if y_hist.len() > keep { y_hist.drain(..y_hist.len() - keep); }
}


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `DynamicIIRFilterReader` (upstream bases: IIRFilterReader).
#[derive(Clone)]
pub struct DynamicIIRFilterReader {
    pub calculator: Option<CalculatorHandle>,
    pub reader: Option<ReaderHandle>,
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
impl DynamicIIRFilterReader {
    pub fn new(reader: Option<ReaderHandle>, calculator: Option<CalculatorHandle>) -> Self {
        Self {
                    calculator: calculator,
                    reader: reader.clone(),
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
    pub fn sample_rate_changed(&mut self, rate: f64) {
        self.specs.rate = rate; let (mut b, mut a) = (Vec::new(), Vec::new()); if let Some(calc) = &self.calculator { calc.recalculate_coefficients(rate, &mut b, &mut a); } if !b.is_empty() { self.b = b; self.a = a; }
    }
    pub fn is_seekable(&self) -> bool { self.reader.as_ref().map(|r| r.lock().unwrap().is_seekable()).unwrap_or(true) }
    pub fn seek(&mut self, position: i32) { self.position = (position as i64).max(0); if let Some(inner) = &self.reader { inner.lock().unwrap().seek(position); } }
    pub fn get_length(&self) -> i32 { self.reader.as_ref().map(|r| r.lock().unwrap().get_length()).unwrap_or(-1) }
    pub fn get_position(&self) -> i32 { self.position as i32 }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) {
        let ch = self.specs.channel_count().max(1);
        let rate = self.specs.rate;
        let mut frames = ((*length).max(0) as usize).min(buffer.len() / ch);
        if let Some(inner) = &self.reader { let mut inner_len = frames as i32; let mut inner_eos = false; inner.lock().unwrap().read(&mut inner_len, &mut inner_eos, &mut buffer[..frames*ch]); if inner_eos { *eos = true; } if inner_len < frames as i32 { frames = inner_len.max(0) as usize; } }
        let (mut b, mut a) = (Vec::new(), Vec::new()); if let Some(calc) = &self.calculator { calc.recalculate_coefficients(rate, &mut b, &mut a); } if b.is_empty() { b = vec![1.0]; a = vec![1.0]; } iir_process(buffer, ch, &b, &a, &mut self.x_history, &mut self.y_history);
        self.position += frames as i64;
        *length = frames as i32;
    }
}
impl Default for DynamicIIRFilterReader {
    fn default() -> Self {
        Self {
            calculator: None,
            reader: None,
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

impl IReader for DynamicIIRFilterReader {
    fn is_seekable(&self) -> bool { DynamicIIRFilterReader::is_seekable(self) }
    fn seek(&mut self, position: i32) { DynamicIIRFilterReader::seek(self, position) }
    fn get_length(&self) -> i32 { DynamicIIRFilterReader::get_length(self) }
    fn get_position(&self) -> i32 { DynamicIIRFilterReader::get_position(self) }
    fn get_specs(&self) -> Specs { DynamicIIRFilterReader::get_specs(self) }
    fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) { DynamicIIRFilterReader::read(self, length, eos, buffer) }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = DynamicIIRFilterReader::new(None, None);
    }

    #[test]
    fn read_produces_finite_samples() {
        let mut value = DynamicIIRFilterReader::new(None, None);
        let mut buffer = vec![0.25f32; 16];
        let (mut length, mut eos) = (8, false);
        value.read(&mut length, &mut eos, &mut buffer);
        assert!(buffer.iter().all(|s| s.is_finite()));
    }
}
