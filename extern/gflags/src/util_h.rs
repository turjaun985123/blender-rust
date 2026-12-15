//! gflags internal utilities: checks, printf, env, tmpdir.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/gflags/src/util.h";
pub const ORIGINAL_LINES: u32 = 373;
pub const STATUS: &str = "written-partial: EXPECT_*/TEST macro family as functions; va_list printf replaced by format-args helpers";

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

pub type Int8 = i8;
pub type Uint8 = u8;

/// Exit function hook (upstream gflags_exitfunc), for EXPECT_DEATH tests.
static EXIT_CALLED: AtomicBool = AtomicBool::new(false);
pub fn record_exit(_code: i32) { EXIT_CALLED.store(true, Ordering::SeqCst); }
pub fn exit_was_called() -> bool { EXIT_CALLED.load(Ordering::SeqCst) }
pub fn reset_exit_record() { EXIT_CALLED.store(false, Ordering::SeqCst); }

/// EXPECT_TRUE: returns Err with the upstream message shape instead of
/// exiting, so callers/tests decide.
pub fn expect_true(cond: bool, expr: &str) -> Result<(), String> {
    if cond { Ok(()) } else { Err(format!("Check failed: {expr}")) }
}
pub fn expect_eq<T: PartialEq + std::fmt::Debug>(a: &T, b: &T, ea: &str, eb: &str) -> Result<(), String> {
    if a == b { Ok(()) } else { Err(format!("Check failed: {ea} == {eb} ({a:?} vs {b:?})")) }
}
pub fn expect_ne<T: PartialEq + std::fmt::Debug>(a: &T, b: &T, ea: &str, eb: &str) -> Result<(), String> {
    if a != b { Ok(()) } else { Err(format!("Check failed: {ea} != {eb} (both {a:?})")) }
}
pub fn expect_double_eq(a: f64, b: f64) -> Result<(), String> {
    // Upstream tolerance is 0.001.
    if a >= b - 0.001 && a <= b + 0.001 { Ok(()) }
    else { Err(format!("Check failed: {a} == {b}")) }
}
pub fn expect_nan(a: f64) -> Result<(), String> {
    if a.is_nan() { Ok(()) } else { Err(format!("Check failed: isnan({a})")) }
}
pub fn expect_inf(a: f64) -> Result<(), String> {
    if a.is_infinite() { Ok(()) } else { Err(format!("Check failed: isinf({a})")) }
}
pub fn expect_streq(a: &str, b: &str) -> Result<(), String> {
    if a == b { Ok(()) } else { Err(format!("Check failed: streq({a}, {b})")) }
}

/// Minimal test registry (upstream TEST_INIT/TEST): run all, report count.
#[derive(Default)]
pub struct TestList { tests: Vec<(&'static str, fn() -> Result<(), String>)> }
impl TestList {
    pub fn new() -> Self { Self::default() }
    pub fn add(&mut self, name: &'static str, f: fn() -> Result<(), String>) { self.tests.push((name, f)); }
    pub fn run_all(&self) -> Result<usize, String> {
        for (name, f) in &self.tests {
            f().map_err(|e| format!("{name}: {e}"))?;
        }
        Ok(self.tests.len())
    }
}
/// EXPECT_DEATH: run `f` with the exit hook recording; Ok if it "died".
pub fn expect_death<F: FnOnce()>(f: F) -> Result<(), String> {
    reset_exit_record();
    f();
    if exit_was_called() { Ok(()) } else { Err("Function didn't die".into()) }
}

/// MakeTmpdir: create `path/gflags_unittest_testdir`, falling back to
/// the system temp dir. Returns the directory actually created.
pub fn make_tmpdir(path: &str) -> PathBuf {
    if !path.is_empty() {
        let candidate = PathBuf::from(path).join("gflags_unittest_testdir");
        if std::fs::create_dir_all(&candidate).is_ok() { return candidate; }
    }
    let fallback = std::env::temp_dir().join("gflags_unittest");
    let _ = std::fs::create_dir_all(&fallback);
    fallback
}
/// StringPrintf family: format into a fresh/appended string.
pub fn string_printf(args: std::fmt::Arguments<'_>) -> String { format!("{args}") }
pub fn string_append_f(output: &mut String, args: std::fmt::Arguments<'_>) {
    use std::fmt::Write as _;
    let _ = write!(output, "{args}");
}
pub fn s_string_printf(output: &mut String, args: std::fmt::Arguments<'_>) {
    output.clear();
    string_append_f(output, args);
}
pub fn safe_get_env(varname: &str) -> Option<String> { std::env::var(varname).ok() }
/// SafeFOpen: Ok(file) or the OS error code, mirroring errno return.
pub fn safe_fopen(fname: &str, write: bool) -> Result<std::fs::File, i32> {
    let r = if write { std::fs::File::create(fname) } else { std::fs::File::open(fname) };
    r.map_err(|e| e.raw_os_error().unwrap_or(-1))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expects() {
        assert!(expect_true(true, "x").is_ok());
        assert!(expect_eq(&1, &2, "a", "b").is_err());
        assert!(expect_double_eq(1.0, 1.0005).is_ok());
        assert!(expect_nan(f64::NAN).is_ok());
        assert!(expect_streq("a", "a").is_ok());
    }
    #[test]
    fn printf_family() {
        let mut s = String::from("old");
        s_string_printf(&mut s, format_args!("{}={}", "k", 3));
        assert_eq!(s, "k=3");
        string_append_f(&mut s, format_args!("!"));
        assert_eq!(s, "k=3!");
        assert_eq!(string_printf(format_args!("{:04}", 7)), "0007");
    }
    #[test]
    fn death_and_tests() {
        assert!(expect_death(|| record_exit(1)).is_ok());
        assert!(expect_death(|| {}).is_err());
        let mut t = TestList::new();
        t.add("one", || Ok(()));
        assert_eq!(t.run_all().unwrap(), 1);
    }
}
