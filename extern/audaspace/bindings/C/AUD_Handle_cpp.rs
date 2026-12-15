//! Rust counterpart of audaspace `AUD_Handle.cpp`
//! (Apache-2.0, © Jörg Müller).
//!
//! Each C++ function forwards to the `aud::IHandle`/`I3DHandle`
//! behind the opaque pointer, converting exceptions to a 0 return
//! and non-3D handles to failure for 3D properties. Here a handle
//! is a concrete state object: transport state machine, position
//! advancing with pitch, loop counting, and the full 3D parameter
//! set with the same acceptance rules.

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_Handle.cpp";
pub const ORIGINAL_LINES: u32 = 384;
pub const STATUS: &str =
    "written-partial: aud::IHandle/I3DHandle device mixing (sample rendering, resampling) not ported; handle state/parameter logic provided";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum Status {
    #[default]
    Invalid = 0,
    Playing = 1,
    Paused = 2,
    Stopped = 3,
}

/// A playing sound instance.
#[derive(Debug, Clone, PartialEq)]
pub struct Handle {
    status: Status,
    /// Sound length in seconds; `f64::INFINITY` for endless sounds.
    length: f64,
    position: f64,
    /// Remaining loops: -1 forever, 0 = last play.
    loop_count: i32,
    keep: bool,
    pitch: f32,
    volume: f32,
    volume_minimum: f32,
    volume_maximum: f32,
    // 3D source parameters.
    attenuation: f32,
    cone_angle_inner: f32,
    cone_angle_outer: f32,
    cone_volume_outer: f32,
    distance_maximum: f32,
    distance_reference: f32,
    location: [f32; 3],
    orientation: [f32; 4],
    relative: bool,
    velocity: [f32; 3],
}

impl Handle {
    /// A freshly started handle (as returned by `AUD_Device_play`).
    pub fn new(length_seconds: f64, keep: bool) -> Self {
        Self {
            status: Status::Playing,
            length: if length_seconds > 0.0 { length_seconds } else { f64::INFINITY },
            position: 0.0,
            loop_count: 0,
            keep,
            pitch: 1.0,
            volume: 1.0,
            volume_minimum: 0.0,
            volume_maximum: 1.0,
            attenuation: 1.0,
            cone_angle_inner: 360.0,
            cone_angle_outer: 360.0,
            cone_volume_outer: 0.0,
            distance_maximum: f32::MAX,
            distance_reference: 1.0,
            location: [0.0; 3],
            orientation: [1.0, 0.0, 0.0, 0.0],
            relative: false,
            velocity: [0.0; 3],
        }
    }

    pub fn status(&self) -> Status {
        self.status
    }

    pub fn pause(&mut self) -> bool {
        if self.status == Status::Playing {
            self.status = Status::Paused;
            true
        } else {
            false
        }
    }

    pub fn resume(&mut self) -> bool {
        match self.status {
            Status::Paused => {
                self.status = Status::Playing;
                true
            }
            // A kept, stopped handle can be restarted.
            Status::Stopped if self.keep => {
                self.position = 0.0;
                self.status = Status::Playing;
                true
            }
            _ => false,
        }
    }

    pub fn stop(&mut self) -> bool {
        if matches!(self.status, Status::Playing | Status::Paused) {
            self.status = if self.keep { Status::Stopped } else { Status::Invalid };
            true
        } else {
            false
        }
    }

    pub fn position(&self) -> f64 {
        self.position
    }

    pub fn set_position(&mut self, value: f64) -> bool {
        if !value.is_finite() || value < 0.0 || self.status == Status::Invalid {
            return false;
        }
        self.position = value.min(self.length);
        true
    }

    /// Advance by `seconds` of wall time (mixing thread in C++):
    /// position moves at pitch rate; reaching the end consumes a
    /// loop or stops/invalidates the handle depending on `keep`.
    pub fn advance(&mut self, seconds: f64) {
        if self.status != Status::Playing || !seconds.is_finite() || seconds <= 0.0 {
            return;
        }
        self.position += seconds * self.pitch as f64;
        while self.position >= self.length {
            if self.loop_count != 0 {
                if self.loop_count > 0 {
                    self.loop_count -= 1;
                }
                self.position -= self.length;
            } else {
                self.position = self.length;
                self.status = if self.keep { Status::Stopped } else { Status::Invalid };
                break;
            }
        }
    }

    pub fn loop_count(&self) -> i32 {
        self.loop_count
    }
    pub fn set_loop_count(&mut self, value: i32) -> bool {
        self.loop_count = value;
        true
    }
    pub fn keep(&self) -> bool {
        self.keep
    }
    pub fn set_keep(&mut self, value: bool) -> bool {
        self.keep = value;
        true
    }

    pub fn pitch(&self) -> f32 {
        self.pitch
    }
    pub fn set_pitch(&mut self, value: f32) -> bool {
        if value.is_finite() && value > 0.0 {
            self.pitch = value;
            true
        } else {
            false
        }
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }
    pub fn set_volume(&mut self, value: f32) -> bool {
        if value.is_finite() && value >= 0.0 {
            self.volume = value;
            true
        } else {
            false
        }
    }
    pub fn volume_minimum(&self) -> f32 {
        self.volume_minimum
    }
    pub fn set_volume_minimum(&mut self, value: f32) -> bool {
        if value.is_finite() && value >= 0.0 {
            self.volume_minimum = value;
            true
        } else {
            false
        }
    }
    pub fn volume_maximum(&self) -> f32 {
        self.volume_maximum
    }
    pub fn set_volume_maximum(&mut self, value: f32) -> bool {
        if value.is_finite() && value >= 0.0 {
            self.volume_maximum = value;
            true
        } else {
            false
        }
    }
    /// Volume as applied in the mix, clamped to [minimum, maximum].
    pub fn effective_volume(&self) -> f32 {
        let hi = self.volume_maximum.max(self.volume_minimum);
        self.volume.clamp(self.volume_minimum, hi)
    }

