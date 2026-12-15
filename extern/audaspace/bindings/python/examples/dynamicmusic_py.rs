//! Example: two scenes with a transition stinger, switched after five seconds.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/examples/dynamicmusic.py` (20 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/examples/dynamicmusic.py";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written";

pub const FADE_TIME: f64 = 3.0;
pub const VOLUME: f32 = 0.5;
/// (time, scene) schedule of the example.
pub const SCHEDULE: &[(f64, i32)] = &[(0.0, 1), (5.0, 2)];
pub fn scene_at(t: f64) -> i32 {
    SCHEDULE.iter().rev().find(|(when, _)| t >= *when).map(|(_, s)| *s).unwrap_or(0)
}
/// Equal-power crossfade gains `dt` seconds after a scene switch.
pub fn fade_gains(dt: f64) -> (f32, f32) {
    let t = (dt / FADE_TIME).clamp(0.0, 1.0) as f32;
    ((1.0 - t).sqrt() * VOLUME, t.sqrt() * VOLUME)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn schedule() {
        assert_eq!(scene_at(0.0), 1);
        assert_eq!(scene_at(4.9), 1);
        assert_eq!(scene_at(5.0), 2);
        let (a, b) = fade_gains(1.5);
        assert!((a - b).abs() < 1e-6);
    }
}
