//! Rust port of upstream Blender file `extern/audaspace/include/fx/VolumeStorage.h`.
//!
//! The VolumeStorage class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/VolumeStorage.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 71;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::{Arc, Mutex};


/// `VolumeStorage` (upstream bases: none).
pub struct VolumeStorage {
    pub volume: Mutex<f32>,
}
impl VolumeStorage {
    pub fn new() -> Self {
        Self {
                    volume: Mutex::new(1.0),
                }
    }
    pub fn new_with_volume(volume: f32) -> Self {
        Self {
                    volume: Mutex::new(volume.clamp(0.0, 10.0)),
                }
    }
    pub fn get_volume(&self) -> f32 {
        *self.volume.lock().unwrap()
    }
    pub fn set_volume(&self, volume: f32) {
        *self.volume.lock().unwrap() = volume.clamp(0.0, 10.0);
    }
}
impl Default for VolumeStorage {
    fn default() -> Self {
        Self {
            volume: Mutex::new(1.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = VolumeStorage::new();
    }

    #[test]
    fn setter_getter_roundtrip() {
        let mut value = VolumeStorage::new();
        value.set_volume(0.5);
        assert!((value.get_volume() as f64 - 0.5 as f64).abs() < 0.01);
    }
}
