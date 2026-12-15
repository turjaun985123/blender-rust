//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/VolumeStorage.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/VolumeStorage.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 39;

/// Conversion status of this file.
pub const STATUS: &str = "written";
use std::sync::{Arc, Mutex};
/// Shared volume value: many readers observe one storage.
#[derive(Clone, Debug)]
pub struct VolumeStorage { inner: Arc<Mutex<f32>> }
impl VolumeStorage {
    pub fn new(volume: f32) -> Self {
        Self { inner: Arc::new(Mutex::new(volume.max(0.0))) }
    }
    pub fn get_volume(&self) -> f32 { *self.inner.lock().unwrap() }
    pub fn set_volume(&self, volume: f32) {
        *self.inner.lock().unwrap() = volume.max(0.0);
    }
}
impl Default for VolumeStorage { fn default() -> Self { Self::new(1.0) } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn shared_volume() {
        let a = VolumeStorage::new(0.5);
        let b = a.clone();
        b.set_volume(0.25);
        assert_eq!(a.get_volume(), 0.25);
    }
}
