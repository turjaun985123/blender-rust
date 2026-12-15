//! Rust port of upstream `extern/glog/src/windows/port.cc` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/windows/port.cc";
pub const ORIGINAL_LINES: u32 = 65;
pub const STATUS: &str = "written-partial: unported C body: Win32 localtime_s/_vsnprintf wrappers";

// Windows port shims: safe_vsnprintf, localtime_r, snprintf semantics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tm { pub sec: i32, pub min: i32, pub hour: i32, pub mday: i32,
                pub mon: i32, pub year: i32, pub wday: i32, pub yday: i32, pub isdst: i32 }
/// localtime_r over UTC civil conversion (timezone offset supplied).
pub fn localtime_r(unix_secs: i64, utc_offset_secs: i64) -> Tm {
    let t = unix_secs + utc_offset_secs;
    let days = t.div_euclid(86_400);
    let secs = t.rem_euclid(86_400);
    // Civil-from-days (Howard Hinnant algorithm, re-derived).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe/1460 + doe/36524 - doe/146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365*yoe + yoe/4 - yoe/100);
    let mp = (5*doy + 2) / 153;
    let d = doy - (153*mp + 2)/5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    Tm { sec: (secs % 60) as i32, min: ((secs / 60) % 60) as i32,
         hour: (secs / 3600) as i32, mday: d as i32, mon: (m - 1) as i32,
         year: (year - 1900) as i32, wday: (days + 4).rem_euclid(7) as i32,
         yday: 0, isdst: 0 }
}
/// safe_vsnprintf: always NUL-terminates, returns would-be length.
pub fn safe_vsnprintf(out: &mut [u8], text: &str) -> i32 {
    if out.is_empty() { return text.len() as i32; }
    let n = text.len().min(out.len() - 1);
    out[..n].copy_from_slice(&text.as_bytes()[..n]);
    out[n] = 0;
    text.len() as i32
}
pub fn snprintf(out: &mut [u8], text: &str) -> i32 { safe_vsnprintf(out, text) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn port() {
        let tm = localtime_r(0, 0);
        assert_eq!((tm.year, tm.mon, tm.mday, tm.hour), (70, 0, 1, 0));
        let tm = localtime_r(1_700_000_000, 0); // 2023-11-14 22:13:20 UTC
        assert_eq!((tm.year, tm.mon, tm.mday), (123, 10, 14));
        let mut buf = [0u8; 4];
        assert_eq!(safe_vsnprintf(&mut buf, "hello"), 5);
        assert_eq!(&buf, b"hel\0");
    }
}
