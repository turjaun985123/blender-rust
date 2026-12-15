//! Rust port of upstream Blender file `extern/audaspace/include/fx/Butterworth.h`.
//!
//! The Butterworth class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/Butterworth.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 48;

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


/// RBJ lowpass biquad coefficients.
pub fn lowpass_coefficients(rate: f64, frequency: f64, q: f64) -> (Vec<f32>, Vec<f32>) {
    let f = frequency.clamp(10.0, rate * 0.49);
    let w = 2.0 * std::f64::consts::PI * f / rate;
    let alpha = w.sin() / (2.0 * q.max(0.1));
    let cos = w.cos();
    let b0 = (1.0 - cos) / 2.0; let b1 = 1.0 - cos; let b2 = (1.0 - cos) / 2.0;
    let a0 = 1.0 + alpha; let a1 = -2.0 * cos; let a2 = 1.0 - alpha;
    (vec![(b0/a0) as f32, (b1/a0) as f32, (b2/a0) as f32], vec![1.0, (a1/a0) as f32, (a2/a0) as f32])
}


/// RBJ highpass biquad coefficients.
pub fn highpass_coefficients(rate: f64, frequency: f64, q: f64) -> (Vec<f32>, Vec<f32>) {
    let f = frequency.clamp(10.0, rate * 0.49);
    let w = 2.0 * std::f64::consts::PI * f / rate;
    let alpha = w.sin() / (2.0 * q.max(0.1));
    let cos = w.cos();
    let b0 = (1.0 + cos) / 2.0; let b1 = -(1.0 + cos); let b2 = (1.0 + cos) / 2.0;
    let a0 = 1.0 + alpha; let a1 = -2.0 * cos; let a2 = 1.0 - alpha;
    (vec![(b0/a0) as f32, (b1/a0) as f32, (b2/a0) as f32], vec![1.0, (a1/a0) as f32, (a2/a0) as f32])
}


/// Biquad coefficient calculator (Butterworth/lowpass/highpass).
#[derive(Debug, Clone, Copy)]
pub struct BiquadCalculator { pub frequency: f32, pub q: f32, pub highpass: bool }
impl BiquadCalculator {
    pub fn butterworth(frequency: f32) -> Self { Self { frequency, q: std::f32::consts::FRAC_1_SQRT_2, highpass: false } }
    pub fn lowpass(frequency: f32, q: f32) -> Self { Self { frequency, q, highpass: false } }
    pub fn highpass(frequency: f32, q: f32) -> Self { Self { frequency, q, highpass: true } }
}
impl IDynamicIIRFilterCalculator for BiquadCalculator {
    fn recalculate_coefficients(&self, rate: f64, b: &mut Vec<f32>, a: &mut Vec<f32>) {
        let (bb, aa) = if self.highpass { highpass_coefficients(rate, self.frequency as f64, self.q as f64) } else { lowpass_coefficients(rate, self.frequency as f64, self.q as f64) };
        *b = bb; *a = aa;
    }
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


/// Second-order Butterworth lowpass biquad coefficients (RBJ, Q = 1/sqrt(2)).
pub fn butterworth_coefficients(rate: f64, frequency: f64) -> (Vec<f32>, Vec<f32>) { lowpass_coefficients(rate, frequency, std::f64::consts::FRAC_1_SQRT_2) }


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `Butterworth` (upstream bases: DynamicIIRFilter).
#[derive(Clone)]
pub struct Butterworth {
    pub sound: Option<SoundHandle>,
    pub calculator: Option<CalculatorHandle>,
    pub frequency: f32,
}
impl Butterworth {
    pub fn new(sound: Option<SoundHandle>, frequency: f32) -> Self {
        Self {
                    sound: sound,
                    calculator: Some(Arc::new(BiquadCalculator::butterworth(frequency)) as CalculatorHandle),
                    frequency: frequency.clamp(10.0, 20000.0),
                }
    }
    pub fn create_reader(&mut self) -> Option<ReaderHandle> {
        let inner = self.sound.as_ref().and_then(|s| s.create_reader());
        let specs = inner.as_ref().map(|r| r.lock().unwrap().get_specs()).unwrap_or(Specs::default());
        Some(Arc::new(Mutex::new(ButterworthReaderState::new(inner, None, self.clone(), specs))))
    }
}
impl Default for Butterworth {
    fn default() -> Self {
        Self {
            sound: None,
            calculator: None,
            frequency: 440.0,
        }
    }
}

/// Reader created by `Butterworth::create_reader`: pulls the inner reader
/// (if any) and applies the effect transform in place.
pub struct ButterworthReaderState {
    pub inner: Option<ReaderHandle>,
    pub second_reader: Option<ReaderHandle>,
    pub params: Butterworth,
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
impl ButterworthReaderState {
    pub fn new(inner: Option<ReaderHandle>, second_reader: Option<ReaderHandle>, params: Butterworth, specs: Specs) -> Self {
        Self { inner, second_reader, params, position: 0, specs, gain: 1.0, level: 0.0, peak: 0.0,
            accumulator: 0.0, tail: Vec::new(), x_history: Vec::new(), y_history: Vec::new(),
            callback: CallbackState::default(), release_time: None, left: -1, remdelay: -1,
            source_rate: 48000.0, delay_buffer: Vec::new(), write_position: 0, sample: 0.0 }
    }
}
impl IReader for ButterworthReaderState {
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
        let (b, a) = butterworth_coefficients(rate, self.params.frequency as f64); iir_process(buffer, ch, &b, &a, &mut self.x_history, &mut self.y_history);
        self.position += frames as i64;
        *length = frames as i32;
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = Butterworth::new(None, 440.0);
    }

    #[test]
    fn create_reader_works() {
        let mut value = Butterworth::new(None, 440.0);
        let _reader = value.create_reader();
    }
}
