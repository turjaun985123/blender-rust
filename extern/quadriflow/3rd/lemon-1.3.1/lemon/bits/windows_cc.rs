//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/windows.cc`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Original: Win32 GetProcessTimes/GetSystemTimeAsFileTime/CRITICAL_SECTION
//! with POSIX fallbacks. Here the portable arithmetic is implemented and
//! the OS queries are std-based; no Win32 FFI.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/windows.cc";
pub const ORIGINAL_LINES: u32 = 166;
pub const STATUS: &str = "written-partial: Win32 FFI replaced by std/portable arithmetic; CPU-time split unavailable portably";
use std::sync::{Mutex, MutexGuard};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// FILETIME (100ns ticks since 1601-01-01) -> Unix seconds.
pub fn filetime_to_unix_seconds(ticks: u64) -> f64 {
    const EPOCH_DIFF_TICKS: u64 = 11644473600 * 10_000_000;
    (ticks as i128 - EPOCH_DIFF_TICKS as i128) as f64 / 1e7
}
pub fn unix_seconds_to_filetime(secs: f64) -> u64 {
    ((secs + 11644473600.0) * 1e7).max(0.0) as u64
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ProcTimes { pub rtime: f64, pub utime: f64, pub stime: f64, pub cutime: f64, pub cstime: f64 }
/// Real time from a process-start instant; user/system split is not
/// portably available in std, reported as 0 (original POSIX branch
/// used times()/sysconf(_SC_CLK_TCK) for the split).
pub fn get_win_proc_times(start: Instant) -> ProcTimes {
    ProcTimes { rtime: start.elapsed().as_secs_f64(), ..Default::default() }
}
/// Convert clock ticks at `ticks_per_sec` to seconds (times() branch).
pub fn ticks_to_seconds(ticks: i64, ticks_per_sec: f64) -> f64 {
    if ticks_per_sec <= 0.0 { 0.0 } else { ticks as f64 / ticks_per_sec }
}
pub fn format_epoch_utc(secs: i64) -> String {
    const DAYS: [&str; 7] = ["Sun","Mon","Tue","Wed","Thu","Fri","Sat"];
    const MON: [&str; 12] = ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"];
    let days = secs.div_euclid(86400);
    let tod = secs.rem_euclid(86400);
    let wd = (days + 4).rem_euclid(7) as usize;
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{} {} {:2} {:02}:{:02}:{:02} {}\n", DAYS[wd], MON[(m - 1) as usize], d,
            tod / 3600, (tod % 3600) / 60, tod % 60, year)
}
pub fn get_win_formatted_date() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    format_epoch_utc(secs)
}
/// Seed mixing mirroring original (time ^ pid-ish entropy), pure form.
pub fn rnd_seed_from(nanos: u64, pid: u32) -> i32 {
    let mut x = nanos ^ ((pid as u64) << 32) ^ (pid as u64);
    x ^= x >> 33; x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    x as i32
}
pub fn get_win_rnd_seed() -> i32 {
    let n = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0);
    rnd_seed_from(n, std::process::id())
}
/// CRITICAL_SECTION analogue.
#[derive(Debug, Default)]
pub struct WinLock { inner: Mutex<()> }
impl WinLock {
    pub fn new() -> Self { Self::default() }
    pub fn lock(&self) -> MutexGuard<'_, ()> { self.inner.lock().unwrap_or_else(|e| e.into_inner()) }
    pub fn try_lock(&self) -> Option<MutexGuard<'_, ()>> { self.inner.try_lock().ok() }
    pub fn with<R>(&self, f: impl FnOnce() -> R) -> R { let _g = self.lock(); f() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversions() {
        assert_eq!(filetime_to_unix_seconds(unix_seconds_to_filetime(0.0)), 0.0);
        assert!((filetime_to_unix_seconds(116444736000000000)).abs() < 1e-9);
        assert_eq!(ticks_to_seconds(250, 100.0), 2.5);
        assert!(format_epoch_utc(0).starts_with("Thu Jan  1"));
        assert_ne!(rnd_seed_from(1, 2), rnd_seed_from(2, 2));
        assert_eq!(WinLock::new().with(|| 7), 7);
    }
}
