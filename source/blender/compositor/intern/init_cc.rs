//! Compositor initialization.
//!
//! Self-contained Rust equivalent of the upstream compositor file.
//! GPU work is represented as dispatch plans; CPU paths operate on
//! plain image-buffer stand-ins defined in this module.

pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/init.cc";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

use std::sync::atomic::{AtomicBool, Ordering};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CppTypeFlags { None, TriviallyDestructible }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CppTypeInfo { pub name: &'static str, pub flags: CppTypeFlags }
static INITIALIZED: AtomicBool = AtomicBool::new(false);
static REGISTRY: std::sync::Mutex<Vec<CppTypeInfo>> = std::sync::Mutex::new(Vec::new());
pub fn register_cpp_type(name: &'static str, flags: CppTypeFlags) {
    let mut registry = REGISTRY.lock().unwrap();
    if !registry.iter().any(|t| t.name == name) {
        registry.push(CppTypeInfo { name, flags });
    }
}
fn register_cpp_types() {
    register_cpp_type("ClosurePtr", CppTypeFlags::None);
}
pub fn init() {
    if INITIALIZED.swap(true, Ordering::SeqCst) { return; }
    register_cpp_types();
}
pub fn is_initialized() -> bool { INITIALIZED.load(Ordering::SeqCst) }
pub fn registered_cpp_types() -> Vec<CppTypeInfo> {
    REGISTRY.lock().unwrap().clone()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn init_registers_closure_once() {
        init();
        init();
        assert!(is_initialized());
        let types = registered_cpp_types();
        assert_eq!(types.iter().filter(|t| t.name == "ClosurePtr").count(), 1);
    }
}
