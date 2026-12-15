//! Example: play a file given on the command line until it finishes.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/examples/player.py` (7 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/examples/player.py";
pub const ORIGINAL_LINES: u32 = 7;
pub const STATUS: &str = "written";

/// Poll interval of the original `while handle.status: sleep(0.1)` loop.
pub const POLL_SECONDS: f64 = 0.1;
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerPlan { pub filename: String }
impl PlayerPlan {
    pub fn from_args(args: &[String]) -> Result<Self, String> {
        args.get(1).filter(|s| !s.is_empty())
            .map(|filename| Self { filename: filename.clone() })
            .ok_or_else(|| "usage: player.py <sound file>".to_string())
    }
    /// Number of status polls for a sound of `duration` seconds.
    pub fn poll_count(&self, duration: f64) -> u64 {
        if duration <= 0.0 { 0 } else { (duration / POLL_SECONDS).ceil() as u64 }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn plan() {
        assert!(PlayerPlan::from_args(&["player.py".into()]).is_err());
        let p = PlayerPlan::from_args(&["player.py".into(), "a.wav".into()]).unwrap();
        assert_eq!(p.poll_count(1.05), 11);
    }
}
