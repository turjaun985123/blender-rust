//! Rust port of upstream Blender file `intern/libmv/libmv/logging/logging.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/logging/logging.h";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";
// Upstream this header only pulls in glog and defines `#define LG VLOG(1)`.
// The Rust analogue is a tiny verbosity-gated logger writing to stderr.
use std::sync::atomic::{AtomicI32, Ordering};

/// Current verbosity level; messages at level <= this are emitted.
/// glog's default VLOG threshold is 0, so LG (level 1) is silent by default.
static VERBOSITY: AtomicI32 = AtomicI32::new(0);

pub fn set_verbosity(level: i32) { VERBOSITY.store(level, Ordering::Relaxed); }
pub fn verbosity() -> i32 { VERBOSITY.load(Ordering::Relaxed) }
pub fn vlog_enabled(level: i32) -> bool { level <= verbosity() }

/// Emit a message if `level` is enabled (glog VLOG(level) << msg).
pub fn vlog(level: i32, message: &str) {
    if vlog_enabled(level) {
        eprintln!("I libmv v{} {}", level, message);
    }
}
/// The LG macro equivalent: verbose log at level 1.
pub fn lg(message: &str) { vlog(1, message); }

/// `lg!(...)` formats like println! and logs at LG level (1).
#[macro_export]
macro_rules! lg {
    ($($arg:tt)*) => {
        if $crate::vlog_enabled(1) {
            $crate::vlog(1, &format!($($arg)*));
        }
    };
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn default_silent_for_lg() {
        set_verbosity(0);
        assert!(!vlog_enabled(1));
        assert!(vlog_enabled(0));
        set_verbosity(2);
        assert!(vlog_enabled(1));
        set_verbosity(0);
    }
}
