//! MantaFlow general utilities implementation (`general.cpp`): `MuTime`
//! clock access, debug level storage, build-info string.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/general.cpp";
pub const ORIGINAL_LINES: u32 = 167;
pub const STATUS: &str = "written";
use std::fmt;
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
/// Upstream `gDebugLevel` (initial value 1).
pub static G_DEBUG_LEVEL: AtomicI32 = AtomicI32::new(1);
pub fn debug_level() -> i32 { G_DEBUG_LEVEL.load(Ordering::Relaxed) }
pub fn set_debug_level(level: i32) { G_DEBUG_LEVEL.store(level, Ordering::Relaxed); }
/// Broken-down wall time, the portable subset of upstream's
/// `timeval`/`timezone` use in `MuTime::get`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timeval { pub sec: i64, pub usec: i64 }
impl Timeval {
    pub fn now() -> Self {
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(d) => Self { sec: d.as_secs() as i64, usec: d.subsec_micros() as i64 },
            Err(e) => {
                let d = e.duration();
                Self { sec: -(d.as_secs() as i64), usec: -(d.subsec_micros() as i64) }
            }
        }
    }
    pub fn as_seconds(&self) -> f64 { self.sec as f64 + self.usec as f64 * 1e-6 }
    pub fn diff_seconds(&self, earlier: &Timeval) -> f64 {
        self.as_seconds() - earlier.as_seconds()
    }
}
/// Upstream `MuTime` (interface twin in the general.h port).
#[derive(Clone, Debug)]
pub struct MuTime {
    start: Option<Instant>,
    wall_start: Option<Timeval>,
    accumulated: Duration,
}
impl Default for MuTime { fn default() -> Self { Self::new() } }
impl MuTime {
    pub fn new() -> Self {
        Self { start: None, wall_start: None, accumulated: Duration::ZERO }
    }
    /// Upstream `MuTime::get`: stamp the current time.
    pub fn get(&mut self) {
        self.start = Some(Instant::now());
        self.wall_start = Some(Timeval::now());
    }
    /// Upstream `MuTime::update`: fold the live span into the total.
    pub fn update(&mut self) -> MuTime {
        if let Some(s) = self.start.take() { self.accumulated += s.elapsed(); }
        self.wall_start = None;
        self.clone()
    }
    pub fn elapsed_seconds(&self) -> f64 {
        let live = self.start.map(|s| s.elapsed()).unwrap_or(Duration::ZERO);
        (self.accumulated + live).as_secs_f64()
    }
    /// Upstream `MuTime::toString`: seconds with millisecond precision.
    pub fn to_string(&self) -> String { format!("{:.3}s", self.elapsed_seconds()) }
}
impl fmt::Display for MuTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}
/// Compile-time build facts reported by upstream `buildInfoString`.
#[derive(Clone, Copy, Debug)]
pub struct BuildInfo {
    pub git_version: &'static str,
    pub real_is_double: bool,
    pub openmp: bool,
    pub gui: bool,
    pub numpy: bool,
}
pub const BUILD_INFO: BuildInfo = BuildInfo {
    git_version: "commit d5d9a6c28daa8f21426d7a285f48639c0d8fd13f",
    real_is_double: false,
    openmp: false,
    gui: false,
    numpy: false,
};
/// Upstream `buildInfoString`: human-readable feature summary.
pub fn build_info_string() -> String {
    let yn = |b: bool| if b { "yes" } else { "no" };
    format!(
        "MantaFlow {} | Real: {} | OpenMP: {} | GUI: {} | NumPy: {}",
        BUILD_INFO.git_version,
        if BUILD_INFO.real_is_double { "double" } else { "float" },
        yn(BUILD_INFO.openmp),
        yn(BUILD_INFO.gui),
        yn(BUILD_INFO.numpy),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timeval_diff() {
        let a = Timeval { sec: 10, usec: 500_000 };
        let b = Timeval { sec: 9, usec: 0 };
        assert!((a.diff_seconds(&b) - 1.5).abs() < 1e-9);
    }
    #[test]
    fn timer_and_info() {
        let mut t = MuTime::new();
        t.get();
        assert!(t.update().elapsed_seconds() >= 0.0);
        assert!(build_info_string().contains("MantaFlow commit"));
        set_debug_level(2);
        assert_eq!(debug_level(), 2);
        set_debug_level(1);
    }
}
