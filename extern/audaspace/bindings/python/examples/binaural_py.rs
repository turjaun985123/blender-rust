//! Example: binaural playback while the source azimuth sweeps around.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/examples/binaural.py` (13 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/examples/binaural.py";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";

pub const STEP_SECONDS: f64 = 0.1;
pub const AZIMUTH_STEP_DEG: f32 = 1.0;
/// Source azimuth after `elapsed` seconds of the sweep (wraps at 360).
pub fn azimuth_at(elapsed: f64) -> f32 {
    let steps = (elapsed / STEP_SECONDS).floor() as i64;
    (steps as f32 * AZIMUTH_STEP_DEG).rem_euclid(360.0)
}
#[derive(Debug, Clone, PartialEq)]
pub struct BinauralPlan { pub sound_file: String, pub hrtf_path: String, pub threads: usize }
impl BinauralPlan {
    pub fn from_args(args: &[String], cpu_count: usize) -> Result<Self, String> {
        match (args.get(1), args.get(2)) {
            (Some(s), Some(h)) => Ok(Self { sound_file: s.clone(), hrtf_path: h.clone(),
                threads: cpu_count.max(1) }),
            _ => Err("usage: binaural.py <sound> <hrtf path>".into()),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sweep() {
        assert_eq!(azimuth_at(0.0), 0.0);
        assert_eq!(azimuth_at(1.0), 10.0);
        assert_eq!(azimuth_at(36.0), 0.0);
    }
}
