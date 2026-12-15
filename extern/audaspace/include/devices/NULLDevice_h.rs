//! Rust port of upstream Blender file `extern/audaspace/include/devices/NULLDevice.h`.
//!
//! The NULLDevice class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/devices/NULLDevice.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 102;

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


/// Concrete playback-handle state machine.
#[derive(Debug, Clone)]
pub struct HandleState { pub status: Status, pub keep: bool, pub position: f64, pub volume: f32, pub pitch: f32, pub loop_count: i32 }
impl Default for HandleState { fn default() -> Self { Self { status: Status::Playing, keep: false, position: 0.0, volume: 1.0, pitch: 1.0, loop_count: 0 } } }
impl IHandle for HandleState {
    fn pause(&mut self) -> bool { if self.status == Status::Playing { self.status = Status::Paused; true } else { false } }
    fn resume(&mut self) -> bool { if self.status == Status::Paused || self.status == Status::Stopped { self.status = Status::Playing; true } else { false } }
    fn stop(&mut self) -> bool { self.status = if self.keep { Status::Stopped } else { Status::Invalid }; self.position = 0.0; true }
    fn seek(&mut self, position: f64) -> bool { if position < 0.0 { return false; } self.position = position; true }
    fn get_position(&mut self) -> f64 { self.position }
    fn get_status(&mut self) -> Status { self.status }
    fn get_volume(&mut self) -> f32 { self.volume }
    fn set_volume(&mut self, volume: f32) -> bool { self.volume = volume.clamp(0.0, 10.0); true }
    fn get_pitch(&mut self) -> f32 { self.pitch }
    fn set_pitch(&mut self, pitch: f32) -> bool { if pitch <= 0.0 { return false; } self.pitch = pitch; true }
    fn get_loop_count(&mut self) -> i32 { self.loop_count }
    fn set_loop_count(&mut self, count: i32) -> bool { if count < -1 { return false; } self.loop_count = count; true }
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

/// Device factory (devices/IDeviceFactory.h).
pub trait IDeviceFactory: Send + Sync {
    fn open_device(&self) -> Option<DeviceHandle>;
    fn get_priority(&self) -> i32;
    fn set_specs(&mut self, specs: DeviceSpecs);
    fn set_buffer_size(&mut self, buffersize: i32);
    fn set_name(&mut self, name: &str);
}
pub type DeviceFactoryHandle = Arc<Mutex<dyn IDeviceFactory>>;


/// Discarding output device: accepts readers, tracks handles, mixes nothing.
#[derive(Default)]
pub struct NullDeviceState { pub specs: DeviceSpecs, pub volume: f32, pub lock_count: i32, pub handles: Vec<HandleHandle>, pub synchronizer_position: f64, pub synchronizer_playing: bool }
impl NullDeviceState { pub fn new(specs: DeviceSpecs) -> Self { Self { specs, volume: 1.0, ..Default::default() } } }
impl IDevice for NullDeviceState {
    fn get_specs(&self) -> DeviceSpecs { self.specs }
    fn play_reader(&mut self, _reader: Option<ReaderHandle>, _keep: bool) -> Option<HandleHandle> { let h: HandleHandle = Arc::new(Mutex::new(HandleState::default())); self.handles.push(h.clone()); Some(h) }
    fn play_sound(&mut self, sound: Option<SoundHandle>, keep: bool) -> Option<HandleHandle> { let reader = sound.and_then(|s| s.create_reader()); self.play_reader(reader, keep) }
    fn stop_all(&mut self) { for h in &self.handles { h.lock().unwrap().stop(); } self.handles.clear(); }
    fn lock(&mut self) { self.lock_count += 1; }
    fn unlock(&mut self) { self.lock_count = (self.lock_count - 1).max(0); }
    fn get_volume(&self) -> f32 { if self.volume == 0.0 { 1.0 } else { self.volume } }
    fn set_volume(&mut self, volume: f32) { self.volume = volume.clamp(0.0, 10.0); }
}


/// Factory opening the discarding device (devices/IDeviceFactory.h).
#[derive(Debug, Clone, Default)]
pub struct DefaultDeviceFactory { pub specs: DeviceSpecs, pub buffer_size: i32, pub name: String, pub priority: i32 }
impl IDeviceFactory for DefaultDeviceFactory {
    fn open_device(&self) -> Option<DeviceHandle> { Some(Arc::new(Mutex::new(NullDeviceState::new(self.specs)))) }
    fn get_priority(&self) -> i32 { self.priority }
    fn set_specs(&mut self, specs: DeviceSpecs) { self.specs = specs; }
    fn set_buffer_size(&mut self, buffersize: i32) { self.buffer_size = buffersize.max(1); }
    fn set_name(&mut self, name: &str) { self.name = name.to_string(); }
}


/// Device factory registry (devices/DeviceManager.h).
pub struct DeviceManager;
impl DeviceManager {
    pub fn register_device(name: &str, factory: Option<DeviceFactoryHandle>) {
        static REG: std::sync::OnceLock<Mutex<HashMap<String, Option<DeviceFactoryHandle>>>> = std::sync::OnceLock::new();
        REG.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap().insert(name.to_string(), factory);
    }
}


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `NULLDevice` (upstream bases: IDevice).
#[derive(Clone)]
pub struct NULLDevice {
    pub specs: DeviceSpecs,
    pub volume: f32,
    pub synchronizer_position: f64,
    pub synchronizer_playing: bool,
    pub sync_callback: Option<fn(usize, i32, f32)>,
    pub stop_callback: Option<fn(usize)>,
    pub callback_data: usize,
    pub handles: Vec<HandleHandle>,
    pub lock_count: i32,
}
impl NULLDevice {
    pub fn new() -> Self {
        Self {
                    specs: DeviceSpecs::default(),
                    volume: 1.0,
                    synchronizer_position: 0.0,
                    synchronizer_playing: false,
                    sync_callback: None,
                    stop_callback: None,
                    callback_data: 0,
                    handles: Vec::new(),
                    lock_count: 0,
                }
    }
    pub fn get_specs(&self) -> DeviceSpecs {
        self.specs
    }
    pub fn play_reader(&mut self, reader: Option<ReaderHandle>, keep: bool) -> Option<HandleHandle> {
        let _ = reader; let handle: HandleHandle = Arc::new(Mutex::new(HandleState { keep: keep, ..Default::default() })); self.handles.push(handle.clone()); Some(handle)
    }
    pub fn play_sound(&mut self, sound: Option<SoundHandle>, keep: bool) -> Option<HandleHandle> {
        let reader = sound.as_ref().and_then(|s| s.create_reader()); self.play_reader(reader, keep)
    }
    pub fn stop_all(&mut self) {
        for h in &self.handles { h.lock().unwrap().stop(); } self.handles.clear();
    }
    pub fn lock(&mut self) {
        self.lock_count += 1;
    }
    pub fn unlock(&mut self) {
        self.lock_count = (self.lock_count - 1).max(0);
    }
    pub fn get_volume(&self) -> f32 {
        self.volume
    }
    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 10.0);
    }
    pub fn seek_synchronizer(&mut self, time: f64) {
        self.synchronizer_position = time.max(0.0);
    }
    pub fn get_synchronizer_position(&mut self) -> f64 {
        self.synchronizer_position
    }
    pub fn play_synchronizer(&mut self) {
        self.synchronizer_playing = true;
    }
    pub fn stop_synchronizer(&mut self) {
        self.synchronizer_playing = false;
    }
    pub fn set_sync_callback(&mut self, function: Option<fn(usize, i32, f32)>, data: usize) {
        self.sync_callback = function; self.callback_data = data;
    }
    pub fn is_synchronizer_playing(&mut self) -> i32 {
        self.synchronizer_playing
    }
    pub fn register_plugin() {
        DeviceManager::register_device("NULL", Some(Arc::new(Mutex::new(DefaultDeviceFactory::default()))));
    }
}
impl Default for NULLDevice {
    fn default() -> Self {
        Self {
            specs: DeviceSpecs::default(),
            volume: 1.0,
            synchronizer_position: 0.0,
            synchronizer_playing: false,
            sync_callback: None,
            stop_callback: None,
            callback_data: 0,
            handles: Vec::new(),
            lock_count: 0,
        }
    }
}

