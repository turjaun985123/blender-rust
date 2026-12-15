//! glog module initializer registration.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/glog/src/base/googleinit.h";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written";

use std::sync::{Mutex, OnceLock};

/// GoogleInitializer: runs its body once at registration (static init
/// upstream). Here construction runs immediately and records the name.
pub struct GoogleInitializer { pub name: &'static str }
impl GoogleInitializer {
    pub fn new<F: FnOnce()>(name: &'static str, body: F) -> Self {
        body();
        registry().lock().unwrap_or_else(|e| e.into_inner()).push(name);
        Self { name }
    }
}
fn registry() -> &'static Mutex<Vec<&'static str>> {
    static R: OnceLock<Mutex<Vec<&'static str>>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(Vec::new()))
}
pub fn registered_initializers() -> Vec<&'static str> {
    registry().lock().unwrap_or_else(|e| e.into_inner()).clone()
}
/// REGISTER_MODULE_INITIALIZER equivalent as a function.
pub fn register_module_initializer<F: FnOnce()>(name: &'static str, body: F) -> GoogleInitializer {
    GoogleInitializer::new(name, body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    #[test]
    fn runs_and_records() {
        static RAN: AtomicBool = AtomicBool::new(false);
        let init = register_module_initializer("ext31_test_module", || RAN.store(true, Ordering::SeqCst));
        assert_eq!(init.name, "ext31_test_module");
        assert!(RAN.load(Ordering::SeqCst));
        assert!(registered_initializers().contains(&"ext31_test_module"));
    }
}
