//! Rust port of upstream Blender file `extern/audaspace/include/fx/Source.h`.
//!
//! The Source class.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/fx/Source.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 109;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::{Arc, Mutex};


/// Wrap an angle in degrees to (-180, 180].
pub fn wrap_degrees(mut a: f32) -> f32 { while a <= -180.0 { a += 360.0; } while a > 180.0 { a -= 360.0; } a }

/// `Source` (upstream bases: none).
pub struct Source {
    pub azimuth: Mutex<f32>,
    pub elevation: Mutex<f32>,
    pub distance: Mutex<f32>,
    pub volume: f32,
}
impl Source {
    pub fn new(azimuth: f32, elevation: f32, distance: f32) -> Self {
        Self {
                    azimuth: Mutex::new(wrap_degrees(azimuth)),
                    elevation: Mutex::new(elevation.clamp(-90.0, 90.0)),
                    distance: Mutex::new(distance.max(0.0)),
                    volume: 1.0,
                }
    }
    pub fn get_azimuth(&self) -> f32 {
        *self.azimuth.lock().unwrap()
    }
    pub fn get_elevation(&self) -> f32 {
        *self.elevation.lock().unwrap()
    }
    pub fn get_distance(&self) -> f32 {
        *self.distance.lock().unwrap()
    }
    pub fn get_volume(&self) -> f32 {
        let d = self.get_distance(); if d <= 1.0 { 1.0 } else { 1.0 / d }
    }
    pub fn set_azimuth(&self, azimuth: f32) {
        *self.azimuth.lock().unwrap() = wrap_degrees(azimuth);
    }
    pub fn set_elevation(&self, elevation: f32) {
        *self.elevation.lock().unwrap() = elevation.clamp(-90.0, 90.0);
    }
    pub fn set_distance(&self, distance: f32) {
        *self.distance.lock().unwrap() = distance.max(0.0);
    }
}
impl Default for Source {
    fn default() -> Self {
        Self {
            azimuth: Mutex::new(0.0),
            elevation: Mutex::new(0.0),
            distance: Mutex::new(0.0),
            volume: 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs() {
        let _value = Source::new(0.5, 0.5, 0.5);
    }

    #[test]
    fn setter_getter_roundtrip() {
        let mut value = Source::new(0.5, 0.5, 0.5);
        value.set_azimuth(0.5);
        assert!((value.get_azimuth() as f64 - 0.5 as f64).abs() < 0.01);
    }
}
