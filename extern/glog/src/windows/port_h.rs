//! Rust port of upstream `extern/glog/src/windows/port.h` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/windows/port.h";
pub const ORIGINAL_LINES: u32 = 174;
pub const STATUS: &str = "written-partial: unported C body: Win32 strerror_s wrapper and pthread type shims";

pub fn strerror_r(errno: i32) -> &'static str {
    match errno {
        0 => "Success", 1 => "Operation not permitted", 2 => "No such file or directory",
        5 => "Input/output error", 9 => "Bad file descriptor", 11 => "Resource temporarily unavailable",
        12 => "Cannot allocate memory", 13 => "Permission denied", 22 => "Invalid argument",
        28 => "No space left on device", 32 => "Broken pipe", _ => "Unknown error",
    }
}
pub fn strerror_r_into(errno: i32, buf: &mut [u8]) -> i32 {
    let msg = strerror_r(errno);
    if buf.is_empty() { return 22; } // EINVAL
    let n = msg.len().min(buf.len() - 1);
    buf[..n].copy_from_slice(&msg.as_bytes()[..n]);
    buf[n] = 0;
    if msg.len() >= buf.len() { 34 } else { 0 } // ERANGE if truncated
}
pub type PidT = i32;
pub type PthreadT = u64;
pub const PATH_SEPARATOR: char = '\\';
pub fn is_path_separator(c: char) -> bool { c == '\\' || c == '/' }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn errors() {
        assert_eq!(strerror_r(2), "No such file or directory");
        let mut buf = [0u8; 64];
        assert_eq!(strerror_r_into(13, &mut buf), 0);
        assert!(is_path_separator('\\'));
    }
}