    // ---- 3D parameters (fail on invalid values, as in C) ----

    pub fn attenuation(&self) -> f32 {
        self.attenuation
    }
    pub fn set_attenuation(&mut self, value: f32) -> bool {
        if value.is_finite() && value >= 0.0 {
            self.attenuation = value;
            true
        } else {
            false
        }
    }
    pub fn cone_angle_inner(&self) -> f32 {
        self.cone_angle_inner
    }
    pub fn set_cone_angle_inner(&mut self, value: f32) -> bool {
        if (0.0..=360.0).contains(&value) {
            self.cone_angle_inner = value;
            true
        } else {
            false
        }
    }
    pub fn cone_angle_outer(&self) -> f32 {
        self.cone_angle_outer
    }
    pub fn set_cone_angle_outer(&mut self, value: f32) -> bool {
        if (0.0..=360.0).contains(&value) {
            self.cone_angle_outer = value;
            true
        } else {
            false
        }
    }
    pub fn cone_volume_outer(&self) -> f32 {
        self.cone_volume_outer
    }
    pub fn set_cone_volume_outer(&mut self, value: f32) -> bool {
        if value.is_finite() && value >= 0.0 {
            self.cone_volume_outer = value;
            true
        } else {
            false
        }
    }
    pub fn distance_maximum(&self) -> f32 {
        self.distance_maximum
    }
    pub fn set_distance_maximum(&mut self, value: f32) -> bool {
        if value.is_finite() && value >= 0.0 {
            self.distance_maximum = value;
            true
        } else {
            false
        }
    }
    pub fn distance_reference(&self) -> f32 {
        self.distance_reference
    }
    pub fn set_distance_reference(&mut self, value: f32) -> bool {
        if value.is_finite() && value > 0.0 {
            self.distance_reference = value;
            true
        } else {
            false
        }
    }
    pub fn location(&self) -> [f32; 3] {
        self.location
    }
    pub fn set_location(&mut self, value: [f32; 3]) -> bool {
        if value.iter().all(|c| c.is_finite()) {
            self.location = value;
            true
        } else {
            false
        }
    }
    pub fn orientation(&self) -> [f32; 4] {
        self.orientation
    }
    pub fn set_orientation(&mut self, value: [f32; 4]) -> bool {
        let len2: f32 = value.iter().map(|c| c * c).sum();
        if len2.is_finite() && len2 > f32::EPSILON {
            let inv = 1.0 / len2.sqrt();
            self.orientation = [value[0] * inv, value[1] * inv, value[2] * inv, value[3] * inv];
            true
        } else {
            false
        }
    }
    pub fn relative(&self) -> bool {
        self.relative
    }
    pub fn set_relative(&mut self, value: bool) -> bool {
        self.relative = value;
        true
    }
    pub fn velocity(&self) -> [f32; 3] {
        self.velocity
    }
    pub fn set_velocity(&mut self, value: [f32; 3]) -> bool {
        if value.iter().all(|c| c.is_finite()) {
            self.velocity = value;
            true
        } else {
            false
        }
    }

    /// Distance from a listener position (relative handles are
    /// already listener-relative, so their location is the offset).
    pub fn distance_to(&self, listener: [f32; 3]) -> f32 {
        let base = if self.relative { [0.0; 3] } else { listener };
        let d = [
            self.location[0] - base[0],
            self.location[1] - base[1],
            self.location[2] - base[2],
        ];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transport_and_keep_semantics() {
        let mut h = Handle::new(2.0, false);
        assert!(h.pause() && !h.pause());
        assert!(h.resume());
        assert!(h.stop());
        assert_eq!(h.status(), Status::Invalid); // not kept
        assert!(!h.resume());

        let mut h = Handle::new(2.0, true);
        assert!(h.stop());
        assert_eq!(h.status(), Status::Stopped);
        assert!(h.resume()); // kept handles restart
        assert_eq!(h.position(), 0.0);
    }

    #[test]
    fn advance_loops_and_ends() {
        let mut h = Handle::new(1.0, false);
        h.set_loop_count(1);
        h.advance(1.5);
        assert_eq!(h.status(), Status::Playing);
        assert!((h.position() - 0.5).abs() < 1e-9);
        assert_eq!(h.loop_count(), 0);
        h.advance(1.0);
        assert_eq!(h.status(), Status::Invalid);

        let mut h = Handle::new(1.0, false);
        h.set_loop_count(-1); // forever
        h.advance(10.25);
        assert_eq!(h.status(), Status::Playing);
        assert!((h.position() - 0.25).abs() < 1e-9);
    }

    #[test]
    fn pitch_scales_position_and_validates() {
        let mut h = Handle::new(10.0, false);
        assert!(!h.set_pitch(0.0));
        assert!(h.set_pitch(2.0));
        h.advance(1.0);
        assert_eq!(h.position(), 2.0);
    }

    #[test]
    fn parameter_validation_and_volume_clamp() {
        let mut h = Handle::new(1.0, false);
        assert!(!h.set_cone_angle_inner(400.0));
        assert!(h.set_cone_angle_inner(90.0));
        assert!(!h.set_location([f32::NAN, 0.0, 0.0]));
        assert!(h.set_orientation([2.0, 0.0, 0.0, 0.0]));
        assert_eq!(h.orientation(), [1.0, 0.0, 0.0, 0.0]);
        h.set_volume(2.0);
        assert_eq!(h.effective_volume(), 1.0); // default maximum
        h.set_volume_maximum(3.0);
        assert_eq!(h.effective_volume(), 2.0);
    }
}
