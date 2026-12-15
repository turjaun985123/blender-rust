//! Rust port of upstream Blender file `extern/audaspace/include/devices/ICaptureDeviceFactory.h`.
//!
//! The ICaptureDeviceFactory interface.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/devices/ICaptureDeviceFactory.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 46;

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


/// In-memory reader over interleaved samples.
#[derive(Debug, Clone)]
pub struct BufferReader { pub samples: Vec<f32>, pub position: i64, pub specs: Specs }
impl BufferReader {
    pub fn new(samples: Vec<f32>, specs: Specs) -> Self { Self { samples, position: 0, specs } }
    pub fn silence(frames: usize, specs: Specs) -> Self { Self::new(vec![0.0; frames * specs.channel_count().max(1)], specs) }
    pub fn frames(&self) -> i64 { (self.samples.len() / self.specs.channel_count().max(1)) as i64 }
}
impl IReader for BufferReader {
    fn is_seekable(&self) -> bool { true }
    fn seek(&mut self, position: i32) { self.position = (position as i64).clamp(0, self.frames()); }
    fn get_length(&self) -> i32 { self.frames() as i32 }
    fn get_position(&self) -> i32 { self.position as i32 }
    fn get_specs(&self) -> Specs { self.specs }
    fn read(&mut self, length: &mut i32, eos: &mut bool, buffer: &mut [f32]) {
        let ch = self.specs.channel_count().max(1);
        let want = (*length).max(0) as usize;
        let avail = (self.frames() - self.position).max(0) as usize;
        let frames = want.min(avail).min(buffer.len() / ch);
        let start = self.position as usize * ch;
        buffer[..frames*ch].copy_from_slice(&self.samples[start..start+frames*ch]);
        for s in buffer[frames*ch..want.min(buffer.len()/ch)*ch].iter_mut() { *s = 0.0; }
        self.position += frames as i64;
        *length = frames as i32;
        *eos = self.position >= self.frames();
    }
}


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `ICaptureDeviceFactory` interface (upstream pure-virtual class).
pub trait ICaptureDeviceFactory: Send {
    fn open_device(&mut self, specs: Specs, buffersize: i32) -> Option<ReaderHandle>;
    fn set_name(&mut self, name: &str);
}
pub type CaptureFactoryHandle = Arc<Mutex<dyn ICaptureDeviceFactory>>;

/// Capture factory producing silence (devices/ICaptureDeviceFactory.h).
#[derive(Debug, Clone, Default)]
pub struct DefaultCaptureFactory { pub name: String }
impl ICaptureDeviceFactory for DefaultCaptureFactory {
    fn open_device(&self, specs: Specs, buffersize: i32) -> Option<ReaderHandle> { Some(Arc::new(Mutex::new(BufferReader::silence(buffersize.max(1) as usize, specs)))) }
    fn set_name(&mut self, name: &str) { self.name = name.to_string(); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factory_opens() {
        let mut factory = DefaultCaptureFactory::default();
        factory.set_name("test");
        assert!(factory.open_device(Specs::default(), 1024).is_some());
    }
}
