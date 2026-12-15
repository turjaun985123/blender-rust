//! Rust port of upstream Blender file `extern/audaspace/include/devices/SoftwareDevice.h`.
//!
//! The SoftwareDevice class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/devices/SoftwareDevice.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 384;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: full mixing/pitch/resample/channel-map pipeline and synchronizer callback thread in SoftwareDevice.cpp";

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


/// Resampling quality preset (Specification.h `ResampleQuality`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResampleQuality { Fastest, Low, Medium, High }
impl ResampleQuality { pub fn filter_len(&self) -> usize { match self { Self::Fastest => 2, Self::Low => 16, Self::Medium => 32, Self::High => 64 } } }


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


/// Orientation quaternion (util/Math3D.h `Quaternion`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quaternion { pub w: f32, pub x: f32, pub y: f32, pub z: f32 }
impl Default for Quaternion { fn default() -> Self { Self::identity() } }
impl Quaternion {
    pub fn identity() -> Self { Self { w: 1.0, x: 0.0, y: 0.0, z: 0.0 } }
    pub fn normalized(&self) -> Self { let l = (self.w*self.w + self.x*self.x + self.y*self.y + self.z*self.z).sqrt(); if l > 0.0 { Self { w: self.w/l, x: self.x/l, y: self.y/l, z: self.z/l } } else { Self::identity() } }
    pub fn conjugate(&self) -> Self { Self { w: self.w, x: -self.x, y: -self.y, z: -self.z } }
    /// Rotate a vector by this (normalized) quaternion.
    pub fn rotate(&self, v: Vector3) -> Vector3 {
        let q = self.normalized();
        let u = Vector3::new(q.x, q.y, q.z);
        let uv = Vector3::new(u.y*v.z - u.z*v.y, u.z*v.x - u.x*v.z, u.x*v.y - u.y*v.x);
        let uuv = Vector3::new(u.y*uv.z - u.z*uv.y, u.z*uv.x - u.x*uv.z, u.x*uv.y - u.y*uv.x);
        Vector3::new(v.x + 2.0*(q.w*uv.x + uuv.x), v.y + 2.0*(q.w*uv.y + uuv.y), v.z + 2.0*(q.w*uv.z + uuv.z))
    }
}

/// Pitch-shifting reader descriptor (fx/PitchReader.h).
#[derive(Debug, Clone, Copy)] pub struct PitchReader { pub pitch: f32 }
impl Default for PitchReader { fn default() -> Self { Self { pitch: 1.0 } } }

/// Resampling reader descriptor (respec/ResampleReader.h).
#[derive(Debug, Clone, Copy)] pub struct ResampleReader { pub rate: f64 }
impl Default for ResampleReader { fn default() -> Self { Self { rate: 48000.0 } } }

/// Channel-mapping reader descriptor (respec/ChannelMapperReader.h).
#[derive(Debug, Clone, Copy)] pub struct ChannelMapperReader { pub channels: Channels }
impl Default for ChannelMapperReader { fn default() -> Self { Self { channels: Channels::Stereo } } }

/// Software mixer descriptor (devices/Mixer.h).
#[derive(Debug, Clone, Copy, Default)] pub struct Mixer { pub channels: usize }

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

/// 3D source handle (devices/I3DHandle.h).
pub trait I3DHandle: Send {
    fn get_location(&mut self) -> Vector3;
    fn set_location(&mut self, location: Vector3) -> bool;
    fn get_volume_maximum(&mut self) -> f32;
    fn set_volume_maximum(&mut self, volume: f32) -> bool;
    fn get_distance_reference(&mut self) -> f32;
    fn set_distance_reference(&mut self, distance: f32) -> bool;
    fn get_attenuation(&mut self) -> f32;
    fn set_attenuation(&mut self, factor: f32) -> bool;
}
pub type Handle3DHandle = Arc<Mutex<dyn I3DHandle>>;


