//! Conversion of upstream Blender file `source/blender/python/intern/bpy_app_timers.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_app_timers.cc";
pub const ORIGINAL_LINES: u32 = 212;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); BLI_timer scheduler";

pub const MODULE_NAME: &str = "bpy.app.timers";
pub const MODULE_SIZE: i32 = 0;
pub const METHODS: &[&str] = &["register", "unregister", "is_registered"];
pub const REGISTER_KEYWORDS: &[&str] = &["function", "first_interval", "persistent"];
/// Callback return conversion: None (or a non-number, after clearing the
/// error and printing) unregisters (-1); numbers clamp to >= 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TimerReturn { None, Number(f64), Invalid }
pub fn handle_returned_value(ret: TimerReturn) -> f64 {
    match ret {
        TimerReturn::Number(v) => v.max(0.0),
        TimerReturn::None | TimerReturn::Invalid => -1.0,
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimerEntry { pub function_id: u64, pub first_interval: f64, pub persistent: bool }
#[derive(Clone, Debug, Default)]
pub struct Timers { pub entries: Vec<TimerEntry> }
impl Timers {
    /// `register`: non-callables are a TypeError; defaults 0 / false.
    pub fn register(&mut self, function_id: u64, callable: bool,
                    first_interval: f64, persistent: bool) -> Result<(), String> {
        if !callable { return Err("function is not callable".to_string()); }
        self.entries.retain(|e| e.function_id != function_id);
        self.entries.push(TimerEntry { function_id, first_interval, persistent });
        Ok(())
    }
    pub fn unregister(&mut self, function_id: u64) -> Result<(), String> {
        let before = self.entries.len();
        self.entries.retain(|e| e.function_id != function_id);
        if self.entries.len() == before {
            Err("function is not registered".to_string())
        } else { Ok(()) }
    }
    pub fn is_registered(&self, function_id: u64) -> bool {
        self.entries.iter().any(|e| e.function_id == function_id)
    }
    /// Execute one timer; exception or -1 result unregisters it.
    pub fn execute(&mut self, function_id: u64,
                   call: impl FnOnce() -> Result<TimerReturn, String>) -> f64 {
        let delay = match call() {
            Ok(ret) => handle_returned_value(ret),
            Err(_) => -1.0,
        };
        if delay < 0.0 { let _ = self.unregister(function_id); }
        delay
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lifecycle() {
        let mut t = Timers::default();
        assert!(t.register(1, false, 0.0, false).is_err());
        t.register(1, true, 0.5, true).unwrap();
        assert!(t.is_registered(1));
        assert_eq!(t.execute(1, || Ok(TimerReturn::Number(-2.0))), 0.0);
        assert_eq!(t.execute(1, || Ok(TimerReturn::None)), -1.0);
        assert!(!t.is_registered(1));
        assert!(t.unregister(1).is_err());
    }
}