impl IDevice for NULLDevice {
    fn get_specs(&self) -> DeviceSpecs { NULLDevice::get_specs(self) }
    fn play_reader(&mut self, reader: Option<ReaderHandle>, keep: bool) -> Option<HandleHandle> { NULLDevice::play_reader(self, reader, keep) }
    fn play_sound(&mut self, sound: Option<SoundHandle>, keep: bool) -> Option<HandleHandle> { NULLDevice::play_sound(self, sound, keep) }
    fn stop_all(&mut self) { NULLDevice::stop_all(self) }
    fn lock(&mut self) { NULLDevice::lock(self) }
    fn unlock(&mut self) { NULLDevice::unlock(self) }
    fn get_volume(&self) -> f32 { NULLDevice::get_volume(self) }
    fn set_volume(&mut self, volume: f32) { NULLDevice::set_volume(self, volume) }
}
/// `NULLHandle` (upstream bases: IHandle).
#[derive(Clone)]
pub struct NULLHandle {
    pub keep: bool,
    pub position: f64,
    pub status: Status,
    pub volume: f32,
    pub pitch: f32,
    pub loop_count: i32,
    pub stop_callback: Option<fn(usize)>,
    pub callback_data: usize,
}
impl NULLHandle {
    pub fn new() -> Self {
        Self {
                    keep: false,
                    position: 0.0,
                    status: Status::Invalid,
                    volume: 1.0,
                    pitch: 1.0,
                    loop_count: -1,
                    stop_callback: None,
                    callback_data: 0,
                }
    }
    pub fn pause(&mut self) -> bool {
        if self.status == Status::Playing { self.status = Status::Paused; true } else { false }
    }
    pub fn resume(&mut self) -> bool {
        if self.status == Status::Paused || self.status == Status::Stopped { self.status = Status::Playing; true } else { false }
    }
    pub fn stop(&mut self) -> bool {
        self.status = if self.keep { Status::Stopped } else { Status::Invalid }; true
    }
    pub fn get_keep(&mut self) -> bool {
        self.keep
    }
    pub fn set_keep(&mut self, keep: bool) -> bool {
        self.keep = keep; true
    }
    pub fn seek(&mut self, position: f64) -> bool {
        if position < 0.0 { return false; } self.position = position; true
    }
    pub fn get_position(&mut self) -> f64 {
        self.position
    }
    pub fn get_status(&mut self) -> Status {
        self.status
    }
    pub fn get_volume(&mut self) -> f32 {
        self.volume
    }
    pub fn set_volume(&mut self, volume: f32) -> bool {
        self.volume = volume.clamp(0.0, 10.0); true
    }
    pub fn get_pitch(&mut self) -> f32 {
        self.pitch
    }
    pub fn set_pitch(&mut self, pitch: f32) -> bool {
        if pitch <= 0.0 { return false; } self.pitch = pitch.clamp(0.01, 100.0); true
    }
    pub fn get_loop_count(&mut self) -> i32 {
        self.loop_count
    }
    pub fn set_loop_count(&mut self, count: i32) -> bool {
        self.loop_count = count; true
    }
    pub fn set_stop_callback(&mut self, callback: Option<fn(usize)>, data: usize) -> bool {
        self.stop_callback = callback; self.callback_data = data; true
    }
}
impl Default for NULLHandle {
    fn default() -> Self {
        Self {
            keep: false,
            position: 0.0,
            status: Status::Invalid,
            volume: 1.0,
            pitch: 1.0,
            loop_count: -1,
            stop_callback: None,
            callback_data: 0,
        }
    }
}

