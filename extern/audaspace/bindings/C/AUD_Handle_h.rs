//! Rust counterpart of audaspace C-binding header `AUD_Handle.h`.
//! Audaspace © Jörg Müller, Apache-2.0.
//!
//! A handle is one playing instance of a sound on a device. The
//! header declares `AUD_Status` and ~40 `AUD_Handle_*` functions:
//! transport (pause/resume/stop, position, loop count, keep), and
//! the full 3D-source parameter set (location, orientation,
//! velocity, cone angles/volume, reference/maximum distance,
//! attenuation) plus pitch and volume with min/max clamps. Getters
//! that can fail return `int` success in C (vector getters) or a
//! plain value; setters return `int` success.

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_Handle.h";
pub const ORIGINAL_LINES: u32 = 308;
pub const STATUS: &str = "written";

/// `AUD_Status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum Status {
    /// Invalid handle, maybe due to stopping.
    #[default]
    Invalid = 0,
    Playing = 1,
    Paused = 2,
    /// Stopped but kept in the device.
    Stopped = 3,
}

impl Status {
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::Playing,
            2 => Self::Paused,
            3 => Self::Stopped,
            _ => Self::Invalid,
        }
    }
    pub fn is_active(self) -> bool {
        matches!(self, Self::Playing | Self::Paused)
    }
}

/// The complete 3D-source + playback parameter set of a handle, with
/// the defaults audaspace starts a handle with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandleParams {
    pub attenuation: f32,
    pub cone_angle_inner: f32,
    pub cone_angle_outer: f32,
    pub cone_volume_outer: f32,
    pub distance_maximum: f32,
    pub distance_reference: f32,
    pub keep: bool,
    pub location: [f32; 3],
    /// -1 loops forever, 0 plays once (audiospace convention).
    pub loop_count: i32,
    /// Orientation quaternion `(w, x, y, z)`.
    pub orientation: [f32; 4],
    pub pitch: f32,
    pub relative: bool,
    pub velocity: [f32; 3],
    pub volume: f32,
    pub volume_maximum: f32,
    pub volume_minimum: f32,
}

impl Default for HandleParams {
    fn default() -> Self {
        Self {
            attenuation: 1.0,
            cone_angle_inner: 360.0,
            cone_angle_outer: 360.0,
            cone_volume_outer: 0.0,
            distance_maximum: f32::MAX,
            distance_reference: 1.0,
            keep: false,
            location: [0.0; 3],
            loop_count: 0,
            orientation: [1.0, 0.0, 0.0, 0.0],
            pitch: 1.0,
            relative: false,
            velocity: [0.0; 3],
            volume: 1.0,
            volume_maximum: 1.0,
            volume_minimum: 0.0,
        }
    }
}

impl HandleParams {
    /// Volume after min/max clamping, as applied in the mix. The
    /// clamp range itself is sanitised so min > max cannot invert.
    pub fn effective_volume(&self) -> f32 {
        let lo = if self.volume_minimum.is_finite() { self.volume_minimum.max(0.0) } else { 0.0 };
        let hi = if self.volume_maximum.is_finite() {
            self.volume_maximum.max(lo)
        } else {
            f32::MAX
        };
        if self.volume.is_finite() {
            self.volume.clamp(lo, hi)
        } else {
            lo
        }
    }

    /// Cone gain for a listener at `angle_degrees` off the source's
    /// facing axis: full inside the inner cone, `cone_volume_outer`
    /// outside the outer cone, linearly interpolated between.
    pub fn cone_gain(&self, angle_degrees: f32) -> f32 {
        let inner = self.cone_angle_inner.clamp(0.0, 360.0) * 0.5;
        let outer = (self.cone_angle_outer.clamp(0.0, 360.0) * 0.5).max(inner);
        let angle = if angle_degrees.is_finite() { angle_degrees.abs() } else { 0.0 };
        if angle <= inner {
            1.0
        } else if angle >= outer {
            self.cone_volume_outer.clamp(0.0, 1.0)
        } else {
            let t = (angle - inner) / (outer - inner);
            1.0 + t * (self.cone_volume_outer.clamp(0.0, 1.0) - 1.0)
        }
    }
}

