//! Rust port of upstream Blender file `extern/audaspace/include/fx/SoundList.h`.
//!
//! The SoundList class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/SoundList.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 110;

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


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `SoundList` (upstream bases: ISound).
pub struct SoundList {
    pub list: Vec<Option<SoundHandle>>,
    pub random: bool,
    pub index: i32,
    pub mutex: Mutex<()>,
    pub random_mode: bool,
    pub size: i32,
}
impl SoundList {
    pub fn new(random: bool) -> Self {
        Self {
                    list: Vec::new(),
                    random: random,
                    index: -1,
                    mutex: Mutex::new(()),
                    random_mode: false,
                    size: 0,
                }
    }
    pub fn new_with_list_random(list: &mut Vec<Option<SoundHandle>>, random: bool) -> Self {
        Self {
                    list: std::mem::take(list),
                    random: random,
                    index: -1,
                    mutex: Mutex::new(()),
                    random_mode: false,
                    size: 0,
                }
    }
    pub fn create_reader(&mut self) -> Option<ReaderHandle> {
        if self.list.is_empty() { return None; }
        let idx = if self.random {
            self.index = ((self.index as i64 * 1103515245 + 12345).rem_euclid(self.list.len() as i64)) as i32;
            self.index as usize
        } else {
            self.index = (self.index + 1).rem_euclid(self.list.len() as i32);
            self.index as usize
        };
        self.list[idx].as_ref().and_then(|s| s.create_reader())
    }
    pub fn add_sound(&mut self, sound: Option<SoundHandle>) {
        self.list.push(sound);
    }
    pub fn set_random_mode(&mut self, random: bool) {
        self.random = random;
    }
    pub fn get_random_mode(&mut self) -> bool {
        self.random
    }
    pub fn get_size(&mut self) -> i32 {
        self.list.len() as i32
    }
}
impl Default for SoundList {
    fn default() -> Self {
        Self {
            list: Vec::new(),
            random: false,
            index: -1,
            mutex: Mutex::new(()),
            random_mode: false,
            size: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = SoundList::new(true);
    }

    #[test]
    fn create_reader_works() {
        let mut value = SoundList::new(true);
        let _reader = value.create_reader();
    }
}
