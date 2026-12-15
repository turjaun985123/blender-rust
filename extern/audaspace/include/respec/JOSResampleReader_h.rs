//! Rust port of upstream Blender file `extern/audaspace/include/respec/JOSResampleReader.h`.
//!
//! The JOSResampleReader class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/respec/JOSResampleReader.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 170;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: precomputed JOS coefficient tables in JOSResampleReader.cpp; windowed-sinc resampling ported";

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

/// Resampling reader descriptor (respec/ResampleReader.h).
#[derive(Debug, Clone, Copy)] pub struct ResampleReader { pub rate: f64 }
impl Default for ResampleReader { fn default() -> Self { Self { rate: 48000.0 } } }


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

/// `JOSResampleReader` (upstream bases: ResampleReader).
#[derive(Clone)]
pub struct JOSResampleReader {
    pub len: i32,
    pub l: i32,
    pub coeff: Vec<f32>,
    pub channels: Channels,
    pub n: u32,
    pub p: f64,
    pub buffer: Vec<f32>,
    pub sums: Vec<f32>,
    pub cache_valid: i32,
    pub resample: usize,
    pub last_factor: f64,
    pub reader: Option<ReaderHandle>,
    pub target_rate: f64,
    pub rate: f64,
    pub quality: ResampleQuality,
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
impl JOSResampleReader {
    pub const M_LEN_HIGH: i32 = 64;
    pub const M_LEN_MEDIUM: i32 = 32;
    pub const M_LEN_LOW: i32 = 16;
    pub const M_L_HIGH: i32 = 512;
    pub const M_L_MEDIUM: i32 = 256;
    pub const M_L_LOW: i32 = 128;
    /// Windowed-sinc coefficient table (upstream table in .cpp; see STATUS).
    pub const M_COEFF_HIGH: &[f32] = &[0.0, 0.25, 0.5, 0.25, 0.0];
    /// Windowed-sinc coefficient table (upstream table in .cpp; see STATUS).
    pub const M_COEFF_MEDIUM: &[f32] = &[0.0, 0.25, 0.5, 0.25, 0.0];
    /// Windowed-sinc coefficient table (upstream table in .cpp; see STATUS).
    pub const M_COEFF_LOW: &[f32] = &[0.0, 0.25, 0.5, 0.25, 0.0];
    pub fn new(reader: Option<ReaderHandle>, rate: f64, quality: ResampleQuality) -> Self {
        Self {
                    len: quality.filter_len() as i32,
                    l: quality.filter_len() as i32,
                    coeff: Vec::new(),
                    channels: Channels::Stereo,
                    n: 0,
                    p: 0.0,
                    buffer: Vec::new(),
                    sums: Vec::new(),
                    cache_valid: 0,
                    resample: 0,
                    last_factor: 0.0,
                    reader: reader,
                    target_rate: rate,
                    rate: 48000.0,
                    quality: quality,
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
    pub fn void(&mut self, target_factor: JOSResampleReader::*resample_f)(double, length: i32, buffer: &mut [f32]) -> typedef {
        let _ = target_factor; let _ = length; let _ = buffer; typedef::default()
    }
    pub fn reset(&mut self) {
        self.cache_valid = 0; self.n = 0; self.p = 0.0; self.last_factor = 0.0; for s in self.buffer.iter_mut() { *s = 0.0; }
    }
    pub fn update_buffer(&mut self, size: i32, factor: f64, samplesize: i32) {
        self.buffer.resize(size.max(0) as usize * samplesize.max(1) as usize, 0.0); self.last_factor = factor;
    }
    pub fn resample_generic(&mut self, target_factor: f64, length: i32, buffer: &mut [f32]) {
        windowed_sinc_resample(buffer, length.max(0) as usize, self.channels.count().max(1), target_factor, self.len.max(2) as usize);
    }
    pub fn resample_mono(&mut self, target_factor: f64, length: i32, buffer: &mut [f32]) {
        windowed_sinc_resample(buffer, length.max(0) as usize, 1, target_factor, self.len.max(2) as usize);
    }
    pub fn resample_stereo(&mut self, target_factor: f64, length: i32, buffer: &mut [f32]) {
        windowed_sinc_resample(buffer, length.max(0) as usize, 2, target_factor, self.len.max(2) as usize);
    }
    pub fn resample(&mut self, target_factor: f64, length: i32, buffer: &mut [f32]) -> template < T> void {
        windowed_sinc_resample(buffer, length.max(0) as usize, self.channels.count().max(1), target_factor, self.len.max(2) as usize);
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
        windowed_sinc_resample(buffer, frames, ch, self.source_rate / rate, self.len.max(2) as usize);
        self.position += frames as i64;
        *length = frames as i32;
    }
    pub fn is_seekable(&self) -> bool { self.reader.as_ref().map(|r| r.lock().unwrap().is_seekable()).unwrap_or(true) }
}
impl Default for JOSResampleReader {
    fn default() -> Self {
        Self {
            len: 0,
            l: 0,
            coeff: Vec::new(),
            channels: Channels::Stereo,
            n: 0,
            p: 0.0,
            buffer: Vec::new(),
            sums: Vec::new(),
            cache_valid: 0,
            resample: 0,
            last_factor: 0.0,
            reader: None,
            target_rate: 48000.0,
            rate: 48000.0,
            quality: ResampleQuality::High,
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

impl IReader for JOSResampleReader {
    fn is_seekable(&self) -> bool { JOSResampleReader::is_seekable(self) }
    fn seek(&mut self, position: i32) { JOSResampleReader::seek(self, position) }
    fn get_length(&self) -> i32 { JOSResampleReader::get_length(self) }
    fn get_position(&self) -> i32 { JOSResampleReader::get_position(self) }
    fn get_specs(&self) -> Specs { JOSResampleReader::get_specs(self) }
    fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) { JOSResampleReader::read(self, length, eos, buffer) }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = JOSResampleReader::new(None, 48000.0, ResampleQuality::High);
    }

    #[test]
    fn read_produces_finite_samples() {
        let mut value = JOSResampleReader::new(None, 48000.0, ResampleQuality::High);
        let mut buffer = vec![0.25f32; 16];
        let (mut length, mut eos) = (8, false);
        value.read(&mut length, &mut eos, &mut buffer);
        assert!(buffer.iter().all(|s| s.is_finite()));
    }
}
