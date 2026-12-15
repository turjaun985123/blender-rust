//! Rust port of upstream Blender file `extern/audaspace/include/devices/I3DHandle.h`.
//!
//! The I3DHandle interface.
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
pub const ORIGINAL_PATH: &str = "extern/audaspace/include/devices/I3DHandle.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 232;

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


/// Distance attenuation gain for the OpenAL-style distance models.
/// `model`: 0 invalid, 1 inverse, 2 inverse-clamped, 3 linear,
/// 4 linear-clamped, 5 exponent, 6 exponent-clamped.
pub fn attenuation_gain(model: i32, distance: f32, reference: f32, maximum: f32, rolloff: f32) -> f32 {
    let d = distance.max(0.0);
    let r = reference.max(0.001);
    let gain = match model {
        1 => r / (r + rolloff.max(0.0) * (d - r).max(0.0)),
        2 => { let dc = d.clamp(r, maximum.max(r)); r / (r + rolloff.max(0.0) * (dc - r)) }
        3 => 1.0 - rolloff.max(0.0) * (d - r) / (maximum - r).max(0.001),
        4 => { let dc = d.clamp(r, maximum.max(r)); 1.0 - rolloff.max(0.0) * (dc - r) / (maximum - r).max(0.001) }
        5 => (d.max(0.001) / r).powf(-rolloff.max(0.0)),
        6 => { let dc = d.clamp(r, maximum.max(r)); (dc / r).powf(-rolloff.max(0.0)) }
        _ => 1.0,
    };
    gain.clamp(0.0, 1.0)
}

/// `I3DHandle` interface (upstream pure-virtual class).
pub trait I3DHandle: Send {
    fn get_location(&mut self) -> Vector3;
    fn set_location(&mut self, location: &Vector3) -> bool;
    fn get_velocity(&mut self) -> Vector3;
    fn set_velocity(&mut self, velocity: &Vector3) -> bool;
    fn get_orientation(&mut self) -> Quaternion;
    fn set_orientation(&mut self, orientation: &Quaternion) -> bool;
    fn is_relative(&mut self) -> bool;
    fn set_relative(&mut self, relative: bool) -> bool;
    fn get_volume_maximum(&mut self) -> f32;
    fn set_volume_maximum(&mut self, volume: f32) -> bool;
    fn get_volume_minimum(&mut self) -> f32;
    fn set_volume_minimum(&mut self, volume: f32) -> bool;
    fn get_distance_maximum(&mut self) -> f32;
    fn set_distance_maximum(&mut self, distance: f32) -> bool;
    fn get_distance_reference(&mut self) -> f32;
    fn set_distance_reference(&mut self, distance: f32) -> bool;
    fn get_attenuation(&mut self) -> f32;
    fn set_attenuation(&mut self, factor: f32) -> bool;
    fn get_cone_angle_outer(&mut self) -> f32;
    fn set_cone_angle_outer(&mut self, angle: f32) -> bool;
    fn get_cone_angle_inner(&mut self) -> f32;
    fn set_cone_angle_inner(&mut self, angle: f32) -> bool;
    fn get_cone_volume_outer(&mut self) -> f32;
    fn set_cone_volume_outer(&mut self, volume: f32) -> bool;
}
pub type Handle3DHandle = Arc<Mutex<dyn I3DHandle>>;

