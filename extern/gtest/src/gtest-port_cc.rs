//! Rust port of `extern/gtest/src/gtest-port.cc`.
//! Third-party: GoogleTest, Copyright Google Inc., BSD-3-Clause.
//! Portability implementations: environment access, captured streams,
//! thread counting, stack-trace text, and the simple regex fallback.
pub const ORIGINAL_PATH: &str = "extern/gtest/src/gtest-port.cc";
pub const ORIGINAL_LINES: u32 = 1434;
pub const STATUS: &str = "written-partial: POSIX regex engine body, fd-level stream redirection, and per-OS thread-count/stack-trace internals unported";

use std::io::Write;
use std::sync::Mutex;

/// `posix::GetEnv`: environment variable or `None`.
pub fn get_env(name: &str) -> Option<String> { std::env::var(name).ok() }
/// Environment variable with a default (`GetEnvOrDefault`).
pub fn get_env_or_default(name: &str, default: &str) -> String {
    get_env(name).unwrap_or_else(|| default.to_owned())
}
/// Boolean environment flag: "1"/"true"/"yes" (case-insensitive) are true.
pub fn get_bool_env(name: &str, default: bool) -> bool {
    match get_env(name) {
        None => default,
        Some(v) => matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"),
    }
}

/// Whether the terminal supports colour (`ShouldUseColor`): honours
/// `--gtest_color`, `TERM=dumb`, and `NO_COLOR`.
pub fn should_use_color(color_flag: &str, stdout_is_tty: bool) -> bool {
    match color_flag {
        "yes" | "true" | "on" | "1" => true,
        "no" | "false" | "off" | "0" => false,
        _ => stdout_is_tty
            && get_env("TERM").is_none_or(|t| t != "dumb")
            && get_env("NO_COLOR").is_none(),
    }
}

/// ANSI colour codes used by the console printer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GTestColor { Default, Red, Green, Yellow }
impl GTestColor {
    pub fn ansi_code(self) -> &'static str {
        match self {
            GTestColor::Default => "\x1b[0m",
            GTestColor::Red => "\x1b[0;31m",
            GTestColor::Green => "\x1b[0;32m",
            GTestColor::Yellow => "\x1b[0;33m",
        }
    }
}
pub fn colored(color: GTestColor, use_color: bool, text: &str) -> String {
    if use_color {
        format!("{}{}{}", color.ansi_code(), text, GTestColor::Default.ansi_code())
    } else {
        text.to_owned()
    }
}

/// `CapturedStream`: captures what would go to stdout/stderr. The original
/// redirects file descriptors; this in-process version captures writes
/// routed through it (fd redirection is named in STATUS).
#[derive(Default)]
pub struct CapturedStream {
    buffer: Mutex<Vec<u8>>,
}
impl CapturedStream {
    pub fn new() -> Self { Self::default() }
    pub fn write_str(&self, text: &str) {
        let _ = self.buffer.lock().unwrap().write_all(text.as_bytes());
    }
    /// Drain and return the captured text (`GetCapturedString`).
    pub fn get_captured_string(&self) -> String {
        let mut guard = self.buffer.lock().unwrap();
        String::from_utf8_lossy(&std::mem::take(&mut *guard)).into_owned()
    }
    pub fn is_empty(&self) -> bool { self.buffer.lock().unwrap().is_empty() }
}

/// Thread count of this process (`GetThreadCount`). Linux reads
/// `/proc/self/status`; other platforms report at least 1.
pub fn get_thread_count() -> usize {
    #[cfg(target_os = "linux")]
    {
        if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
            if let Some(n) = read_proc_file_field(&status, "Threads:") {
                return n;
            }
        }
    }
    1
}

/// Parse an integer field from `/proc` status text (`ReadProcFileField`).
pub fn read_proc_file_field(status: &str, field: &str) -> Option<usize> {
    status.lines()
        .find_map(|line| line.strip_prefix(field))
        .and_then(|rest| rest.trim().parse().ok())
}

