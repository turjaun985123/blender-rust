//! Rust counterpart of audaspace C-binding header `AUD_HRTF.h`.
//! Audaspace © Jörg Müller, Apache-2.0. Only present with convolution
//! support (`WITH_CONVOLUTION`, i.e. FFTW found at build time).
//!
//! The C API is three functions over an opaque `AUD_HRTF*` (a
//! `shared_ptr<aud::HRTF>`): create, free, and add an impulse response
//! taken from a sound at a given azimuth/elevation. Here that surface
//! is a trait plus the angle conventions the implementation relies on.

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_HRTF.h";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

/// Opaque sound handle (`AUD_Sound*` in C); the concrete sound type
/// lives in the `AUD_Sound` module, so the header only names it.
pub trait SoundRef {}

/// `AUD_HRTF_create` / `AUD_HRTF_free` /
/// `AUD_HRTF_addImpulseResponseFromSound`.
pub trait HrtfSet {
    type Sound: SoundRef;

    fn new() -> Self
    where
        Self: Sized;

    /// Add the impulse response contained in `sound` for a source at
    /// `azimuth`/`elevation` degrees. Azimuth 0 is in front, positive
    /// towards the left ear; elevation 0 is ear level, positive up.
    /// Angles are normalised by [`normalize_angles`] before storage.
    fn add_impulse_response_from_sound(&mut self, sound: &Self::Sound, azimuth: f32, elevation: f32);

    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Wrap azimuth into `(-180, 180]` and clamp elevation to `[-90, 90]`,
/// the domain over which measured HRTF sets are defined. Non-finite
/// input collapses to straight-ahead (0, 0) rather than poisoning
/// nearest-neighbour lookup with NaN comparisons.
pub fn normalize_angles(azimuth: f32, elevation: f32) -> (f32, f32) {
    if !azimuth.is_finite() || !elevation.is_finite() {
        return (0.0, 0.0);
    }
    let mut az = azimuth % 360.0;
    if az > 180.0 {
        az -= 360.0;
    } else if az <= -180.0 {
        az += 360.0;
    }
    (az, elevation.clamp(-90.0, 90.0))
}

/// Angular distance in degrees between two directions, used to pick
/// the closest measured impulse response for a source position.
/// Azimuth difference is measured the short way around the circle and
/// scaled by `cos(elevation)` so azimuth matters less near the poles,
/// where all azimuths converge.
pub fn angular_distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    let (az_a, el_a) = normalize_angles(a.0, a.1);
    let (az_b, el_b) = normalize_angles(b.0, b.1);
    let mut d_az = (az_a - az_b).abs();
    if d_az > 180.0 {
        d_az = 360.0 - d_az;
    }
    let mean_el_rad = ((el_a + el_b) * 0.5).to_radians();
    let dx = d_az * mean_el_rad.cos();
    let dy = el_a - el_b;
    (dx * dx + dy * dy).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn azimuth_wraps_and_elevation_clamps() {
        assert_eq!(normalize_angles(270.0, 120.0), (-90.0, 90.0));
        assert_eq!(normalize_angles(-270.0, -120.0), (90.0, -90.0));
        assert_eq!(normalize_angles(180.0, 0.0), (180.0, 0.0));
        assert_eq!(normalize_angles(f32::NAN, 10.0), (0.0, 0.0));
    }

    #[test]
    fn distance_is_short_way_and_pole_aware() {
        assert!((angular_distance((170.0, 0.0), (-170.0, 0.0)) - 20.0).abs() < 1e-4);
        // Near the pole a 180-degree azimuth swing is almost no move.
        assert!(angular_distance((0.0, 89.0), (180.0, 89.0)) < 4.0);
        assert_eq!(angular_distance((30.0, 10.0), (30.0, 10.0)), 0.0);
    }
}
