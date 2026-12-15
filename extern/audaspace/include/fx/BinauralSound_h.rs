//! Rust port of upstream Blender file `extern/audaspace/include/fx/BinauralSound.h`.
//!
//! The BinauralSound class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/BinauralSound.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 119;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: FFT convolver bank creation in BinauralSound.cpp; reader state ported";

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


/// Wrap an angle in degrees to (-180, 180].
pub fn wrap_degrees(mut a: f32) -> f32 { while a <= -180.0 { a += 360.0; } while a > 180.0 { a -= 360.0; } a }


/// Binaural source position (fx/Source.h): azimuth/elevation in degrees.
#[derive(Debug, Default)]
pub struct Source { azimuth: Mutex<f32>, elevation: Mutex<f32>, distance: Mutex<f32> }
impl Source {
    pub fn new(azimuth: f32, elevation: f32, distance: f32) -> Self { let s = Self::default(); s.set_azimuth(azimuth); s.set_elevation(elevation); s.set_distance(distance); s }
    pub fn get_azimuth(&self) -> f32 { *self.azimuth.lock().unwrap() }
    pub fn get_elevation(&self) -> f32 { *self.elevation.lock().unwrap() }
    pub fn get_distance(&self) -> f32 { *self.distance.lock().unwrap() }
    pub fn set_azimuth(&self, a: f32) { *self.azimuth.lock().unwrap() = wrap_degrees(a); }
    pub fn set_elevation(&self, e: f32) { *self.elevation.lock().unwrap() = e.clamp(-90.0, 90.0); }
    pub fn set_distance(&self, d: f32) { *self.distance.lock().unwrap() = d.max(0.0); }
    /// Inverse-distance volume, 1 at <= 1 m (Source::getVolume semantics).
    pub fn get_volume(&self) -> f32 { let d = self.get_distance(); if d <= 1.0 { 1.0 } else { 1.0 / d } }
}


/// FFT plan descriptor (util/FFTPlan.h); size is a power of two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FFTPlan { pub size: usize }
impl Default for FFTPlan { fn default() -> Self { Self { size: 1024 } } }
impl FFTPlan { pub fn new(size: usize) -> Self { Self { size: size.max(2).next_power_of_two() } } }


/// Worker-pool descriptor (util/ThreadPool.h).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreadPool { pub threads: usize }
impl Default for ThreadPool { fn default() -> Self { Self { threads: 1 } } }
impl ThreadPool { pub fn new(threads: usize) -> Self { Self { threads: threads.max(1) } } }


/// Impulse response samples per channel (fx/ImpulseResponse.h, time-domain form).
#[derive(Debug, Clone, Default)]
pub struct ImpulseResponse { pub channels: Vec<Vec<f32>>, pub specs: Specs }
impl ImpulseResponse {
    pub fn from_samples(samples: Vec<f32>, specs: Specs) -> Self { Self { channels: vec![samples], specs } }
    pub fn get_length(&self) -> i32 { self.channels.first().map(|c| c.len() as i32).unwrap_or(0) }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn energy(&self) -> f32 { self.channels.iter().flat_map(|c| c.iter()).map(|s| s * s).sum() }
}


/// HRTF set keyed by (azimuth, elevation) in degrees (fx/HRTF.h).
#[derive(Debug, Clone, Default)]
pub struct HRTF { pub entries: Vec<(f32, f32, ImpulseResponse)>, pub specs: Specs }
impl HRTF {
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
    pub fn get_specs(&self) -> Specs { self.specs }
    /// Nearest measured direction (angular distance, azimuth wrapped).
    pub fn nearest(&self, azimuth: f32, elevation: f32) -> Option<&ImpulseResponse> {
        self.entries.iter().min_by(|a, b| {
            let da = wrap_degrees(a.0 - azimuth).powi(2) + (a.1 - elevation).powi(2);
            let db = wrap_degrees(b.0 - azimuth).powi(2) + (b.1 - elevation).powi(2);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        }).map(|e| &e.2)
    }
}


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

