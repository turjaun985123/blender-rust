//! Example: two-tone siren flying past the listener with velocity/doppler.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/examples/siren2.py` (23 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/examples/siren2.py";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written";

pub const NOTE_LENGTH: f64 = 0.5;
pub const FADE_LENGTH: f64 = 0.05;
pub const RUNTIME: f64 = 10.0;
pub const DISTANCE: f64 = 100.0;
/// Constant fly-by velocity: covers 2 * DISTANCE in RUNTIME seconds.
pub fn velocity() -> f64 { 2.0 * DISTANCE / RUNTIME }
pub fn location_at(t: f64) -> [f64; 3] {
    [-DISTANCE + velocity() * t, 10.0, 0.0]
}
/// Radial velocity towards the listener at the origin (for doppler).
pub fn radial_velocity_at(t: f64) -> f64 {
    let loc = location_at(t);
    let dist = (loc[0]*loc[0] + loc[1]*loc[1]).sqrt();
    -velocity() * loc[0] / dist
}
pub fn frequency_at(t: f64) -> f64 {
    if (t / NOTE_LENGTH) as i64 % 2 == 0 { 880.0 } else { 700.0 }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn flyby() {
        assert_eq!(velocity(), 20.0);
        assert_eq!(location_at(0.0), [-100.0, 10.0, 0.0]);
        assert_eq!(location_at(RUNTIME), [100.0, 10.0, 0.0]);
        assert!(radial_velocity_at(0.0) > 0.0);   // approaching
        assert!(radial_velocity_at(RUNTIME) < 0.0); // receding
    }
}