impl IHandle for NULLHandle {
    fn pause(&mut self) -> bool { NULLHandle::pause(self) }
    fn resume(&mut self) -> bool { NULLHandle::resume(self) }
    fn stop(&mut self) -> bool { NULLHandle::stop(self) }
    fn seek(&mut self, position: f64) -> bool { NULLHandle::seek(self, position) }
    fn get_position(&mut self) -> f64 { NULLHandle::get_position(self) }
    fn get_status(&mut self) -> Status { NULLHandle::get_status(self) }
    fn get_volume(&mut self) -> f32 { NULLHandle::get_volume(self) }
    fn set_volume(&mut self, volume: f32) -> bool { NULLHandle::set_volume(self, volume) }
    fn get_pitch(&mut self) -> f32 { NULLHandle::get_pitch(self) }
    fn set_pitch(&mut self, pitch: f32) -> bool { NULLHandle::set_pitch(self, pitch) }
    fn get_loop_count(&mut self) -> i32 { NULLHandle::get_loop_count(self) }
    fn set_loop_count(&mut self, count: i32) -> bool { NULLHandle::set_loop_count(self, count) }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = NULLDevice::new();
    }

    #[test]
    fn setter_getter_roundtrip() {
        let mut value = NULLDevice::new();
        value.set_volume(0.5);
        assert!((value.get_volume() as f64 - 0.5 as f64).abs() < 0.01);
    }
}