/// `BinauralSound` (upstream bases: ISound).
#[derive(Clone)]
pub struct BinauralSound {
    pub sound: Option<SoundHandle>,
    pub hrtfs: Option<Arc<HRTF>>,
    pub source: Option<Arc<Source>>,
    pub thread_pool: Option<Arc<ThreadPool>>,
    pub plan: Option<Arc<FFTPlan>>,
}
impl BinauralSound {
    pub fn new(sound: Option<SoundHandle>, hrtfs: Option<Arc<HRTF>>, source: Option<Arc<Source>>, thread_pool: Option<Arc<ThreadPool>>, plan: Option<Arc<FFTPlan>>) -> Self {
        Self {
                    sound: sound,
                    hrtfs: hrtfs,
                    source: source,
                    thread_pool: thread_pool,
                    plan: plan,
                }
    }
    pub fn new_with_sound_hrtfs(sound: Option<SoundHandle>, hrtfs: Option<Arc<HRTF>>, source: Option<Arc<Source>>, thread_pool: Option<Arc<ThreadPool>>) -> Self {
        Self {
                    sound: sound,
                    hrtfs: hrtfs,
                    source: source,
                    thread_pool: thread_pool,
                    plan: None,
                }
    }
    pub fn create_reader(&mut self) -> Option<ReaderHandle> {
        let inner = self.sound.as_ref().and_then(|s| s.create_reader());
        let specs = inner.as_ref().map(|r| r.lock().unwrap().get_specs()).unwrap_or(Specs::default());
        Some(Arc::new(Mutex::new(BinauralSoundReaderState::new(inner, None, self.clone(), specs))))
    }
    pub fn get_hrtfs(&mut self) -> Option<Arc<HRTF>> {
        self.hrtfs.clone()
    }
    pub fn set_hrtfs(&mut self, hrtfs: Option<Arc<HRTF>>) {
        self.hrtfs = hrtfs;
    }
    pub fn get_source(&mut self) -> Option<Arc<Source>> {
        self.source.clone()
    }
    pub fn set_source(&mut self, source: Option<Arc<Source>>) {
        self.source = source;
    }
}
impl Default for BinauralSound {
    fn default() -> Self {
        Self {
            sound: None,
            hrtfs: None,
            source: None,
            thread_pool: None,
            plan: None,
        }
    }
}

/// Reader created by `BinauralSound::create_reader`: pulls the inner reader
/// (if any) and applies the effect transform in place.
pub struct BinauralSoundReaderState {
    pub inner: Option<ReaderHandle>,
    pub second_reader: Option<ReaderHandle>,
    pub params: BinauralSound,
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
impl BinauralSoundReaderState {
    pub fn new(inner: Option<ReaderHandle>, second_reader: Option<ReaderHandle>, params: BinauralSound, specs: Specs) -> Self {
        Self { inner, second_reader, params, position: 0, specs, gain: 1.0, level: 0.0, peak: 0.0,
            accumulator: 0.0, tail: Vec::new(), x_history: Vec::new(), y_history: Vec::new(),
            callback: CallbackState::default(), release_time: None, left: -1, remdelay: -1,
            source_rate: 48000.0, delay_buffer: Vec::new(), write_position: 0, sample: 0.0 }
    }
}
impl IReader for BinauralSoundReaderState {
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
        let g = self.params.source.as_ref().map(|s| s.get_volume()).unwrap_or(1.0); let az = self.params.source.as_ref().map(|s| s.get_azimuth()).unwrap_or(0.0); let pan = (az / 90.0).clamp(-1.0, 1.0); for f in 0..frames { if ch >= 2 { buffer[f*ch] *= g * (1.0 - pan.max(0.0)); buffer[f*ch+1] *= g * (1.0 + pan.min(0.0)); } else if ch == 1 { buffer[f] *= g; } }
        self.position += frames as i64;
        *length = frames as i32;
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = BinauralSound::new(None, None, None, None, None);
    }

    #[test]
    fn create_reader_works() {
        let mut value = BinauralSound::new(None, None, None, None, None);
        let _reader = value.create_reader();
    }
}
