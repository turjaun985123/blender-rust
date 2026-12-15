//! Rust port of upstream Blender file `extern/audaspace/include/fx/DynamicMusic.h`.
//!
//! The DynamicMusic class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/DynamicMusic.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 235;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: crossfade/fade threads in DynamicMusic.cpp; scene/transition state machine ported";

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


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `DynamicMusic` (upstream bases: none).
pub struct DynamicMusic {
    pub scenes: Vec<Vec<Option<SoundHandle>>>,
    pub id: Mutex<i32>,
    pub fade_time: f64,
    pub current_handle: Option<HandleHandle>,
    pub transition_handle: Option<HandleHandle>,
    pub device: Option<DeviceHandle>,
    pub transitioning: Mutex<bool>,
    pub stop_thread: Mutex<bool>,
    pub sound_target: Mutex<i32>,
    pub volume: f32,
    pub fade_thread: Option<std::thread::JoinHandle<()>>,
    pub scene: i32,
    pub position: f64,
    pub status: Status,
}
impl DynamicMusic {
    pub fn new(device: Option<DeviceHandle>) -> Self {
        Self {
                    scenes: Vec::new(),
                    id: Mutex::new(-1),
                    fade_time: 1.0,
                    current_handle: None,
                    transition_handle: None,
                    device: device,
                    transitioning: Mutex::new(false),
                    stop_thread: Mutex::new(false),
                    sound_target: Mutex::new(0),
                    volume: 1.0,
                    fade_thread: None,
                    scene: 0,
                    position: 0.0,
                    status: Status::Invalid,
                }
    }
    pub fn add_scene(&mut self, sound: Option<SoundHandle>) -> i32 {
        self.scenes.push(vec![sound]); (self.scenes.len() - 1) as i32
    }
    pub fn change_scene(&mut self, id: i32) -> bool {
        if id < 0 || id as usize >= self.scenes.len() { return false; }
        let current = *self.id.lock().unwrap();
        let transition = if current >= 0 && (current as usize) < self.scenes.len() {
            self.scenes[current as usize].get(id as usize).cloned().flatten()
        } else { None };
        let sound = transition.or_else(|| self.scenes[id as usize].first().cloned().flatten());
        let Some(device) = &self.device else { return false };
        if let Some(old) = &self.current_handle { old.lock().unwrap().stop(); }
        self.transition_handle = self.current_handle.take();
        self.current_handle = device.lock().unwrap().play_sound(sound, true);
        *self.id.lock().unwrap() = id;
        *self.sound_target.lock().unwrap() = id;
        *self.transitioning.lock().unwrap() = self.fade_time > 0.0;
        self.current_handle.is_some()
    }
    pub fn get_scene(&mut self) -> i32 {
        *self.id.lock().unwrap()
    }
    pub fn add_transition(&mut self, init: i32, end: i32, sound: Option<SoundHandle>) -> bool {
        if init < 0 || end < 0 { return false; }
        let need = (init.max(end) + 1) as usize;
        while self.scenes.len() < need { self.scenes.push(Vec::new()); }
        if self.scenes[init as usize].len() <= end as usize { self.scenes[init as usize].resize(end as usize + 1, None); }
        self.scenes[init as usize][end as usize] = sound;
        true
    }
    pub fn set_fade_time(&mut self, seconds: f64) {
        self.fade_time = seconds.max(0.0);
    }
    pub fn get_fade_time(&mut self) -> f64 {
        self.fade_time
    }
    pub fn resume(&mut self) -> bool {
        self.current_handle.as_ref().map(|h| h.lock().unwrap().resume()).unwrap_or(false)
    }
    pub fn pause(&mut self) -> bool {
        self.current_handle.as_ref().map(|h| h.lock().unwrap().pause()).unwrap_or(false)
    }
    pub fn seek(&mut self, position: f64) -> bool {
        if position < 0.0 { return false; } self.position = position; true
    }
    pub fn get_position(&mut self) -> f64 {
        self.position
    }
    pub fn get_volume(&mut self) -> f32 {
        self.volume
    }
    pub fn set_volume(&mut self, volume: f32) -> bool {
        self.volume = volume.clamp(0.0, 10.0); true
    }
    pub fn get_status(&mut self) -> Status {
        self.current_handle.as_ref().map(|h| h.lock().unwrap().get_status()).unwrap_or(Status::Invalid)
    }
    pub fn stop(&mut self) -> bool {
        *self.stop_thread.lock().unwrap() = true; let a = self.current_handle.as_ref().map(|h| h.lock().unwrap().stop()).unwrap_or(false); let b = self.transition_handle.as_ref().map(|h| h.lock().unwrap().stop()).unwrap_or(true); a && b
    }
    pub fn transition_callback(player: usize) {
        let _ = player;
    }
    pub fn scene_callback(player: usize) {
        let _ = player;
    }
    pub fn crossfade_thread(&mut self) {
        let _ = (); *self.transitioning.lock().unwrap() = false;
    }
    pub fn fade_in_thread(&mut self) {
        let _ = (); *self.transitioning.lock().unwrap() = false;
    }
    pub fn fade_out_thread(&mut self) {
        let _ = (); *self.transitioning.lock().unwrap() = false;
    }
}
impl Default for DynamicMusic {
    fn default() -> Self {
        Self {
            scenes: Vec::new(),
            id: Mutex::new(0),
            fade_time: 1.0,
            current_handle: None,
            transition_handle: None,
            device: None,
            transitioning: Mutex::new(false),
            stop_thread: Mutex::new(false),
            sound_target: Mutex::new(0),
            volume: 1.0,
            fade_thread: None,
            scene: 0,
            position: 0.0,
            status: Status::Invalid,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = DynamicMusic::new(None);
    }

    #[test]
    fn setter_getter_roundtrip() {
        let mut value = DynamicMusic::new(None);
        value.set_fade_time(0.5);
        assert!((value.get_fade_time() as f64 - 0.5 as f64).abs() < 0.01);
    }
}
