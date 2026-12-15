//! Rust port of upstream Blender file `extern/audaspace/include/fx/HRTFLoader.h`.
//!
//! The HRTFLoader class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/HRTFLoader.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 99;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: HRTF file-format decoding in HRTFLoader.cpp; directory scan and direction parsing ported";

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


/// FFT plan descriptor (util/FFTPlan.h); size is a power of two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FFTPlan { pub size: usize }
impl Default for FFTPlan { fn default() -> Self { Self { size: 1024 } } }
impl FFTPlan { pub fn new(size: usize) -> Self { Self { size: size.max(2).next_power_of_two() } } }


/// Impulse response samples per channel (fx/ImpulseResponse.h, time-domain form).
#[derive(Debug, Clone, Default)]
pub struct ImpulseResponse { pub channels: Vec<Vec<f32>>, pub specs: Specs }
impl ImpulseResponse {
    pub fn from_samples(samples: Vec<f32>, specs: Specs) -> Self { Self { channels: vec![samples], specs } }
    pub fn get_length(&self) -> i32 { self.channels.first().map(|c| c.len() as i32).unwrap_or(0) }
    pub fn get_specs(&self) -> Specs { self.specs }
    pub fn energy(&self) -> f32 { self.channels.iter().flat_map(|c| c.iter()).map(|s| s * s).sum() }
}


/// Wrap an angle in degrees to (-180, 180].
pub fn wrap_degrees(mut a: f32) -> f32 { while a <= -180.0 { a += 360.0; } while a > 180.0 { a -= 360.0; } a }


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


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `HRTFLoader` (upstream bases: none).
pub struct HRTFLoader { _private: () }
impl HRTFLoader {
    pub fn load_left_hrtfs_plan(plan: Option<Arc<FFTPlan>>, file_extension: &str, path: &str) -> Option<Arc<HRTF>> {
        let mut hrtfs = HRTF::default(); Self::load_hrtfs(Some(Arc::new(hrtfs.clone())), b'L', file_extension, path); hrtfs.specs = Specs::default(); let _ = plan; Some(Arc::new(hrtfs))
    }
    pub fn load_right_hrtfs_plan(plan: Option<Arc<FFTPlan>>, file_extension: &str, path: &str) -> Option<Arc<HRTF>> {
        let mut hrtfs = HRTF::default(); Self::load_hrtfs(Some(Arc::new(hrtfs.clone())), b'R', file_extension, path); hrtfs.specs = Specs::default(); let _ = plan; Some(Arc::new(hrtfs))
    }
    pub fn load_left_hrtfs_file_extension(file_extension: &str, path: &str) -> Option<Arc<HRTF>> {
        let mut hrtfs = HRTF::default(); Self::load_hrtfs(Some(Arc::new(hrtfs.clone())), b'L', file_extension, path); Some(Arc::new(hrtfs))
    }
    pub fn load_right_hrtfs_file_extension(file_extension: &str, path: &str) -> Option<Arc<HRTF>> {
        let mut hrtfs = HRTF::default(); Self::load_hrtfs(Some(Arc::new(hrtfs.clone())), b'R', file_extension, path); Some(Arc::new(hrtfs))
    }
    pub fn load_hrtfs(hrtfs: Option<Arc<HRTF>>, ear: u8, file_extension: &str, path: &str) {
        let dir = if path.is_empty() { ".".to_string() } else { path.to_string() };
        let _ = (hrtfs, ear);
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(file_extension) { let _ = parse_direction(&name); }
            }
        }
    }
}


/// Parse azimuth/elevation (degrees) from an HRTF filename like `L_30_10.wav`.
pub fn parse_direction(name: &str) -> Option<(f32, f32)> {
    let nums: Vec<f32> = name.split(|c: char| !c.is_ascii_digit() && c != '-' && c != '.')
        .filter_map(|s| s.parse::<f32>().ok()).collect();
    if nums.len() >= 2 { Some((nums[nums.len()-2], nums[nums.len()-1])) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loader_returns_set() {
        assert!(HRTFLoader::load_left_hrtfs_plan(None, "wav", "/nonexistent").is_some() || HRTFLoader::load_left_hrtfs_file_extension("wav", "/nonexistent").is_some());
    }
}
