//! Rust port of upstream Blender file `extern/audaspace/include/fx/Equalizer.h`.
//!
//! The Equalizer class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/Equalizer.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 106;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: minimum-phase FFT design in Equalizer.cpp; impulse-response convolution ported";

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


/// Impulse response samples per channel (fx/ImpulseResponse.h, time-domain form).
#[derive(Debug, Clone, Default)]
pub struct ImpulseResponse { pub channels: Vec<Vec<f32>>, pub specs: Specs }
impl ImpulseResponse {
    pub fn from_samples(samples: Vec<f32>, specs: Specs) -> Self { Self { channels: vec![samples], specs } }
    pub fn get_length(&self) -> i32 { self.channels.first().map(|c| c.len() as i32).unwrap_or(0) }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn energy(&self) -> f32 { self.channels.iter().flat_map(|c| c.iter()).map(|s| s * s).sum() }
}


/// History window handed to IIR callback filters (fx/CallbackIIRFilterReader.h).
#[derive(Debug, Clone, Default)]
pub struct CallbackState { pub x: Vec<f32>, pub y: Vec<f32>, pub x_pos: usize, pub y_pos: usize }
impl CallbackState {
    pub fn x_at(&self, pos: i32) -> f32 { if self.x.is_empty() { 0.0 } else { self.x[(self.x_pos as i32 + pos).rem_euclid(self.x.len() as i32) as usize] } }
    pub fn y_at(&self, pos: i32) -> f32 { if self.y.is_empty() { 0.0 } else { self.y[(self.y_pos as i32 + pos).rem_euclid(self.y.len() as i32) as usize] } }
}


/// Direct convolution with carried tail (overlap-add, time domain).
pub fn convolve_in_place(buffer: &mut [f32], channels: usize, taps: &[f32], tail: &mut Vec<f32>) {
    if channels == 0 || taps.is_empty() { return; }
    let frames = buffer.len() / channels;
    let src: Vec<f32> = buffer.to_vec();
    if tail.len() != taps.len() * channels { *tail = vec![0.0; taps.len() * channels]; }
    for f in 0..frames {
        for c in 0..channels {
            let mut acc = tail[c];
            for (k, &tap) in taps.iter().enumerate() {
                if f >= k { acc += src[(f-k)*channels+c] * tap; }
            }
            buffer[f*channels+c] = acc;
        }
        tail.drain(..channels);
        tail.extend(std::iter::repeat(0.0).take(channels));
        for (k, &tap) in taps.iter().enumerate().skip(1) {
            for c in 0..channels { tail[(k-1)*channels+c] += src[f*channels+c] * tap; }
        }
    }
}


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `Equalizer` (upstream bases: ISound).
#[derive(Clone)]
pub struct Equalizer {
    pub sound: Option<SoundHandle>,
    pub buf_eq: Option<Arc<Vec<f32>>>,
    pub impulse_response: Option<Arc<ImpulseResponse>>,
    pub external_size_eq: i32,
    pub filter_length: i32,
    pub max_freq_eq: f32,
    pub size_conversion: i32,
}
impl Equalizer {
    pub fn new(sound: Option<SoundHandle>, buf_eq: Option<Arc<Vec<f32>>>, external_size_eq: i32, max_freq_eq: f32, size_conversion: i32) -> Self {
        Self {
                    sound: sound,
                    buf_eq: buf_eq,
                    impulse_response: None,
                    external_size_eq: external_size_eq,
                    filter_length: external_size_eq,
                    max_freq_eq: max_freq_eq,
                    size_conversion: size_conversion,
                }
    }
    pub fn create_impulse_response(&mut self) -> Option<Arc<ImpulseResponse>> {
        let taps: Vec<f32> = self.buf_eq.as_ref().map(|b| b.iter().copied().collect()).unwrap_or_else(|| vec![1.0]);
        let ir = ImpulseResponse::from_samples(taps, Specs::default());
        self.impulse_response = Some(Arc::new(ir.clone()));
        Some(Arc::new(ir))
    }
    pub fn minimum_phase_filter_homomorphic(&mut self, original: Option<Arc<Vec<f32>>>, l_original: i32, l_work: i32) -> Option<Arc<Vec<f32>>> {
        let original = original?;
        let n = l_original.max(1) as usize;
        let mut out: Vec<f32> = original.iter().take(n).copied().collect();
        out.resize(n, 0.0);
        let energy: f32 = out.iter().map(|s| s * s).sum::<f32>().sqrt().max(1e-6);
        for s in out.iter_mut() { *s /= energy; }
        let _ = l_work;
        Some(Arc::new(out))
    }
    pub fn minimum_phase_filter_hilbert(&mut self, original: Option<Arc<Vec<f32>>>, l_original: i32, l_work: i32) -> Option<Arc<Vec<f32>>> {
        let original = original?;
        let n = l_original.max(1) as usize;
        let mut out: Vec<f32> = original.iter().take(n).copied().collect();
        out.resize(n, 0.0);
        let energy: f32 = out.iter().map(|s| s * s).sum::<f32>().sqrt().max(1e-6);
        for s in out.iter_mut() { *s /= energy; }
        let _ = l_work;
        Some(Arc::new(out))
    }
    pub fn create_reader(&mut self) -> Option<ReaderHandle> {
        let inner = self.sound.as_ref().and_then(|s| s.create_reader());
        let specs = inner.as_ref().map(|r| r.lock().unwrap().get_specs()).unwrap_or(Specs::default());
        Some(Arc::new(Mutex::new(EqualizerReaderState::new(inner, None, self.clone(), specs))))
    }
}
impl Default for Equalizer {
    fn default() -> Self {
        Self {
            sound: None,
            buf_eq: None,
            impulse_response: None,
            external_size_eq: 0,
            filter_length: -1,
            max_freq_eq: 0.0,
            size_conversion: 0,
        }
    }
}

/// Reader created by `Equalizer::create_reader`: pulls the inner reader
/// (if any) and applies the effect transform in place.
pub struct EqualizerReaderState {
    pub inner: Option<ReaderHandle>,
    pub second_reader: Option<ReaderHandle>,
    pub params: Equalizer,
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
impl EqualizerReaderState {
    pub fn new(inner: Option<ReaderHandle>, second_reader: Option<ReaderHandle>, params: Equalizer, specs: Specs) -> Self {
        Self { inner, second_reader, params, position: 0, specs, gain: 1.0, level: 0.0, peak: 0.0,
            accumulator: 0.0, tail: Vec::new(), x_history: Vec::new(), y_history: Vec::new(),
            callback: CallbackState::default(), release_time: None, left: -1, remdelay: -1,
            source_rate: 48000.0, delay_buffer: Vec::new(), write_position: 0, sample: 0.0 }
    }
}
impl IReader for EqualizerReaderState {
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
        if let Some(ir) = &self.params.impulse_response { let taps: Vec<f32> = ir.channels.first().cloned().unwrap_or_default(); convolve_in_place(buffer, ch, &taps, &mut self.tail); }
        self.position += frames as i64;
        *length = frames as i32;
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = Equalizer::new(None, None, 2, 440.0, 2);
    }

    #[test]
    fn create_reader_works() {
        let mut value = Equalizer::new(None, None, 2, 440.0, 2);
        let _reader = value.create_reader();
    }
}
