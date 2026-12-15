//! C API implementation for a binaural sound source position (spherical coordinates).
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/C/AUD_Source.cpp` (84 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_Source.cpp";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written";

/// A sound source located by azimuth/elevation (degrees) and distance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudSource { azimuth: f32, elevation: f32, distance: f32 }
fn finite_or_zero(v: f32) -> f32 { if v.is_finite() { v } else { 0.0 } }
impl AudSource {
    pub fn create(azimuth: f32, elevation: f32, distance: f32) -> Self {
        Self { azimuth: Self::wrap_azimuth(azimuth), elevation: finite_or_zero(elevation).clamp(-90.0, 90.0),
               distance: finite_or_zero(distance).max(0.0) }
    }
    /// Wrap azimuth into (-180, 180].
    pub fn wrap_azimuth(a: f32) -> f32 {
        if !a.is_finite() { return 0.0; }
        let mut a = a % 360.0;
        if a <= -180.0 { a += 360.0; } else if a > 180.0 { a -= 360.0; }
        a
    }
    pub fn azimuth(&self) -> f32 { self.azimuth }
    pub fn elevation(&self) -> f32 { self.elevation }
    pub fn distance(&self) -> f32 { self.distance }
    pub fn set_azimuth(&mut self, v: f32) { self.azimuth = Self::wrap_azimuth(v); }
    pub fn set_elevation(&mut self, v: f32) { self.elevation = finite_or_zero(v).clamp(-90.0, 90.0); }
    pub fn set_distance(&mut self, v: f32) { self.distance = finite_or_zero(v).max(0.0); }
    /// Cartesian position: x right, y up, z towards listener (front = -z at azimuth 0).
    pub fn to_cartesian(&self) -> [f32; 3] {
        let az = self.azimuth.to_radians(); let el = self.elevation.to_radians();
        [self.distance * el.cos() * az.sin(), self.distance * el.sin(),
         -self.distance * el.cos() * az.cos()]
    }
    pub fn from_cartesian(p: [f32; 3]) -> Self {
        let d = (p[0]*p[0] + p[1]*p[1] + p[2]*p[2]).sqrt();
        if d == 0.0 { return Self::create(0.0, 0.0, 0.0); }
        Self::create(p[0].atan2(-p[2]).to_degrees(), (p[1]/d).asin().to_degrees(), d)
    }
    /// Freeing in the C API drops the shared pointer; here ownership does it.
    pub fn free(self) {}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn wraps_and_clamps() {
        let mut s = AudSource::create(370.0, 120.0, -1.0);
        assert_eq!(s.azimuth(), 10.0); assert_eq!(s.elevation(), 90.0); assert_eq!(s.distance(), 0.0);
        s.set_azimuth(-190.0); assert_eq!(s.azimuth(), 170.0);
    }
    #[test] fn cartesian_roundtrip() {
        let s = AudSource::create(30.0, 10.0, 2.0);
        let t = AudSource::from_cartesian(s.to_cartesian());
        assert!((t.azimuth()-30.0).abs() < 1e-3 && (t.distance()-2.0).abs() < 1e-4);
    }
}
