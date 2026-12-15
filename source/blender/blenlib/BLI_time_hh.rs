//! Rust port of upstream Blender file `source/blender/blenlib/BLI_time.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_time.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 39;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Platform-independent time functions (declarations; implementation in
//! `intern/time.cc`). Monotonic seconds since a fixed point, plus sleeps.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(Instant::now)
}

/// Seconds since a fixed point; successive calls never decrease.
pub fn bli_time_now_seconds() -> f64 {
    epoch().elapsed().as_secs_f64()
}

/// Integer version of [`bli_time_now_seconds`].
pub fn bli_time_now_seconds_i() -> i64 {
    epoch().elapsed().as_secs() as i64
}

/// Sleep for `ms` milliseconds (negative values sleep not at all, matching
/// the practical effect of the platform calls for the values used upstream).
pub fn bli_time_sleep_ms(ms: i32) {
    if ms > 0 {
        std::thread::sleep(Duration::from_millis(ms as u64));
    }
}

/// High-resolution sleep for `us` microseconds. On Windows upstream uses a
/// high-resolution waitable timer to beat the default ~15.25 ms resolution;
/// `std::thread::sleep` already uses such a timer there.
pub fn bli_time_sleep_precise_us(us: i32) {
    if us > 0 {
        std::thread::sleep(Duration::from_micros(us as u64));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn monotonic() {
        let a = bli_time_now_seconds();
        bli_time_sleep_precise_us(50);
        assert!(bli_time_now_seconds() >= a);
        assert!(bli_time_now_seconds_i() >= 0);
    }
}
