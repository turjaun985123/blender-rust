//! Declarations of the C source API: opaque handle plus create/free/accessors.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/C/AUD_Source.h` (84 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_Source.h";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written";

/// Opaque handle as seen by C callers (a shared pointer in the implementation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AudSourceHandle(pub u64);
pub const FUNCTION_NAMES: [&str; 8] = [
    "AUD_Source_create", "AUD_Source_free", "AUD_Source_getAzimuth",
    "AUD_Source_getElevation", "AUD_Source_getDistance", "AUD_Source_setAzimuth",
    "AUD_Source_setElevation", "AUD_Source_setDistance",
];
/// Parameters accepted by `AUD_Source_create`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SourceParams { pub azimuth: f32, pub elevation: f32, pub distance: f32 }
impl SourceParams {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.azimuth.is_finite() { return Err("azimuth must be finite"); }
        if !(-90.0..=90.0).contains(&self.elevation) { return Err("elevation outside [-90, 90]"); }
        if !self.distance.is_finite() || self.distance < 0.0 { return Err("distance must be >= 0"); }
        Ok(())
    }
}
/// The accessor surface every implementation of this header must provide.
pub trait SourceApi {
    fn get_azimuth(&self) -> f32;
    fn get_elevation(&self) -> f32;
    fn get_distance(&self) -> f32;
    fn set_azimuth(&mut self, azimuth: f32);
    fn set_elevation(&mut self, elevation: f32);
    fn set_distance(&mut self, distance: f32);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn validation() {
        assert!(SourceParams{azimuth:0.0,elevation:0.0,distance:1.0}.validate().is_ok());
        assert!(SourceParams{azimuth:0.0,elevation:91.0,distance:1.0}.validate().is_err());
        assert_eq!(FUNCTION_NAMES.len(), 8);
    }
}
