//! Rust port of upstream Blender file `source/blender/blenlib/intern/time.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/time.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 108;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Monotonic clock and sleeps. Upstream: `steady_clock` for now-seconds;
//! Windows precise sleep via high-resolution waitable timer (fallback
//! `Sleep(ceil(us/1000))` pre-Win10-1803), POSIX `sleep`/`usleep` and
//! `std::this_thread::sleep_for`. `std::thread::sleep` covers all of these
//! (it uses the high-resolution timer on Windows).

use std::sync::OnceLock;
use std::time::{Duration, Instant};

fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(Instant::now)
}

pub fn bli_time_now_seconds() -> f64 {
    epoch().elapsed().as_secs_f64()
}
pub fn bli_time_now_seconds_i() -> i64 {
    epoch().elapsed().as_secs() as i64
}
pub fn bli_time_sleep_ms(ms: i32) {
    if ms > 0 {
        std::thread::sleep(Duration::from_millis(ms as u64));
    }
}
pub fn bli_time_sleep_precise_us(us: i32) {
    if us > 0 {
        std::thread::sleep(Duration::from_micros(us as u64));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sleeps_and_monotonic() {
        let a = bli_time_now_seconds();
        bli_time_sleep_ms(1);
        bli_time_sleep_precise_us(100);
        bli_time_sleep_ms(-5);
        assert!(bli_time_now_seconds() >= a + 0.0005);
    }
}