/// Whether memory at a just-freed address still holds a sentinel pattern
/// (`MemoryIsNotDeallocated` heuristic, value-level version).
pub fn memory_is_not_deallocated(bytes: &[u8], sentinel: u8) -> bool {
    !bytes.is_empty() && bytes.iter().all(|&b| b == sentinel)
}

/// `IsInSet`: character membership in a set string (regex class helper).
pub fn is_in_set(c: char, set: &str) -> bool { set.contains(c) }
pub fn is_ascii_punct(c: char) -> bool { c.is_ascii_punctuation() }
pub fn is_ascii_word_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

/// Format a stack trace from frame descriptions (`OsStackTraceGetter`
/// output shape): one `  #n frame` line each, capped at `max_depth`.
pub fn format_stack_trace(frames: &[String], max_depth: usize) -> String {
    let mut out = String::new();
    for (i, frame) in frames.iter().take(max_depth).enumerate() {
        out.push_str(&format!("  #{i} {frame}\n"));
    }
    out
}

/// `ThreadWithParamSupport`: registry of live helper threads so death
/// tests can warn when other threads are running.
#[derive(Default)]
pub struct ThreadRegistry {
    live: Mutex<Vec<String>>,
}
impl ThreadRegistry {
    pub fn new() -> Self { Self::default() }
    pub fn register(&self, name: &str) {
        self.live.lock().unwrap().push(name.to_owned());
    }
    pub fn unregister(&self, name: &str) {
        let mut guard = self.live.lock().unwrap();
        if let Some(pos) = guard.iter().position(|n| n == name) {
            guard.remove(pos);
        }
    }
    pub fn live_count(&self) -> usize { self.live.lock().unwrap().len() }
    pub fn has_other_threads(&self) -> bool { self.live_count() > 1 }
}

/// Watcher-thread parameters (`WatcherThreadParams`): poll interval and
/// the flag it watches, for the death-test timeout watcher.
#[derive(Clone, Copy, Debug)]
pub struct WatcherThreadParams {
    pub poll_interval_ms: u64,
    pub timeout_ms: u64,
}
impl Default for WatcherThreadParams {
    fn default() -> Self { Self { poll_interval_ms: 10, timeout_ms: 0 } }
}
impl WatcherThreadParams {
    pub fn has_timeout(&self) -> bool { self.timeout_ms > 0 }
    pub fn poll_count(&self) -> u64 {
        if self.poll_interval_ms == 0 { 0 } else { self.timeout_ms / self.poll_interval_ms }
    }
}

/// Join command-line arguments with quoting for re-exec (`CreateArgvFromArgs`
/// companion): arguments containing spaces or quotes get double-quoted.
pub fn join_argv(args: &[String]) -> String {
    args.iter().map(|arg| {
        if arg.is_empty() || arg.contains([' ', '"', '\'']) {
            format!("\"{}\"", arg.replace('"', "\\\""))
        } else {
            arg.clone()
        }
    }).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn port_helpers() {
        assert_eq!(get_env_or_default("GTEST_PORT_CC_DEFINITELY_UNSET_XYZ", "d"), "d");
        assert!(should_use_color("yes", false));
        assert!(!should_use_color("no", true));
        assert_eq!(colored(GTestColor::Red, false, "x"), "x");
        assert!(colored(GTestColor::Red, true, "x").contains("\x1b[0;31m"));
        let cap = CapturedStream::new();
        cap.write_str("hello");
        assert_eq!(cap.get_captured_string(), "hello");
        assert!(cap.is_empty());
        assert_eq!(read_proc_file_field("Name:\tx\nThreads:\t4\n", "Threads:"), Some(4));
        assert!(get_thread_count() >= 1);
        assert_eq!(join_argv(&["a".into(), "b c".into()]), "a \"b c\"");
        let reg = ThreadRegistry::new();
        reg.register("main");
        assert!(!reg.has_other_threads());
        reg.register("worker");
        assert!(reg.has_other_threads());
        reg.unregister("worker");
        assert_eq!(reg.live_count(), 1);
    }
}
