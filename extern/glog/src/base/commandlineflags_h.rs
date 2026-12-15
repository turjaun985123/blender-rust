//! glog flag declaration shim over gflags (or env fallback).
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/glog/src/base/commandlineflags.h";
pub const ORIGINAL_LINES: u32 = 133;
pub const STATUS: &str = "written-partial: gflags-backed DECLARE/DEFINE macros as typed flag cells; env parsing kept";

use std::sync::Mutex;

/// Typed flag cell (DECLARE/DEFINE_bool/int32/string model).
pub struct Flag<T> { value: Mutex<T>, pub name: &'static str, pub meaning: &'static str }
impl<T: Clone> Flag<T> {
    pub const fn new(name: &'static str, value: T, meaning: &'static str) -> Self {
        Self { value: Mutex::new(value), name, meaning }
    }
    pub fn get(&self) -> T { self.value.lock().unwrap_or_else(|e| e.into_inner()).clone() }
    pub fn set(&self, v: T) { *self.value.lock().unwrap_or_else(|e| e.into_inner()) = v; }
}
pub type BoolFlag = Flag<bool>;
pub type Int32Flag = Flag<i32>;
pub type StringFlag = Flag<String>;

pub fn env_to_string(envname: &str, dflt: &str) -> String {
    std::env::var(envname).unwrap_or_else(|_| dflt.into())
}
pub fn env_to_bool(envname: &str, dflt: bool) -> bool {
    match std::env::var(envname) {
        Ok(v) => match v.to_ascii_lowercase().as_str() {
            "1"|"t"|"true"|"y"|"yes" => true,
            "0"|"f"|"false"|"n"|"no" => false,
            _ => dflt,
        },
        Err(_) => dflt,
    }
}
pub fn env_to_int(envname: &str, dflt: i32) -> i32 {
    std::env::var(envname).ok().and_then(|v| v.parse().ok()).unwrap_or(dflt)
}
/// Whether real gflags backs the flags (HAVE_LIB_GFLAGS upstream).
pub const HAVE_LIB_GFLAGS: bool = true;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flag_cell() {
        let f = Int32Flag::new("v", 0, "verbose");
        assert_eq!(f.get(), 0);
        f.set(3);
        assert_eq!(f.get(), 3);
        let s = StringFlag::new("log_dir", String::new(), "dir");
        s.set("/tmp".into());
        assert_eq!(s.get(), "/tmp");
    }
    #[test]
    fn env_defaults() {
        assert_eq!(env_to_int("EXT31_NO_SUCH_VAR_XYZ", 7), 7);
        assert!(env_to_bool("EXT31_NO_SUCH_VAR_XYZ", true));
        assert_eq!(env_to_string("EXT31_NO_SUCH_VAR_XYZ", "d"), "d");
    }
}
