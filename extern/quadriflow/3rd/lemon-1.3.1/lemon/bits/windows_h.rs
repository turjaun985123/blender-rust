//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/windows.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/windows.h";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written-partial: Win32 FFI (CRITICAL_SECTION/GetProcessTimes) replaced by std equivalents";
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WinProcTimes { pub rtime: f64, pub utime: f64, pub stime: f64, pub cutime: f64, pub cstime: f64 }
pub fn get_win_proc_times() -> WinProcTimes {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
    WinProcTimes { rtime: now, ..Default::default() }
}
pub fn get_win_formatted_date() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    format_epoch_utc(secs)
}
pub fn get_win_rnd_seed() -> i32 {
    let n = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0);
    (n ^ (n >> 32) ^ std::process::id() as u64) as i32
}
#[derive(Debug, Default)]
pub struct WinLock { inner: Mutex<()> }
impl WinLock {
    pub fn new() -> Self { Self::default() }
    pub fn lock(&self) -> MutexGuard<'_, ()> { self.inner.lock().unwrap_or_else(|e| e.into_inner()) }
    pub fn try_lock(&self) -> Option<MutexGuard<'_, ()>> { self.inner.try_lock().ok() }
}
/// Civil-from-days conversion + ctime layout, UTC.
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
    format!("{} {} {:2} {:02}:{:02}:{:02} {}", DAYS[wd], MON[(m - 1) as usize], d,
            tod / 3600, (tod % 3600) / 60, tod % 60, year)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn epoch_formats() {
        assert_eq!(format_epoch_utc(0), "Thu Jan  1 00:00:00 1970");
        assert_eq!(format_epoch_utc(951782400), "Tue Feb 29 00:00:00 2000");
        let l = WinLock::new();
        let _g = l.lock();
        assert!(l.try_lock().is_none());
    }
}
