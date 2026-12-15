//! Rust port of upstream Blender file `extern/audaspace/include/fx/HRTF.h`.
//!
//! The HRTF class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/HRTF.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 108;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use std::collections::VecDeque;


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


/// Wrap an angle in degrees to (-180, 180].
pub fn wrap_degrees(mut a: f32) -> f32 { while a <= -180.0 { a += 360.0; } while a > 180.0 { a -= 360.0; } a }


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


/// Named channel positions (Specification.h `Channel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { FrontLeft, FrontRight, FrontCenter, Lfe, RearLeft, RearRight, RearCenter, SideLeft, SideRight }
impl Channel { pub fn index(&self) -> usize { *self as usize } }

/// `HRTF` (upstream bases: none).
#[derive(Clone)]
pub struct HRTF {
    pub hrtfs: HashMap<u32, HashMap<u32, Option<Arc<ImpulseResponse>>>>,
    pub plan: Option<Arc<FFTPlan>>,
    pub specs: Specs,
    pub empty: bool,
}
impl HRTF {
    pub fn new() -> Self {
        Self {
                    hrtfs: HashMap::new(),
                    plan: None,
                    specs: Specs::default(),
                    empty: true,
                }
    }
    pub fn new_with_plan(plan: Option<Arc<FFTPlan>>) -> Self {
        Self {
                    hrtfs: HashMap::new(),
                    plan: plan,
                    specs: Specs::default(),
                    empty: true,
                }
    }
    pub fn add_impulse_response(&mut self, impulse_response: Option<Arc<VecDeque<f32>>>, azimuth: f32, elevation: f32) -> bool {
        let Some(stream) = impulse_response else { return false };
        let samples: Vec<f32> = stream.iter().copied().collect();
        if samples.is_empty() { return false; }
        let ir = ImpulseResponse::from_samples(samples, self.specs);
        self.hrtfs.entry(azimuth.to_bits()).or_default().insert(elevation.to_bits(), Some(Arc::new(ir)));
        self.empty = false;
        true
    }
    pub fn get_impulse_response(&mut self, azimuth: &mut f32, elevation: &mut f32) -> (Option<Arc<ImpulseResponse>>, Option<Arc<ImpulseResponse>>) {
        let mut candidates: Vec<(f32, f32, f32, ImpulseResponse)> = Vec::new();
        for (az_bits, by_el) in &self.hrtfs {
            for (el_bits, ir) in by_el {
                if let Some(ir) = ir {
                    let az = f32::from_bits(*az_bits);
                    let el = f32::from_bits(*el_bits);
                    let dist = wrap_degrees(az - *azimuth).powi(2) + (el - *elevation).powi(2);
                    candidates.push((dist, az, el, (**ir).clone()));
                }
            }
        }
        candidates.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        if candidates.is_empty() { return (None, None); }
        *azimuth = candidates[0].1;
        *elevation = candidates[0].2;
        let first = Some(Arc::new(candidates[0].3.clone()));
        let second = candidates.get(1).map(|c| Arc::new(c.3.clone())).or_else(|| first.clone());
        (first, second)
    }
    pub fn get_specs(&mut self) -> Specs {
        self.specs
    }
    pub fn is_empty(&mut self) -> bool {
        self.empty || self.hrtfs.is_empty()
    }
}
impl Default for HRTF {
    fn default() -> Self {
        Self {
            hrtfs: HashMap::new(),
            plan: None,
            specs: Specs::default(),
            empty: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = HRTF::new();
    }
}
