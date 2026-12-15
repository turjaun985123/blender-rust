//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/VolumeSound.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/VolumeSound.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 45;

/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Interleaved sample format: sample rate in Hz and channel count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Specs { pub rate: u32, pub channels: u32 }
impl Specs {
    pub fn new(rate: u32, channels: u32) -> Self {
        assert!(rate > 0, "sample rate must be positive");
        assert!(channels > 0, "channel count must be positive");
        Self { rate, channels }
    }
    pub fn frame_size(&self) -> usize { self.channels as usize }
}
impl Default for Specs { fn default() -> Self { Self { rate: 48_000, channels: 2 } } }

use std::sync::{Arc, Mutex};
/// Sound with a shared, externally adjustable volume.
#[derive(Clone, Debug)]
pub struct VolumeSound {
    data: Vec<f32>, pub specs: Specs, shared_volume: Arc<Mutex<f32>>,
}
impl VolumeSound {
    pub fn new(data: Vec<f32>, specs: Specs, volume: f32) -> Self {
        Self { data, specs, shared_volume: Arc::new(Mutex::new(volume.max(0.0))) }
    }
    pub fn get_shared_volume(&self) -> f32 { *self.shared_volume.lock().unwrap() }
    pub fn set_shared_volume(&self, v: f32) {
        *self.shared_volume.lock().unwrap() = v.max(0.0);
    }
    pub fn shared_handle(&self) -> Arc<Mutex<f32>> { self.shared_volume.clone() }
    pub fn create_reader(&self) -> Vec<f32> {
        let v = self.get_shared_volume();
        self.data.iter().map(|s| s * v).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn volume_sound() {
        let e = VolumeSound::new(vec![1.0], Specs::default(), 0.5);
        assert_eq!(e.create_reader(), vec![0.5]);
        e.set_shared_volume(2.0);
        assert_eq!(e.create_reader(), vec![2.0]);
    }
}
