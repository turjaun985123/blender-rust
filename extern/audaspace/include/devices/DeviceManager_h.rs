//! Rust port of upstream Blender file `extern/audaspace/include/devices/DeviceManager.h`.
//!
//! The DeviceManager class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/devices/DeviceManager.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 165;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: platform device plugin registration in DeviceManager.cpp; registry/default selection ported";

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


/// 3D vector (util/Math3D.h `Vector3`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vector3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn length(&self) -> f32 { (self.x * self.x + self.y * self.y + self.z * self.z).sqrt() }
    pub fn dot(&self, o: &Self) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn sub(&self, o: &Self) -> Self { Self::new(self.x - o.x, self.y - o.y, self.z - o.z) }
    pub fn normalized(&self) -> Self { let l = self.length(); if l > 0.0 { Self::new(self.x / l, self.y / l, self.z / l) } else { *self } }
}

/// Upstream `enum DistanceModel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistanceModel {
    Invalid,
    Inverse,
    InverseClamped,
    Linear,
    LinearClamped,
    Exponent,
    ExponentClamped,
}
impl Default for DistanceModel { fn default() -> Self { Self::Invalid } }
impl DistanceModel {
    pub fn as_i32(&self) -> i32 { *self as i32 }
    pub fn from_i32(value: i32) -> Self { match value {
        0 => Self::Invalid,
        1 => Self::Inverse,
        2 => Self::InverseClamped,
        3 => Self::Linear,
        4 => Self::LinearClamped,
        5 => Self::Exponent,
        6 => Self::ExponentClamped,
        _ => Self::Invalid,
    } }
}
/// 3D listener device (devices/I3DDevice.h).
pub trait I3DDevice: Send {
    fn get_listener_location(&self) -> Vector3;
    fn set_listener_location(&mut self, location: Vector3);
    fn get_speed_of_sound(&self) -> f32;
    fn set_speed_of_sound(&mut self, speed: f32);
    fn get_distance_model(&self) -> DistanceModel;
    fn set_distance_model(&mut self, model: DistanceModel);
}
pub type Device3DHandle = Arc<Mutex<dyn I3DDevice>>;

/// Device factory (devices/IDeviceFactory.h).
pub trait IDeviceFactory: Send + Sync {
    fn open_device(&self) -> Option<DeviceHandle>;
    fn get_priority(&self) -> i32;
    fn set_specs(&mut self, specs: DeviceSpecs);
    fn set_buffer_size(&mut self, buffersize: i32);
    fn set_name(&mut self, name: &str);
}
pub type DeviceFactoryHandle = Arc<Mutex<dyn IDeviceFactory>>;

/// Capture device factory (devices/ICaptureDeviceFactory.h).
pub trait ICaptureDeviceFactory: Send + Sync {
    fn open_device(&self, specs: Specs, buffersize: i32) -> Option<ReaderHandle>;
    fn set_name(&mut self, name: &str);
}
pub type CaptureFactoryHandle = Arc<Mutex<dyn ICaptureDeviceFactory>>;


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


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `DeviceManager` (upstream bases: none).
pub struct DeviceManager { _private: () }
impl DeviceManager {
    pub fn register_device(name: &str, factory: Option<DeviceFactoryHandle>) {
        device_factories().lock().unwrap().insert(name.to_string(), factory);
    }
    pub fn get_device_factory(name: &str) -> Option<DeviceFactoryHandle> {
        device_factories().lock().unwrap().get(name).cloned().flatten()
    }
    pub fn get_default_device_factory() -> Option<DeviceFactoryHandle> {
        device_factories().lock().unwrap().values().flatten().max_by_key(|f| f.lock().unwrap().get_priority()).cloned()
    }
    pub fn set_device(device: Option<DeviceHandle>) {
        *current_device().lock().unwrap() = device;
    }
    pub fn open_device(name: &str) {
        let factory = Self::get_device_factory(name); let device = factory.and_then(|f| f.lock().unwrap().open_device()); *current_device().lock().unwrap() = device;
    }
    pub fn open_default_device() {
        let factory = Self::get_default_device_factory(); let device = factory.and_then(|f| f.lock().unwrap().open_device()).or_else(|| Some(Arc::new(Mutex::new(NullDeviceState::default())) as DeviceHandle)); *current_device().lock().unwrap() = device;
    }
    pub fn release_device() {
        *current_device().lock().unwrap() = None;
    }
    pub fn get_device() -> Option<DeviceHandle> {
        current_device().lock().unwrap().clone()
    }
    pub fn get_3d_device() -> Option<Device3DHandle> {
        None
    }
    pub fn get_available_device_names() -> Vec<String> {
        let mut names: Vec<String> = device_factories().lock().unwrap().keys().cloned().collect(); names.sort(); names
    }
    pub fn get_available_capture_device_names() -> Vec<String> {
        let mut names: Vec<String> = capture_factories().lock().unwrap().keys().cloned().collect(); names.sort(); names
    }
    pub fn get_capture_device_factory(name: &str) -> Option<CaptureFactoryHandle> {
        capture_factories().lock().unwrap().get(name).cloned().flatten()
    }
    pub fn register_capture_device(name: &str, factory: Option<CaptureFactoryHandle>) {
        capture_factories().lock().unwrap().insert(name.to_string(), factory);
    }
    pub fn open_capture_device(name: &str, specs: Specs, buffersize: i32) -> Option<ReaderHandle> {
        Self::get_capture_device_factory(name).and_then(|f| f.lock().unwrap().open_device(specs, buffersize))
    }
}


fn device_factories() -> &'static Mutex<HashMap<String, Option<DeviceFactoryHandle>>> {
    static REG: std::sync::OnceLock<Mutex<HashMap<String, Option<DeviceFactoryHandle>>>> = std::sync::OnceLock::new();
    REG.get_or_init(|| Mutex::new(HashMap::new()))
}
fn capture_factories() -> &'static Mutex<HashMap<String, Option<CaptureFactoryHandle>>> {
    static REG: std::sync::OnceLock<Mutex<HashMap<String, Option<CaptureFactoryHandle>>>> = std::sync::OnceLock::new();
    REG.get_or_init(|| Mutex::new(HashMap::new()))
}
fn current_device() -> &'static Mutex<Option<DeviceHandle>> {
    static DEV: std::sync::OnceLock<Mutex<Option<DeviceHandle>>> = std::sync::OnceLock::new();
    DEV.get_or_init(|| Mutex::new(None))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_roundtrip() {
        DeviceManager::register_device("EXT50", Some(Arc::new(Mutex::new(DefaultDeviceFactory::default()))));
        assert!(DeviceManager::get_device_factory("EXT50").is_some());
        assert!(DeviceManager::get_available_device_names().iter().any(|n| n == "EXT50"));
        DeviceManager::open_default_device();
        assert!(DeviceManager::get_device().is_some());
        DeviceManager::release_device();
    }
}
