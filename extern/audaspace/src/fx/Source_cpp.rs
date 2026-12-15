//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/fx/Source.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/fx/Source.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 71;

/// Conversion status of this file.
pub const STATUS: &str = "written";
/// A 3D sound source: direction, distance and volume.
#[derive(Clone, Copy, Debug)]
pub struct Source {
    azimuth: f32, elevation: f32, distance: f32, volume: f32,
}
impl Source {
    pub fn new(azimuth: f32, elevation: f32, distance: f32, volume: f32) -> Self {
        Self { azimuth, elevation: elevation.clamp(-90.0, 90.0),
               distance: distance.max(0.0), volume: volume.max(0.0) }
    }
    pub fn get_azimuth(&self) -> f32 { self.azimuth }
    pub fn get_elevation(&self) -> f32 { self.elevation }
    pub fn get_distance(&self) -> f32 { self.distance }
    pub fn get_volume(&self) -> f32 { self.volume }
    pub fn set_azimuth(&mut self, a: f32) { self.azimuth = a; }
    pub fn set_elevation(&mut self, e: f32) { self.elevation = e.clamp(-90.0, 90.0); }
    pub fn set_distance(&mut self, d: f32) { self.distance = d.max(0.0); }
    pub fn set_volume(&mut self, v: f32) { self.volume = v.max(0.0); }
    /// Cartesian position (x right, y up, z towards listener) in metres.
    pub fn position(&self) -> (f32, f32, f32) {
        let az = self.azimuth.to_radians();
        let el = self.elevation.to_radians();
        (self.distance * el.cos() * az.sin(),
         self.distance * el.sin(),
         self.distance * el.cos() * az.cos())
    }
    /// Inverse-distance attenuation with a 1 m reference distance.
    pub fn attenuation(&self) -> f32 {
        self.volume / self.distance.max(1.0)
    }
    pub fn from_position(x: f32, y: f32, z: f32, volume: f32) -> Self {
        let distance = (x*x + y*y + z*z).sqrt();
        let azimuth = x.atan2(z).to_degrees();
        let elevation = if distance > 0.0 { (y / distance).asin().to_degrees() } else { 0.0 };
        Self::new(azimuth, elevation, distance, volume)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn source_geometry() {
        let s = Source::new(90.0, 0.0, 2.0, 1.0);
        let (x, y, z) = s.position();
        assert!((x-2.0).abs()<1e-5 && y.abs()<1e-5 && z.abs()<1e-5);
        assert_eq!(s.attenuation(), 0.5);
        let s2 = Source::from_position(0.0, 0.0, 3.0, 1.0);
        assert_eq!(s2.get_distance(), 3.0);
        assert!(s2.get_azimuth().abs() < 1e-5);
    }
}
