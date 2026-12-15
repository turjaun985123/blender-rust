//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_Context.cc`.
//!
//! Active-context forwarding, Win32 error check/clear, GL clear colours (0.294 grey then black).
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_Context.cc";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Success { Failure = 0, Success = 1 }
impl Success { pub fn is_success(self) -> bool { self == Success::Success } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VSyncMode { Unset = -2, Auto = -1, Off = 0, On = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextParams { pub is_stereo_visual: bool, pub is_debug: bool, pub no_hw_rt: bool, pub use_alpha: bool, pub vsync: VSyncMode }
impl Default for ContextParams {
    fn default() -> Self { Self { is_stereo_visual: false, is_debug: false, no_hw_rt: false, use_alpha: false, vsync: VSyncMode::Unset } }
}

/// Stand-in for the thread-local active context: caller-owned slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveContext(pub Option<u64>);
impl ActiveContext {
    pub fn get(&self) -> Option<u64> { self.0 }
    pub fn set(&mut self, id: u64) { self.0 = Some(id); }
    pub fn clear_if(&mut self, id: u64) { if self.0 == Some(id) { self.0 = None; } }
    pub fn clear(&mut self) { self.0 = None; }
}

pub const ERROR_PROFILE_DOES_NOT_MATCH_DEVICE: u32 = 0x7E7;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Win32Check { pub last_error: u32, pub log: Vec<String> }
impl Win32Check {
    /// win32_silent_chk: clears the error on failure, returns result.
    pub fn silent_chk(&mut self, result: bool) -> bool {
        if !result { self.last_error = 0; }
        result
    }
    /// win32_chk: on failure formats/logs the error and clears it.
    pub fn chk(&mut self, result: bool, file: Option<&str>, line: i32, text: Option<&str>, system_message: Option<&str>) -> bool {
        if !result {
            let error = self.last_error;
            let msg = match error & 0xFFFF {
                0x2095 => "The specified OpenGL version and feature set are either invalid or not supported.\n".to_string(),
                0x2096 => "The specified OpenGL profile and feature set are either invalid or not supported.\n".to_string(),
                0x2043 => "The specified pixel type is invalid.\n".to_string(),
                0x2054 => "The device contexts specified are not compatible. This can occur if the device contexts are managed by different drivers or possibly on different graphics adapters.\n".to_string(),
                0x20D0 => "The specified affinity masks are not compatible.\n".to_string(),
                0x20D1 => "The rendering context does not have an affinity mask set.\n".to_string(),
                ERROR_PROFILE_DOES_NOT_MATCH_DEVICE => "The specified profile is intended for a device of a different type than the specified device.\n".to_string(),
                _ => system_message.map(|s| s.to_string()).unwrap_or_else(|| "<no system message>\n".to_string()),
            };
            match (file, text) {
                (Some(f), Some(t)) => self.log.push(format!("{f}:{line}: [{t}] -> Win32 Error# ({error}): {msg}")),
                _ => self.log.push(format!("Win32 Error# ({error}): {msg}")),
            }
            self.last_error = 0;
        }
        result
    }
}
/// initClearGL action sequence.
pub fn init_clear_gl() -> Vec<String> {
    vec!["glClearColor(0.294,0.294,0.294,0)".into(), "glClear(GL_COLOR_BUFFER_BIT)".into(),
         "glClearColor(0,0,0,0)".into()]
}
pub fn get_active_drawing_context(active: &ActiveContext) -> Option<u64> { active.get() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks() {
        let mut w = Win32Check { last_error: 0x7E7, log: Vec::new() };
        assert!(!w.chk(false, Some("f.cc"), 3, Some("x"), None));
        assert_eq!(w.last_error, 0);
        assert!(w.log[0].contains("Win32 Error# (2023)"));
        w.last_error = 9; assert!(!w.silent_chk(false)); assert_eq!(w.last_error, 0);
        assert!(w.chk(true, None, 0, None, None));
        assert_eq!(init_clear_gl().len(), 3);
    }
}
