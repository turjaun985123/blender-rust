//! Rust port of upstream Blender file `extern/audaspace/include/fx/PlaybackManager.h`.
//!
//! The PlaybackManager class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/PlaybackManager.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 156;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::{Arc, Mutex};
use std::collections::HashMap;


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

/// Upstream `enum Status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Invalid,
    Playing,
    Paused,
    Stopped,
}
impl Default for Status { fn default() -> Self { Self::Invalid } }
impl Status {
    pub fn as_i32(&self) -> i32 { *self as i32 }
    pub fn from_i32(value: i32) -> Self { match value {
        0 => Self::Invalid,
        1 => Self::Playing,
        2 => Self::Paused,
        3 => Self::Stopped,
        _ => Self::Invalid,
    } }
}
/// Playback handle (devices/IHandle.h).
pub trait IHandle: Send {
    fn pause(&mut self) -> bool;
    fn resume(&mut self) -> bool;
    fn stop(&mut self) -> bool;
    fn seek(&mut self, position: f64) -> bool;
    fn get_position(&mut self) -> f64;
    fn get_status(&mut self) -> Status;
    fn get_volume(&mut self) -> f32;
    fn set_volume(&mut self, volume: f32) -> bool;
    fn get_pitch(&mut self) -> f32;
    fn set_pitch(&mut self, pitch: f32) -> bool;
    fn get_loop_count(&mut self) -> i32;
    fn set_loop_count(&mut self, count: i32) -> bool;
}
pub type HandleHandle = Arc<Mutex<dyn IHandle>>;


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

/// Output device (devices/IDevice.h).
pub trait IDevice: Send {
    fn get_specs(&self) -> DeviceSpecs;
    fn play_reader(&mut self, reader: Option<ReaderHandle>, keep: bool) -> Option<HandleHandle>;
    fn play_sound(&mut self, sound: Option<SoundHandle>, keep: bool) -> Option<HandleHandle>;
    fn stop_all(&mut self);
    fn lock(&mut self);
    fn unlock(&mut self);
    fn get_volume(&self) -> f32;
    fn set_volume(&mut self, volume: f32);
}
pub type DeviceHandle = Arc<Mutex<dyn IDevice>>;


/// Playback category: a group of handles sharing one volume (fx/PlaybackCategory.h).
#[derive(Default)]
pub struct PlaybackCategory { pub device: Option<DeviceHandle>, pub handles: HashMap<u32, Option<HandleHandle>>, pub current_id: u32, pub volume: f32, pub status: Status }
impl PlaybackCategory {
    pub fn new(device: Option<DeviceHandle>) -> Self { Self { device, volume: 1.0, status: Status::Stopped, ..Default::default() } }
    pub fn play(&mut self, sound: Option<SoundHandle>) -> Option<HandleHandle> {
        let handle = self.device.as_ref().and_then(|d| d.lock().unwrap().play_sound(sound, true));
        if let Some(h) = &handle { self.current_id += 1; self.handles.insert(self.current_id, Some(h.clone())); self.status = Status::Playing; }
        handle
    }
    pub fn pause(&mut self) { for h in self.handles.values().flatten() { h.lock().unwrap().pause(); } self.status = Status::Paused; }
    pub fn resume(&mut self) { for h in self.handles.values().flatten() { h.lock().unwrap().resume(); } self.status = Status::Playing; }
    pub fn stop(&mut self) { for h in self.handles.values().flatten() { h.lock().unwrap().stop(); } self.handles.clear(); self.status = Status::Stopped; }
    pub fn get_volume(&mut self) -> f32 { if self.volume == 0.0 { 1.0 } else { self.volume } }
    pub fn set_volume(&mut self, volume: f32) { self.volume = volume.clamp(0.0, 10.0); for h in self.handles.values().flatten() { h.lock().unwrap().set_volume(self.volume); } }
    pub fn clean_handles(&mut self) { self.handles.retain(|_, h| h.as_ref().map(|h| h.lock().unwrap().get_status() != Status::Invalid).unwrap_or(false)); }
}


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `PlaybackManager` (upstream bases: none).
#[derive(Clone)]
pub struct PlaybackManager {
    pub categories: HashMap<u32, Option<Arc<Mutex<PlaybackCategory>>>>,
    pub device: Option<DeviceHandle>,
    pub current_key: u32,
    pub volume: f32,
}
impl PlaybackManager {
    pub fn new(device: Option<DeviceHandle>) -> Self {
        Self {
                    categories: HashMap::new(),
                    device: device,
                    current_key: 0,
                    volume: 1.0,
                }
    }
    pub fn add_category_category(&mut self, category: Option<Arc<Mutex<PlaybackCategory>>>) -> u32 {
        self.current_key += 1; self.categories.insert(self.current_key, category); self.current_key
    }
    pub fn add_category_volume(&mut self, volume: f32) -> u32 {
        self.current_key += 1;
        let mut category = PlaybackCategory::new(self.device.clone());
        category.set_volume(volume);
        self.categories.insert(self.current_key, Some(Arc::new(Mutex::new(category))));
        self.current_key
    }
    pub fn play(&mut self, sound: Option<SoundHandle>, cat_key: u32) -> Option<HandleHandle> {
        self.categories.get(&cat_key).and_then(|c| c.as_ref()).and_then(|cat| cat.lock().unwrap().play(sound))
    }
    pub fn resume(&mut self, cat_key: u32) -> bool {
        match self.categories.get(&cat_key).and_then(|c| c.as_ref()) { Some(cat) => { cat.lock().unwrap().resume(); true } None => false }
    }
    pub fn pause(&mut self, cat_key: u32) -> bool {
        match self.categories.get(&cat_key).and_then(|c| c.as_ref()) { Some(cat) => { cat.lock().unwrap().pause(); true } None => false }
    }
    pub fn get_volume(&mut self, cat_key: u32) -> f32 {
        self.categories.get(&cat_key).and_then(|c| c.as_ref()).map(|cat| cat.lock().unwrap().get_volume()).unwrap_or(0.0)
    }
    pub fn set_volume(&mut self, volume: f32, cat_key: u32) -> bool {
        match self.categories.get(&cat_key).and_then(|c| c.as_ref()) { Some(cat) => { cat.lock().unwrap().set_volume(volume); true } None => false }
    }
    pub fn stop(&mut self, cat_key: u32) -> bool {
        match self.categories.get(&cat_key).and_then(|c| c.as_ref()) { Some(cat) => { cat.lock().unwrap().stop(); true } None => false }
    }
    pub fn clean(&mut self) {
        for cat in self.categories.values().flatten() { cat.lock().unwrap().clean_handles(); }
    }
    pub fn clean_cat_key(&mut self, cat_key: u32) -> bool {
        match self.categories.get(&cat_key).and_then(|c| c.as_ref()) { Some(cat) => { cat.lock().unwrap().clean_handles(); true } None => false }
    }
    pub fn get_device(&mut self) -> Option<DeviceHandle> {
        self.device.clone()
    }
}
impl Default for PlaybackManager {
    fn default() -> Self {
        Self {
            categories: HashMap::new(),
            device: None,
            current_key: 0,
            volume: 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = PlaybackManager::new(None);
    }
}
