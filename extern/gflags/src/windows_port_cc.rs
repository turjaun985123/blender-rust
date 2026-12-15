//! Windows snprintf that always NUL-terminates (portable model).
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/gflags/src/windows_port.cc";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written";

/// safe_vsnprintf model: format `text` into a fixed-size buffer,
/// always NUL-terminating when size > 0. Returns the number of bytes
/// that would have been written excluding the NUL (C99 snprintf
/// semantics), and the buffer contents including the terminator.
pub fn safe_vsnprintf(size: usize, text: &str) -> (i32, Vec<u8>) {
    if size == 0 { return (text.len() as i32, Vec::new()); }
    let keep = text.len().min(size - 1);
    let mut buf = text.as_bytes()[..keep].to_vec();
    buf.push(0);
    (text.len() as i32, buf)
}
/// snprintf wrapper over formatted arguments.
pub fn snprintf(size: usize, args: std::fmt::Arguments<'_>) -> (i32, Vec<u8>) {
    safe_vsnprintf(size, &format!("{args}"))
}
/// Truncation check a caller would make with the return value.
pub fn was_truncated(returned: i32, size: usize) -> bool {
    returned < 0 || returned as usize >= size
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fits_and_terminates() {
        let (n, buf) = safe_vsnprintf(16, "hello");
        assert_eq!(n, 5);
        assert_eq!(buf, b"hello\0");
        assert!(!was_truncated(n, 16));
    }
    #[test]
    fn truncates_but_terminates() {
        let (n, buf) = snprintf(4, format_args!("{}-{}", "ab", "cd"));
        assert_eq!(n, 5);
        assert_eq!(buf, b"ab-\0");
        assert!(was_truncated(n, 4));
    }
    #[test]
    fn zero_size() {
        let (n, buf) = safe_vsnprintf(0, "x");
        assert_eq!((n, buf.len()), (1, 0));
    }
}
