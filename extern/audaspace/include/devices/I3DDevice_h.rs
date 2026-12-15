//! Rust port of upstream Blender file `extern/audaspace/include/devices/I3DDevice.h`.
//!
//! Defines the I3DDevice interface as well as the different distance models.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/devices/I3DDevice.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 142;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::{Arc, Mutex};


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
/// `I3DDevice` interface (upstream pure-virtual class).
pub trait I3DDevice: Send {
    fn get_listener_location(&self) -> Vector3;
    fn set_listener_location(&mut self, location: &Vector3);
    fn get_listener_velocity(&self) -> Vector3;
    fn set_listener_velocity(&mut self, velocity: &Vector3);
    fn get_listener_orientation(&self) -> Quaternion;
    fn set_listener_orientation(&mut self, orientation: &Quaternion);
    fn get_speed_of_sound(&self) -> f32;
    fn set_speed_of_sound(&mut self, speed: f32);
    fn get_doppler_factor(&self) -> f32;
    fn set_doppler_factor(&mut self, factor: f32);
    fn get_distance_model(&self) -> DistanceModel;
    fn set_distance_model(&mut self, model: DistanceModel);
}
pub type Device3DHandle = Arc<Mutex<dyn I3DDevice>>;

/// Concrete 3D listener state.
#[derive(Debug, Clone)]
pub struct ListenerState {
    pub location: Vector3, pub velocity: Vector3, pub orientation: Quaternion,
    pub speed_of_sound: f32, pub doppler_factor: f32, pub distance_model: DistanceModel,
}
impl Default for ListenerState {
    fn default() -> Self { Self { location: Vector3::default(), velocity: Vector3::default(), orientation: Quaternion::identity(), speed_of_sound: 343.0, doppler_factor: 1.0, distance_model: DistanceModel::InverseClamped } }
}
impl ListenerState {
    /// Doppler pitch factor for a source at `source_pos` moving at `source_vel`.
    pub fn doppler_pitch(&self, source_pos: Vector3, source_vel: Vector3) -> f32 {
        let dir = source_pos.sub(&self.location).normalized();
        let vs = source_vel.dot(&dir);
        let vl = self.velocity.dot(&dir);
        let c = self.speed_of_sound.max(1.0);
        ((c - self.doppler_factor * vl) / (c - self.doppler_factor * vs).max(1.0)).clamp(0.1, 10.0)
    }
}
impl I3DDevice for ListenerState {
    fn get_listener_location(&self) -> Vector3 { self.location }
    fn set_listener_location(&mut self, location: Vector3) { self.location = location; }
    fn get_listener_velocity(&self) -> Vector3 { self.velocity }
    fn set_listener_velocity(&mut self, velocity: Vector3) { self.velocity = velocity; }
    fn get_listener_orientation(&self) -> Quaternion { self.orientation }
    fn set_listener_orientation(&mut self, orientation: Quaternion) { self.orientation = orientation.normalized(); }
    fn get_speed_of_sound(&self) -> f32 { self.speed_of_sound }
    fn set_speed_of_sound(&mut self, speed: f32) { if speed > 0.0 { self.speed_of_sound = speed; } }
    fn get_doppler_factor(&self) -> f32 { self.doppler_factor }
    fn set_doppler_factor(&mut self, factor: f32) { self.doppler_factor = factor.max(0.0); }
    fn get_distance_model(&self) -> DistanceModel { self.distance_model }
    fn set_distance_model(&mut self, model: DistanceModel) { self.distance_model = model; }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listener_defaults_and_doppler() {
        let mut listener = ListenerState::default();
        assert!((listener.get_speed_of_sound() - 343.0).abs() < 1e-6);
        listener.set_listener_location(Vector3::new(1.0, 0.0, 0.0));
        let pitch = listener.doppler_pitch(Vector3::new(11.0, 0.0, 0.0), Vector3::new(-10.0, 0.0, 0.0));
        assert!(pitch > 1.0);
    }
}