/// Distance attenuation gain for the OpenAL-style distance models.
/// `model`: 0 invalid, 1 inverse, 2 inverse-clamped, 3 linear,
/// 4 linear-clamped, 5 exponent, 6 exponent-clamped.
pub fn attenuation_gain(model: i32, distance: f32, reference: f32, maximum: f32, rolloff: f32) -> f32 {
    let d = distance.max(0.0);
    let r = reference.max(0.001);
    let gain = match model {
        1 => r / (r + rolloff.max(0.0) * (d - r).max(0.0)),
        2 => { let dc = d.clamp(r, maximum.max(r)); r / (r + rolloff.max(0.0) * (dc - r)) }
        3 => 1.0 - rolloff.max(0.0) * (d - r) / (maximum - r).max(0.001),
        4 => { let dc = d.clamp(r, maximum.max(r)); 1.0 - rolloff.max(0.0) * (dc - r) / (maximum - r).max(0.001) }
        5 => (d.max(0.001) / r).powf(-rolloff.max(0.0)),
        6 => { let dc = d.clamp(r, maximum.max(r)); (dc / r).powf(-rolloff.max(0.0)) }
        _ => 1.0,
    };
    gain.clamp(0.0, 1.0)
}


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `SoftwareDevice` (upstream bases: IDevice, I3DDevice).
pub struct SoftwareDevice {
    pub specs: DeviceSpecs,
    pub mixer: Option<Arc<Mixer>>,
    pub quality: ResampleQuality,
    pub buffer: Vec<f32>,
    pub playing_sounds: Vec<Option<Arc<Mutex<SoftwareHandle>>>>,
    pub paused_sounds: Vec<Option<Arc<Mutex<SoftwareHandle>>>>,
    pub playback: bool,
    pub mutex: Mutex<()>,
    pub volume: f32,
    pub location: Vector3,
    pub velocity: Vector3,
    pub orientation: Quaternion,
    pub speed_of_sound: f32,
    pub doppler_factor: f32,
    pub distance_model: DistanceModel,
    pub flags: i32,
    pub synchronizer_position: f64,
    pub synchronizer_state: i32,
    pub synchronizer_playing: bool,
    pub sync_callback: Option<fn(usize, i32, f32)>,
    pub stop_callback: Option<fn(usize)>,
    pub callback_data: usize,
    pub handles: Vec<HandleHandle>,
    pub lock_count: i32,
}
impl SoftwareDevice {
    pub fn new() -> Self {
        Self {
                    specs: DeviceSpecs::default(),
                    mixer: None,
                    quality: ResampleQuality::High,
                    buffer: Vec::new(),
                    playing_sounds: Vec::new(),
                    paused_sounds: Vec::new(),
                    playback: false,
                    mutex: Mutex::new(()),
                    volume: 1.0,
                    location: Vector3::default(),
                    velocity: Vector3::default(),
                    orientation: Quaternion::identity(),
                    speed_of_sound: 343.0,
                    doppler_factor: 1.0,
                    distance_model: DistanceModel::InverseClamped,
                    flags: 0,
                    synchronizer_position: 0.0,
                    synchronizer_state: 0,
                    synchronizer_playing: false,
                    sync_callback: None,
                    stop_callback: None,
                    callback_data: 0,
                    handles: Vec::new(),
                    lock_count: 0,
                }
    }
    pub fn create(&mut self) {
        self.playback = false; self.volume = 1.0;
    }
    pub fn destroy(&mut self) {
        self.stop_all(); self.playback = false;
    }
    pub fn mix(&mut self, buffer: &mut [u8], length: i32) {
        let ch = self.specs.specs.channel_count().max(1);
        let frames = length.max(0) as usize;
        let n = (frames * ch).min(buffer.len());
        for s in buffer[..n].iter_mut() { *s = 0; }
        if self.playback { self.synchronizer_position += frames as f64 / self.specs.specs.rate; }
    }
    pub fn playing(&mut self, playing: bool) {
        let _ = playing;
    }
    pub fn set_specs(&mut self, specs: Specs) {
        self.specs.specs = specs;
    }
    pub fn set_device_specs(&mut self, specs: DeviceSpecs) {
        self.specs = specs;
    }
    pub fn set_panning(handle: Option<HandleHandle>, pan: f32) {
        if let Some(h) = &handle { let v = h.lock().unwrap().get_volume(); h.lock().unwrap().set_volume(v * (1.0 - pan.abs().clamp(0.0, 1.0) * 0.5)); }
    }
    pub fn set_quality(&mut self, quality: ResampleQuality) {
        self.quality = quality;
    }
    pub fn get_specs(&self) -> DeviceSpecs {
        self.specs
    }
    pub fn play_reader(&mut self, reader: Option<ReaderHandle>, keep: bool) -> Option<HandleHandle> {
        let handle = SoftwareHandle::new(0, reader, None, None, None, keep);
        let handle: HandleHandle = Arc::new(Mutex::new(handle));
        self.handles.push(handle.clone());
        self.playback = true;
        Some(handle)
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
    pub fn get_listener_location(&self) -> Vector3 {
        self.location
    }
    pub fn set_listener_location(&mut self, location: &Vector3) {
        self.location = *location;
    }
    pub fn get_listener_velocity(&self) -> Vector3 {
        self.velocity
    }
    pub fn set_listener_velocity(&mut self, velocity: &Vector3) {
        self.velocity = *velocity;
    }
    pub fn get_listener_orientation(&self) -> Quaternion {
        self.orientation
    }
    pub fn set_listener_orientation(&mut self, orientation: &Quaternion) {
        self.orientation = *orientation;
    }
    pub fn get_speed_of_sound(&self) -> f32 {
        self.speed_of_sound
    }
    pub fn set_speed_of_sound(&mut self, speed: f32) {
        self.speed_of_sound = speed.max(0.0);
    }
    pub fn get_doppler_factor(&self) -> f32 {
        self.doppler_factor
    }
    pub fn set_doppler_factor(&mut self, factor: f32) {
        self.doppler_factor = factor.max(0.0);
    }
    pub fn get_distance_model(&self) -> DistanceModel {
        self.distance_model
    }
    pub fn set_distance_model(&mut self, model: DistanceModel) {
        self.distance_model = model;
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
}
impl Default for SoftwareDevice {
    fn default() -> Self {
        Self {
            specs: DeviceSpecs::default(),
            mixer: None,
            quality: ResampleQuality::High,
            buffer: Vec::new(),
            playing_sounds: Vec::new(),
            paused_sounds: Vec::new(),
            playback: false,
            mutex: Mutex::new(()),
            volume: 1.0,
            location: Vector3::default(),
            velocity: Vector3::default(),
            orientation: Quaternion::identity(),
            speed_of_sound: 343.0,
            doppler_factor: 1.0,
            distance_model: DistanceModel::InverseClamped,
            flags: 0,
            synchronizer_position: 0.0,
            synchronizer_state: 0,
            synchronizer_playing: false,
            sync_callback: None,
            stop_callback: None,
            callback_data: 0,
            handles: Vec::new(),
            lock_count: 0,
        }
    }
}

impl IDevice for SoftwareDevice {
    fn get_specs(&self) -> DeviceSpecs { SoftwareDevice::get_specs(self) }
    fn play_reader(&mut self, reader: Option<ReaderHandle>, keep: bool) -> Option<HandleHandle> { SoftwareDevice::play_reader(self, reader, keep) }
    fn play_sound(&mut self, sound: Option<SoundHandle>, keep: bool) -> Option<HandleHandle> { SoftwareDevice::play_sound(self, sound, keep) }
    fn stop_all(&mut self) { SoftwareDevice::stop_all(self) }
    fn lock(&mut self) { SoftwareDevice::lock(self) }
    fn unlock(&mut self) { SoftwareDevice::unlock(self) }
    fn get_volume(&self) -> f32 { SoftwareDevice::get_volume(self) }
    fn set_volume(&mut self, volume: f32) { SoftwareDevice::set_volume(self, volume) }
}

impl I3DDevice for SoftwareDevice {
    fn get_listener_location(&self) -> Vector3 { SoftwareDevice::get_listener_location(self) }
    fn set_listener_location(&mut self, location: Vector3) { SoftwareDevice::set_listener_location(self, location) }
    fn get_speed_of_sound(&self) -> f32 { SoftwareDevice::get_speed_of_sound(self) }
    fn set_speed_of_sound(&mut self, speed: f32) { SoftwareDevice::set_speed_of_sound(self, speed) }
    fn get_distance_model(&self) -> DistanceModel { SoftwareDevice::get_distance_model(self) }
    fn set_distance_model(&mut self, model: DistanceModel) { SoftwareDevice::set_distance_model(self, model) }
}
/// `SoftwareHandle` (upstream bases: IHandle, I3DHandle).
#[derive(Clone)]
pub struct SoftwareHandle {
    pub reader: Option<ReaderHandle>,
    pub pitch: Option<Arc<PitchReader>>,
    pub resampler: Option<Arc<ResampleReader>>,
    pub mapper: Option<Arc<ChannelMapperReader>>,
    pub first_reading: bool,
    pub keep: bool,
    pub user_pitch: f32,
    pub user_volume: f32,
    pub user_pan: f32,
    pub volume: f32,
    pub old_volume: f32,
    pub loopcount: i32,
    pub location: Vector3,
    pub velocity: Vector3,
    pub orientation: Quaternion,
    pub relative: bool,
    pub volume_max: f32,
    pub volume_min: f32,
    pub distance_max: f32,
    pub distance_reference: f32,
    pub attenuation: f32,
    pub cone_angle_outer: f32,
    pub cone_angle_inner: f32,
    pub cone_volume_outer: f32,
    pub flags: i32,
    pub stop: Option<fn(usize)>,
    pub stop_data: usize,
    pub status: Status,
    pub device: usize,
    pub specs: Specs,
    pub position: f64,
    pub loop_count: i32,
    pub stop_callback: Option<fn(usize)>,
    pub callback_data: usize,
}
impl SoftwareHandle {
    pub fn new(device: usize, reader: Option<ReaderHandle>, pitch: Option<Arc<PitchReader>>, resampler: Option<Arc<ResampleReader>>, mapper: Option<Arc<ChannelMapperReader>>, keep: bool) -> Self {
        Self {
                    reader: reader.clone(),
                    pitch: pitch,
                    resampler: resampler,
                    mapper: mapper,
                    first_reading: true,
                    keep: keep,
                    user_pitch: 1.0,
                    user_volume: 1.0,
                    user_pan: 0.0,
                    volume: 1.0,
                    old_volume: 1.0,
                    loopcount: -1,
                    location: Vector3::default(),
                    velocity: Vector3::default(),
                    orientation: Quaternion::identity(),
                    relative: false,
                    volume_max: 1.0,
                    volume_min: 1.0,
                    distance_max: 0.0,
                    distance_reference: 1.0,
                    attenuation: 1.0,
                    cone_angle_outer: 360.0,
                    cone_angle_inner: 360.0,
                    cone_volume_outer: 1.0,
                    flags: 0,
                    stop: None,
                    stop_data: 0,
                    status: Status::Playing,
                    device: device,
                    specs: reader.as_ref().map(|r| r.lock().unwrap().get_specs()).unwrap_or_default(),
                    position: 0.0,
                    loop_count: -1,
                    stop_callback: None,
                    callback_data: 0,
                }
    }
    pub fn pause_keep(&mut self, keep: bool) -> bool {
        if self.status == Status::Playing { self.status = Status::Paused; self.keep = keep; true } else { false }
    }
    pub fn update(&mut self) {
        let distance = self.location.length();
        let gain = attenuation_gain(2, distance, self.distance_reference, self.distance_max, self.attenuation);
        self.old_volume = self.volume;
        self.volume = (self.user_volume * gain).clamp(self.volume_min, self.volume_max.max(self.volume_min));
    }
    pub fn set_specs(&mut self, specs: Specs) {
        self.specs = specs;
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
        self.pitch.clone()
    }
    pub fn set_pitch(&mut self, pitch: f32) -> bool {
        self.pitch = pitch; true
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
    pub fn get_location(&mut self) -> Vector3 {
        self.location
    }
    pub fn set_location(&mut self, location: &Vector3) -> bool {
        self.location = *location; true
    }
    pub fn get_velocity(&mut self) -> Vector3 {
        self.velocity
    }
    pub fn set_velocity(&mut self, velocity: &Vector3) -> bool {
        self.velocity = *velocity; true
    }
    pub fn get_orientation(&mut self) -> Quaternion {
        self.orientation
    }
    pub fn set_orientation(&mut self, orientation: &Quaternion) -> bool {
        self.orientation = *orientation; true
    }
    pub fn is_relative(&mut self) -> bool {
        self.relative
    }
    pub fn set_relative(&mut self, relative: bool) -> bool {
        self.relative = relative; true
    }
    pub fn get_volume_maximum(&mut self) -> f32 {
        self.volume_max
    }
    pub fn set_volume_maximum(&mut self, volume: f32) -> bool {
        self.volume_max = volume.clamp(0.0, 10.0); true
    }
    pub fn get_volume_minimum(&mut self) -> f32 {
        self.volume_min
    }
    pub fn set_volume_minimum(&mut self, volume: f32) -> bool {
        self.volume_min = volume.clamp(0.0, 10.0); true
    }
    pub fn get_distance_maximum(&mut self) -> f32 {
        self.distance_max
    }
    pub fn set_distance_maximum(&mut self, distance: f32) -> bool {
        self.distance_max = distance.max(0.0); true
    }
    pub fn get_distance_reference(&mut self) -> f32 {
        self.distance_reference
    }
    pub fn set_distance_reference(&mut self, distance: f32) -> bool {
        if distance <= 0.0 { return false; } self.distance_reference = distance.max(0.0); true
    }
    pub fn get_attenuation(&mut self) -> f32 {
        self.attenuation
    }
    pub fn set_attenuation(&mut self, factor: f32) -> bool {
        self.attenuation = factor.max(0.0); true
    }
    pub fn get_cone_angle_outer(&mut self) -> f32 {
        self.cone_angle_outer
    }
    pub fn set_cone_angle_outer(&mut self, angle: f32) -> bool {
        self.cone_angle_outer = angle.clamp(0.0, 360.0); true
    }
    pub fn get_cone_angle_inner(&mut self) -> f32 {
        self.cone_angle_inner
    }
    pub fn set_cone_angle_inner(&mut self, angle: f32) -> bool {
        self.cone_angle_inner = angle.clamp(0.0, 360.0); if self.cone_angle_outer < self.cone_angle_inner { self.cone_angle_outer = self.cone_angle_inner; } true
    }
    pub fn get_cone_volume_outer(&mut self) -> f32 {
        self.cone_volume_outer
    }
    pub fn set_cone_volume_outer(&mut self, volume: f32) -> bool {
        self.cone_volume_outer = volume.clamp(0.0, 10.0); true
    }
}
impl Default for SoftwareHandle {
    fn default() -> Self {
        Self {
            reader: None,
            pitch: None,
            resampler: None,
            mapper: None,
            first_reading: false,
            keep: false,
            user_pitch: 1.0,
            user_volume: 1.0,
            user_pan: 0.0,
            volume: 1.0,
            old_volume: 1.0,
            loopcount: -1,
            location: Vector3::default(),
            velocity: Vector3::default(),
            orientation: Quaternion::identity(),
            relative: false,
            volume_max: 1.0,
            volume_min: 1.0,
            distance_max: 0.0,
            distance_reference: 1.0,
            attenuation: 1.0,
            cone_angle_outer: 360.0,
            cone_angle_inner: 360.0,
            cone_volume_outer: 1.0,
            flags: 0,
            stop: None,
            stop_data: 0,
            status: Status::Invalid,
            device: 0,
            specs: Specs::default(),
            position: 0.0,
            loop_count: -1,
            stop_callback: None,
            callback_data: 0,
        }
    }
}

impl IHandle for SoftwareHandle {
    fn pause(&mut self) -> bool { SoftwareHandle::pause(self) }
    fn resume(&mut self) -> bool { SoftwareHandle::resume(self) }
    fn stop(&mut self) -> bool { SoftwareHandle::stop(self) }
    fn seek(&mut self, position: f64) -> bool { SoftwareHandle::seek(self, position) }
    fn get_position(&mut self) -> f64 { SoftwareHandle::get_position(self) }
    fn get_status(&mut self) -> Status { SoftwareHandle::get_status(self) }
    fn get_volume(&mut self) -> f32 { SoftwareHandle::get_volume(self) }
    fn set_volume(&mut self, volume: f32) -> bool { SoftwareHandle::set_volume(self, volume) }
    fn get_pitch(&mut self) -> f32 { SoftwareHandle::get_pitch(self) }
    fn set_pitch(&mut self, pitch: f32) -> bool { SoftwareHandle::set_pitch(self, pitch) }
    fn get_loop_count(&mut self) -> i32 { SoftwareHandle::get_loop_count(self) }
    fn set_loop_count(&mut self, count: i32) -> bool { SoftwareHandle::set_loop_count(self, count) }
}

impl I3DHandle for SoftwareHandle {
    fn get_location(&mut self) -> Vector3 { SoftwareHandle::get_location(self) }
    fn set_location(&mut self, location: Vector3) -> bool { SoftwareHandle::set_location(self, location) }
    fn get_volume_maximum(&mut self) -> f32 { SoftwareHandle::get_volume_maximum(self) }
    fn set_volume_maximum(&mut self, volume: f32) -> bool { SoftwareHandle::set_volume_maximum(self, volume) }
    fn get_distance_reference(&mut self) -> f32 { SoftwareHandle::get_distance_reference(self) }
    fn set_distance_reference(&mut self, distance: f32) -> bool { SoftwareHandle::set_distance_reference(self, distance) }
    fn get_attenuation(&mut self) -> f32 { SoftwareHandle::get_attenuation(self) }
    fn set_attenuation(&mut self, factor: f32) -> bool { SoftwareHandle::set_attenuation(self, factor) }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = SoftwareDevice::new();
    }

    #[test]
    fn setter_getter_roundtrip() {
        let mut value = SoftwareDevice::new();
        value.set_volume(0.5);
        assert!((value.get_volume() as f64 - 0.5 as f64).abs() < 0.01);
    }
}
