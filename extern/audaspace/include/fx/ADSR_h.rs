//! Rust port of upstream Blender file `extern/audaspace/include/fx/ADSR.h`.
//!
//! The ADSR class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/ADSR.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 121;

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


/// History window handed to IIR callback filters (fx/CallbackIIRFilterReader.h).
#[derive(Debug, Clone, Default)]
pub struct CallbackState { pub x: Vec<f32>, pub y: Vec<f32>, pub x_pos: usize, pub y_pos: usize }
impl CallbackState {
    pub fn x_at(&self, pos: i32) -> f32 { if self.x.is_empty() { 0.0 } else { self.x[(self.x_pos as i32 + pos).rem_euclid(self.x.len() as i32) as usize] } }
    pub fn y_at(&self, pos: i32) -> f32 { if self.y.is_empty() { 0.0 } else { self.y[(self.y_pos as i32 + pos).rem_euclid(self.y.len() as i32) as usize] } }
}


/// ADSR envelope level at time `t` (seconds); `release_at` starts the release ramp.
pub fn adsr_level(t: f64, attack: f64, decay: f64, sustain: f32, release: f64, release_at: Option<f64>) -> f32 {
    if let Some(r) = release_at {
        if t >= r { let x = if release > 0.0 { ((t - r) / release).clamp(0.0, 1.0) } else { 1.0 }; return sustain * (1.0 - x as f32); }
    }
    if attack > 0.0 && t < attack { (t / attack) as f32 }
    else if decay > 0.0 && t < attack + decay { let x = ((t - attack) / decay) as f32; 1.0 + (sustain - 1.0) * x }
    else { sustain }
}


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `ADSR` (upstream bases: Effect).
#[derive(Clone)]
pub struct ADSR {
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub sound: Option<SoundHandle>,
}
impl ADSR {
    pub fn new(sound: Option<SoundHandle>, attack: f32, decay: f32, sustain: f32, release: f32) -> Self {
        Self {
                    attack: attack.max(0.0),
                    decay: decay.max(0.0),
                    sustain: sustain.clamp(0.0, 1.0),
                    release: release.max(0.0),
                    sound: sound,
                }
    }
    pub fn get_attack(&self) -> f32 {
        self.attack
    }
    pub fn set_attack(&mut self, attack: f32) {
        self.attack = attack.max(0.0);
    }
    pub fn get_decay(&self) -> f32 {
        self.decay
    }
    pub fn set_decay(&mut self, decay: f32) {
        self.decay = decay.max(0.0);
    }
    pub fn get_sustain(&self) -> f32 {
        self.sustain
    }
    pub fn set_sustain(&mut self, sustain: f32) {
        self.sustain = sustain.clamp(0.0, 1.0);
    }
    pub fn get_release(&self) -> f32 {
        self.release
    }
    pub fn set_release(&mut self, release: f32) {
        self.release = release.max(0.0);
    }
    pub fn create_reader(&mut self) -> Option<ReaderHandle> {
        let inner = self.sound.as_ref().and_then(|s| s.create_reader());
        let specs = inner.as_ref().map(|r| r.lock().unwrap().get_specs()).unwrap_or(Specs::default());
        Some(Arc::new(Mutex::new(ADSRReaderState::new(inner, None, self.clone(), specs))))
    }
}
impl Default for ADSR {
    fn default() -> Self {
        Self {
            attack: 0.0,
            decay: 0.0,
            sustain: 0.0,
            release: 0.0,
            sound: None,
        }
    }
}

/// Reader created by `ADSR::create_reader`: pulls the inner reader
/// (if any) and applies the effect transform in place.
pub struct ADSRReaderState {
    pub inner: Option<ReaderHandle>,
    pub second_reader: Option<ReaderHandle>,
    pub params: ADSR,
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
impl ADSRReaderState {
    pub fn new(inner: Option<ReaderHandle>, second_reader: Option<ReaderHandle>, params: ADSR, specs: Specs) -> Self {
        Self { inner, second_reader, params, position: 0, specs, gain: 1.0, level: 0.0, peak: 0.0,
            accumulator: 0.0, tail: Vec::new(), x_history: Vec::new(), y_history: Vec::new(),
            callback: CallbackState::default(), release_time: None, left: -1, remdelay: -1,
            source_rate: 48000.0, delay_buffer: Vec::new(), write_position: 0, sample: 0.0 }
    }
}
impl IReader for ADSRReaderState {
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
        for f in 0..frames { let t = (self.position as i64 + f as i64) as f64 / rate; let g = adsr_level(t, self.params.attack as f64, self.params.decay as f64, self.params.sustain, self.params.release as f64, self.release_time); for c in 0..ch { buffer[f*ch+c] *= g; } }
        self.position += frames as i64;
        *length = frames as i32;
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = ADSR::new(None, 0.5, 0.5, 0.5, 0.5);
    }

    #[test]
    fn setter_getter_roundtrip() {
        let mut value = ADSR::new(None, 0.5, 0.5, 0.5, 0.5);
        value.set_attack(0.5);
        assert!((value.get_attack() as f64 - 0.5 as f64).abs() < 0.01);
    }
}