/// Validation shared by the setters: each returns whether the C
/// setter would accept the value (finite, in range).
pub fn valid_pitch(pitch: f32) -> bool {
    pitch.is_finite() && pitch > 0.0
}
pub fn valid_cone_angle(degrees: f32) -> bool {
    degrees.is_finite() && (0.0..=360.0).contains(&degrees)
}
pub fn valid_distance(distance: f32) -> bool {
    distance.is_finite() && distance >= 0.0
}
pub fn valid_vector<const N: usize>(v: &[f32; N]) -> bool {
    v.iter().all(|c| c.is_finite())
}

/// The `AUD_Handle_*` surface. `bool` results mirror C `int` success.
pub trait Handle {
    fn pause(&mut self) -> bool;
    fn resume(&mut self) -> bool;
    fn stop(&mut self) -> bool;
    fn status(&self) -> Status;

    fn attenuation(&self) -> f32;
    fn set_attenuation(&mut self, value: f32) -> bool;
    fn cone_angle_inner(&self) -> f32;
    fn set_cone_angle_inner(&mut self, value: f32) -> bool;
    fn cone_angle_outer(&self) -> f32;
    fn set_cone_angle_outer(&mut self, value: f32) -> bool;
    fn cone_volume_outer(&self) -> f32;
    fn set_cone_volume_outer(&mut self, value: f32) -> bool;
    fn distance_maximum(&self) -> f32;
    fn set_distance_maximum(&mut self, value: f32) -> bool;
    fn distance_reference(&self) -> f32;
    fn set_distance_reference(&mut self, value: f32) -> bool;
    fn keep(&self) -> bool;
    fn set_keep(&mut self, value: bool) -> bool;
    fn location(&self) -> [f32; 3];
    fn set_location(&mut self, value: [f32; 3]) -> bool;
    fn loop_count(&self) -> i32;
    fn set_loop_count(&mut self, value: i32) -> bool;
    fn orientation(&self) -> [f32; 4];
    fn set_orientation(&mut self, value: [f32; 4]) -> bool;
    fn pitch(&self) -> f32;
    fn set_pitch(&mut self, value: f32) -> bool;
    /// Position in seconds.
    fn position(&self) -> f64;
    fn set_position(&mut self, value: f64) -> bool;
    fn relative(&self) -> bool;
    fn set_relative(&mut self, value: bool) -> bool;
    fn velocity(&self) -> [f32; 3];
    fn set_velocity(&mut self, value: [f32; 3]) -> bool;
    fn volume(&self) -> f32;
    fn set_volume(&mut self, value: f32) -> bool;
    fn volume_maximum(&self) -> f32;
    fn set_volume_maximum(&mut self, value: f32) -> bool;
    fn volume_minimum(&self) -> f32;
    fn set_volume_minimum(&mut self, value: f32) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_neutral() {
        let p = HandleParams::default();
        assert_eq!(p.effective_volume(), 1.0);
        assert_eq!(p.cone_gain(179.0), 1.0); // 360-degree cone: omni
        assert_eq!(p.loop_count, 0);
    }

    #[test]
    fn volume_clamps_to_min_max() {
        let mut p = HandleParams { volume: 2.0, volume_maximum: 0.5, ..Default::default() };
        assert_eq!(p.effective_volume(), 0.5);
        p.volume = 0.0;
        p.volume_minimum = 0.25;
        assert_eq!(p.effective_volume(), 0.25);
        p.volume = f32::NAN;
        assert_eq!(p.effective_volume(), 0.25);
    }

    #[test]
    fn cone_interpolates_between_angles() {
        let p = HandleParams {
            cone_angle_inner: 60.0,
            cone_angle_outer: 120.0,
            cone_volume_outer: 0.0,
            ..Default::default()
        };
        assert_eq!(p.cone_gain(10.0), 1.0);
        assert!((p.cone_gain(45.0) - 0.5).abs() < 1e-6);
        assert_eq!(p.cone_gain(90.0), 0.0);
    }

    #[test]
    fn validators() {
        assert!(valid_pitch(0.5) && !valid_pitch(0.0) && !valid_pitch(f32::NAN));
        assert!(valid_cone_angle(360.0) && !valid_cone_angle(361.0));
        assert!(valid_vector(&[1.0, 2.0, 3.0]) && !valid_vector(&[f32::INFINITY, 0.0, 0.0]));
    }
}
