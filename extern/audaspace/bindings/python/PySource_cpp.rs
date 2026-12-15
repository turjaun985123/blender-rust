//! Python Source: azimuth/elevation/distance properties for binaural playback.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PySource.cpp` (267 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PySource.cpp";
pub const ORIGINAL_LINES: u32 = 267;
pub const STATUS: &str = "written-partial: CPython object glue (argument parsing, refcounting, NumPy arrays) and underlying audaspace engine object not ported; state and validation logic implemented";

/// Argument shape of `aud.Source(azimuth, elevation, distance)` — all optional.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SourceArgs { pub azimuth: f32, pub elevation: f32, pub distance: f32 }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PySource { azimuth: f32, elevation: f32, distance: f32 }
impl PySource {
    pub fn new(args: SourceArgs) -> Result<Self, String> {
        for (name, v) in [("azimuth", args.azimuth), ("elevation", args.elevation), ("distance", args.distance)] {
            if !v.is_finite() { return Err(format!("{name} must be finite")); }
        }
        if args.distance < 0.0 { return Err("distance must be >= 0".into()); }
        Ok(Self { azimuth: args.azimuth, elevation: args.elevation, distance: args.distance })
    }
    pub fn azimuth(&self) -> f32 { self.azimuth }
    pub fn elevation(&self) -> f32 { self.elevation }
    pub fn distance(&self) -> f32 { self.distance }
    pub fn set_azimuth(&mut self, v: f32) { if v.is_finite() { self.azimuth = v; } }
    pub fn set_elevation(&mut self, v: f32) { if v.is_finite() { self.elevation = v; } }
    pub fn set_distance(&mut self, v: f32) { if v.is_finite() && v >= 0.0 { self.distance = v; } }
    /// Unit direction the source lies in (degrees in, x right / y up / z back).
    pub fn direction(&self) -> [f32; 3] {
        let az = self.azimuth.to_radians(); let el = self.elevation.to_radians();
        [el.cos() * az.sin(), el.sin(), el.cos() * az.cos()]
    }
    /// Interaural level hint: sources to the side are louder in that ear.
    pub fn ear_gains(&self) -> (f32, f32) {
        let pan = self.direction()[0].clamp(-1.0, 1.0);
        let att = 1.0 / (1.0 + self.distance);
        ((1.0 - pan) * 0.5 * att, (1.0 + pan) * 0.5 * att)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn source_props() {
        let mut s = PySource::new(SourceArgs{azimuth:90.0,elevation:0.0,distance:1.0}).unwrap();
        assert!((s.direction()[0] - 1.0).abs() < 1e-6);
        let (l, r) = s.ear_gains();
        assert!(r > l);
        s.set_distance(-2.0); assert_eq!(s.distance(), 1.0);
        assert!(PySource::new(SourceArgs{distance:-1.0,..Default::default()}).is_err());
    }
}
