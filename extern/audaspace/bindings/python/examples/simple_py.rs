//! Example: play a thresholded 440 Hz sine for three seconds.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/examples/simple.py` (7 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/examples/simple.py";
pub const ORIGINAL_LINES: u32 = 7;
pub const STATUS: &str = "written";

pub const FREQUENCY: f64 = 440.0;
pub const PLAY_SECONDS: f64 = 3.0;
/// sine(440).threshold(): a square wave at the sine's zero crossings.
pub fn sample_at(t: f64) -> f32 {
    if (2.0 * std::f64::consts::PI * FREQUENCY * t).sin() >= 0.0 { 1.0 } else { -1.0 }
}
pub fn render(rate: f64) -> Vec<f32> {
    (0..(PLAY_SECONDS * rate) as usize).map(|i| sample_at(i as f64 / rate)).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn square_wave() {
        assert_eq!(sample_at(0.0), 1.0);
        assert_eq!(sample_at(0.75 / FREQUENCY), -1.0);
        assert_eq!(render(1000.0).len(), 3000);
    }
}