/// Concrete 3D source state with distance/cone attenuation.
#[derive(Debug, Clone)]
pub struct Source3DState {
    pub location: Vector3, pub velocity: Vector3, pub orientation: Quaternion,
    pub relative: bool, pub volume_maximum: f32, pub volume_minimum: f32,
    pub distance_maximum: f32, pub distance_reference: f32, pub attenuation: f32,
    pub cone_angle_outer: f32, pub cone_angle_inner: f32, pub cone_volume_outer: f32,
}
impl Default for Source3DState {
    fn default() -> Self { Self { location: Vector3::default(), velocity: Vector3::default(), orientation: Quaternion::identity(), relative: false, volume_maximum: 1.0, volume_minimum: 0.0, distance_maximum: 0.0, distance_reference: 1.0, attenuation: 1.0, cone_angle_outer: 360.0, cone_angle_inner: 360.0, cone_volume_outer: 1.0 } }
}
impl Source3DState {
    /// Gain at a listener position under the given distance model, with cone.
    pub fn gain_at(&self, listener: Vector3, model: i32) -> f32 {
        let to_listener = listener.sub(&self.location);
        let distance = to_listener.length();
        let mut gain = attenuation_gain(model, distance, self.distance_reference, self.distance_maximum, self.attenuation);
        if self.cone_angle_outer < 360.0 && distance > 0.0 {
            let forward = self.orientation.rotate(Vector3::new(0.0, 0.0, -1.0)).normalized();
            let cos_angle = forward.dot(&to_listener.normalized()).clamp(-1.0, 1.0);
            let angle = cos_angle.acos().to_degrees() * 2.0;
            if angle > self.cone_angle_outer { gain *= self.cone_volume_outer; }
            else if angle > self.cone_angle_inner {
                let x = (angle - self.cone_angle_inner) / (self.cone_angle_outer - self.cone_angle_inner).max(0.001);
                gain *= 1.0 + (self.cone_volume_outer - 1.0) * x;
            }
        }
        gain.clamp(self.volume_minimum, self.volume_maximum.max(self.volume_minimum))
    }
}
impl I3DHandle for Source3DState {
    fn get_location(&mut self) -> Vector3 { self.location }
    fn set_location(&mut self, location: Vector3) -> bool { self.location = location; true }
    fn get_velocity(&mut self) -> Vector3 { self.velocity }
    fn set_velocity(&mut self, velocity: Vector3) -> bool { self.velocity = velocity; true }
    fn get_orientation(&mut self) -> Quaternion { self.orientation }
    fn set_orientation(&mut self, orientation: Quaternion) -> bool { self.orientation = orientation.normalized(); true }
    fn is_relative(&mut self) -> bool { self.relative }
    fn set_relative(&mut self, relative: bool) -> bool { self.relative = relative; true }
    fn get_volume_maximum(&mut self) -> f32 { self.volume_maximum }
    fn set_volume_maximum(&mut self, volume: f32) -> bool { if volume < 0.0 { return false; } self.volume_maximum = volume; true }
    fn get_volume_minimum(&mut self) -> f32 { self.volume_minimum }
    fn set_volume_minimum(&mut self, volume: f32) -> bool { if volume < 0.0 { return false; } self.volume_minimum = volume.min(self.volume_maximum); true }
    fn get_distance_maximum(&mut self) -> f32 { self.distance_maximum }
    fn set_distance_maximum(&mut self, distance: f32) -> bool { if distance < 0.0 { return false; } self.distance_maximum = distance; true }
    fn get_distance_reference(&mut self) -> f32 { self.distance_reference }
    fn set_distance_reference(&mut self, distance: f32) -> bool { if distance <= 0.0 { return false; } self.distance_reference = distance; true }
    fn get_attenuation(&mut self) -> f32 { self.attenuation }
    fn set_attenuation(&mut self, factor: f32) -> bool { if factor < 0.0 { return false; } self.attenuation = factor; true }
    fn get_cone_angle_outer(&mut self) -> f32 { self.cone_angle_outer }
    fn set_cone_angle_outer(&mut self, angle: f32) -> bool { self.cone_angle_outer = angle.clamp(0.0, 360.0); true }
    fn get_cone_angle_inner(&mut self) -> f32 { self.cone_angle_inner }
    fn set_cone_angle_inner(&mut self, angle: f32) -> bool { self.cone_angle_inner = angle.clamp(0.0, self.cone_angle_outer); true }
    fn get_cone_volume_outer(&mut self) -> f32 { self.cone_volume_outer }
    fn set_cone_volume_outer(&mut self, volume: f32) -> bool { self.cone_volume_outer = volume.clamp(0.0, 1.0); true }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_attenuates_with_distance() {
        let mut source = Source3DState::default();
        assert!(source.set_location(Vector3::new(10.0, 0.0, 0.0)));
        let near = source.gain_at(Vector3::new(9.0, 0.0, 0.0), 2);
        let far = source.gain_at(Vector3::default(), 2);
        assert!(near > far);
        assert!(!source.set_distance_reference(0.0));
    }
}
