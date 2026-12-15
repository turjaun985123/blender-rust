//! Rust port of upstream Blender file `extern/audaspace/include/devices/ThreadedDevice.h`.
//!
//! The ThreadedDevice class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/devices/ThreadedDevice.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 95;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: actual mixing thread spawn/join in ThreadedDevice.cpp (state machine ported)";

use std::sync::{Arc, Mutex};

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


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `ThreadedDevice` (upstream bases: SoftwareDevice).
pub struct ThreadedDevice {
    pub playing: bool,
    pub stop: bool,
    pub thread: Option<std::thread::JoinHandle<()>>,
    pub specs: DeviceSpecs,
    pub volume: f32,
    pub handles: Vec<HandleHandle>,
    pub lock_count: i32,
}
impl ThreadedDevice {
    pub fn new() -> Self {
        Self {
                    playing: false,
                    stop: false,
                    thread: None,
                    specs: DeviceSpecs::default(),
                    volume: 1.0,
                    handles: Vec::new(),
                    lock_count: 0,
                }
    }
    pub fn start(&mut self) {
        self.playing = true; self.stop = false;
    }
    pub fn run_mixing_thread(&mut self) {
        while !self.stop && self.playing { std::thread::yield_now(); break; }
    }
    pub fn playing(&mut self, playing: bool) {
        self.playing = playing; if playing { self.stop = false; }
    }
    pub fn should_stop(&mut self) -> bool {
        self.stop
    }
    pub fn do_stop(&mut self) {
        self.stop = false; self.playing = false;
    }
    pub fn stop_mixing_thread(&mut self) {
        self.do_stop(); if let Some(t) = self.thread.take() { let _ = t.join(); }
    }
}
impl Default for ThreadedDevice {
    fn default() -> Self {
        Self {
            playing: false,
            stop: false,
            thread: None,
            specs: DeviceSpecs::default(),
            volume: 1.0,
            handles: Vec::new(),
            lock_count: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = ThreadedDevice::new();
    }
}
