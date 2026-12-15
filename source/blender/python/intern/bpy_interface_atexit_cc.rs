//! Conversion of upstream Blender file `source/blender/python/intern/bpy_interface_atexit.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_interface_atexit.cc";
pub const ORIGINAL_LINES: u32 = 149;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); WM_exit_ex shutdown";

pub const METHOD_NAME: &str = "bpy_atexit";
pub const METHOD_FLAGS: &str = "METH_NOARGS";
pub const ATEXIT_MODULE: &str = "atexit";
/// Exit flags passed to WM_exit_ex: Python shuts itself down, and user
/// exit actions (session/preferences/recent files) are skipped.
pub const DO_PYTHON_EXIT: bool = false;
pub const DO_USER_EXIT_ACTIONS: bool = false;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AtexitState { pub registered: bool }
impl AtexitState {
    /// `BPY_atexit_register`: asserts not already registered upstream.
    pub fn register(&mut self) -> Result<&'static str, String> {
        if self.registered { return Err("already registered".to_string()); }
        self.registered = true;
        Ok("register")
    }
    pub fn unregister(&mut self) -> Result<&'static str, String> {
        if !self.registered { return Err("not registered".to_string()); }
        self.registered = false;
        Ok("unregister")
    }
}
/// `bpy_atexit` body decision: (do_python_exit, do_user_exit_actions).
pub fn atexit_flags() -> (bool, bool) { (DO_PYTHON_EXIT, DO_USER_EXIT_ACTIONS) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lifecycle() {
        let mut s = AtexitState::default();
        assert!(s.unregister().is_err());
        s.register().unwrap();
        assert!(s.register().is_err());
        s.unregister().unwrap();
        assert_eq!(atexit_flags(), (false, false));
    }
}
