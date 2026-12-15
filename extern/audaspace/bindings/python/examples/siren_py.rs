//! Example: two-tone siren circling the listener.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/examples/siren.py` (19 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/examples/siren.py";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written";

pub const NOTE_LENGTH: f64 = 0.5;
pub const FADE_LENGTH: f64 = 0.05;
pub const HIGH_FREQ: f64 = 880.0;
pub const LOW_FREQ: f64 = 700.0;
pub const RUNTIME: f64 = 10.0;
/// Which tone sounds at time `t` (high and low alternate every NOTE_LENGTH).
pub fn frequency_at(t: f64) -> f64 {
    if (t / NOTE_LENGTH) as i64 % 2 == 0 { HIGH_FREQ } else { LOW_FREQ }
}
/// Fade envelope inside one note: fade in, sustain, fade out.
pub fn envelope(t: f64) -> f32 {
    let local = t.rem_euclid(NOTE_LENGTH);
    if local < FADE_LENGTH { (local / FADE_LENGTH) as f32 }
    else if local > NOTE_LENGTH - FADE_LENGTH {
        ((NOTE_LENGTH - local) / FADE_LENGTH) as f32
    } else { 1.0 }
}
/// Handle location: unit circle in the xz-plane, one revolution per second.
pub fn location_at(t: f64) -> [f64; 3] {
    [t.sin(), 0.0, -t.cos()]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn siren() {
        assert_eq!(frequency_at(0.0), HIGH_FREQ);
        assert_eq!(frequency_at(0.6), LOW_FREQ);
        assert_eq!(envelope(0.25), 1.0);
        let loc = location_at(0.0);
        assert_eq!(loc, [0.0, 0.0, -1.0]);
    }
}
