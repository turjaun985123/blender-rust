//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/time_it.hh`.
//!
//! Self-contained; not module-wired. Written, not run (write-only program).

use std::time::{Duration, Instant};

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/time_it.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;

/// Conversion status of this file.
pub const STATUS: &str = "written: RAII timer mirrored with Drop; microsecond duration target";

/// Scope timer: on drop, writes the elapsed time into the borrowed
/// duration, truncated to whole microseconds like the original.
pub struct TimeIt<'a> {
    pub time: &'a mut Duration,
    pub start: Instant,
}

impl<'a> TimeIt<'a> {
    pub fn new(time: &'a mut Duration) -> Self {
        Self { time, start: Instant::now() }
    }

    /// Elapsed time so far, truncated to microseconds, without ending
    /// the measurement.
    pub fn elapsed(&self) -> Duration {
        Duration::from_micros(self.start.elapsed().as_micros() as u64)
    }
}

impl Drop for TimeIt<'_> {
    fn drop(&mut self) {
        *self.time = self.elapsed();
    }
}

/// Convenience form: time a closure and return its value with the
/// measured duration.
pub fn time_it<T, F: FnOnce() -> T>(f: F) -> (T, Duration) {
    let mut duration = Duration::ZERO;
    let value = {
        let _timer = TimeIt::new(&mut duration);
        f()
    };
    (value, duration)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drop_writes_duration() {
        let mut duration = Duration::from_secs(123);
        {
            let _timer = TimeIt::new(&mut duration);
        }
        assert!(duration < Duration::from_secs(123));
    }

    #[test]
    fn closure_form_returns_value() {
        let (value, _duration) = time_it(|| 40 + 2);
        assert_eq!(value, 42);
    }
}
