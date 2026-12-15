//! Python Handle: playback state and full 3D source properties.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PyHandle.cpp` (1124 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PyHandle.cpp";
pub const ORIGINAL_LINES: u32 = 1124;
pub const STATUS: &str = "written-partial: CPython object glue (argument parsing, refcounting, NumPy arrays) and underlying audaspace engine object not ported; state and validation logic implemented";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Status { Invalid=0, Playing=1, Paused=2, Stopped=3 }
impl Status { pub fn is_active(self) -> bool { matches!(self, Self::Playing | Self::Paused) } }
/// A playing sound. `loop_count`: 0 = play once, -1 = loop forever.
#[derive(Debug, Clone, PartialEq)]
pub struct PyHandle {
    status: Status,
    position: f64,
    pub duration: f64,
    volume: f32, pitch: f32,
    pub loop_count: i32,
    pub location: [f32; 3], pub velocity: [f32; 3], pub orientation: [f32; 4],
    pub relative: bool,
    pub volume_minimum: f32, pub volume_maximum: f32,
    pub distance_reference: f32, pub distance_maximum: f32, pub attenuation: f32,
    pub cone_angle_inner: f32, pub cone_angle_outer: f32, pub cone_volume_outer: f32,
    pub keep: bool,
}
impl PyHandle {
    pub fn new(duration: f64) -> Self {
        Self { status: Status::Playing, position: 0.0, duration: duration.max(0.0),
            volume: 1.0, pitch: 1.0, loop_count: 0,
            location: [0.0;3], velocity: [0.0;3], orientation: [0.0,0.0,-1.0,0.0],
            relative: false, volume_minimum: 0.0, volume_maximum: 1.0,
            distance_reference: 1.0, distance_maximum: f32::MAX, attenuation: 1.0,
            cone_angle_inner: 360.0, cone_angle_outer: 360.0, cone_volume_outer: 0.0,
            keep: false }
    }
    pub fn status(&self) -> Status { self.status }
    pub fn position(&self) -> f64 { self.position }
    pub fn volume(&self) -> f32 { self.volume }
    pub fn set_volume(&mut self, v: f32) { if v.is_finite() { self.volume = v.max(0.0); } }
    pub fn pitch(&self) -> f32 { self.pitch }
    pub fn set_pitch(&mut self, v: f32) { if v.is_finite() && v > 0.0 { self.pitch = v; } }
    pub fn pause(&mut self) -> bool {
        if self.status == Status::Playing { self.status = Status::Paused; true } else { false }
    }
    pub fn resume(&mut self) -> bool {
        if self.status == Status::Paused { self.status = Status::Playing; true } else { false }
    }
    pub fn stop(&mut self) {
        self.status = if self.keep { Status::Stopped } else { Status::Invalid };
        self.position = 0.0;
    }
    /// Advance playback by `dt` seconds of wall time (scaled by pitch),
    /// wrapping or stopping at the end according to loop_count.
    pub fn advance(&mut self, dt: f64) {
        if self.status != Status::Playing || self.duration <= 0.0 { return; }
        self.position += dt.max(0.0) * self.pitch as f64;
        while self.position >= self.duration {
            if self.loop_count == 0 {
                self.position = self.duration;
                self.status = if self.keep { Status::Stopped } else { Status::Invalid };
                return;
            }
            if self.loop_count > 0 { self.loop_count -= 1; }
            self.position -= self.duration;
        }
        // Integrate 3D motion while playing.
        for i in 0..3 { self.location[i] += self.velocity[i] * dt as f32; }
    }
    /// Effective volume after min/max clamping.
    pub fn effective_volume(&self) -> f32 {
        self.volume.clamp(self.volume_minimum.min(self.volume_maximum),
                          self.volume_minimum.max(self.volume_maximum))
    }
    /// Cone gain for a listener at `angle_deg` from the source direction.
    pub fn cone_gain(&self, angle_deg: f32) -> f32 {
        let (inner, outer) = (self.cone_angle_inner / 2.0, self.cone_angle_outer / 2.0);
        if angle_deg <= inner { 1.0 }
        else if angle_deg >= outer { self.cone_volume_outer }
        else {
            let t = (angle_deg - inner) / (outer - inner).max(f32::EPSILON);
            1.0 + (self.cone_volume_outer - 1.0) * t
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn playback_lifecycle() {
        let mut h = PyHandle::new(2.0);
        h.advance(1.0); assert_eq!(h.position(), 1.0);
        assert!(h.pause()); h.advance(1.0); assert_eq!(h.position(), 1.0);
        assert!(h.resume());
        h.loop_count = 1; h.advance(1.5);
        assert_eq!(h.position(), 0.5); assert_eq!(h.loop_count, 0);
        h.advance(2.0); assert_eq!(h.status(), Status::Invalid);
        let mut c = PyHandle::new(1.0);
        c.cone_angle_inner = 60.0; c.cone_angle_outer = 120.0; c.cone_volume_outer = 0.2;
        assert_eq!(c.cone_gain(10.0), 1.0);
        assert_eq!(c.cone_gain(90.0), 0.2);
        assert!((c.cone_gain(45.0) - 0.6).abs() < 1e-6);
    }
}
