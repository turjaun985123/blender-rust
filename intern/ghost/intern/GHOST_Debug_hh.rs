//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_Debug.hh`.
//!
//! Debug print/assert macros as functions: enabled flags mirror WITH_GHOST_DEBUG / NDEBUG / WITH_ASSERT_ABORT.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_Debug.hh";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DebugConfig { pub with_ghost_debug: bool, pub ndebug: bool, pub with_assert_abort: bool }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DebugLog { pub config: Option<DebugConfig>, pub printed: Vec<String>, pub assert_failures: Vec<String> }
impl DebugLog {
    pub fn new(config: DebugConfig) -> Self { Self { config: Some(config), printed: Vec::new(), assert_failures: Vec::new() } }
    fn cfg(&self) -> DebugConfig { self.config.unwrap_or(DebugConfig { with_ghost_debug: false, ndebug: true, with_assert_abort: false }) }
    /// GHOST_PRINT / GHOST_PRINTF: no output unless WITH_GHOST_DEBUG.
    pub fn print(&mut self, text: &str) { if self.cfg().with_ghost_debug { self.printed.push(text.to_string()); } }
    pub fn printf(&mut self, text: String) { self.print(&text); }
    /// GHOST_ASSERT: compiled out under NDEBUG; otherwise reports, and
    /// aborts only with WITH_ASSERT_ABORT. Returns true when it would abort.
    pub fn assert(&mut self, condition: bool, info: &str) -> bool {
        if self.cfg().ndebug || condition { return false; }
        let msg = format!("GHOST_ASSERT failed: {info}");
        if self.cfg().with_assert_abort { self.assert_failures.push(msg); true }
        else { self.print(&msg); false }
    }
}
#[macro_export]
macro_rules! ghost_print { ($log:expr, $text:expr) => { $log.print($text) }; }
#[macro_export]
macro_rules! ghost_assert { ($log:expr, $cond:expr, $info:expr) => { $log.assert($cond, $info) }; }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gating() {
        let mut off = DebugLog::new(DebugConfig { with_ghost_debug: false, ndebug: true, with_assert_abort: false });
        off.print("x"); assert!(off.printed.is_empty());
        assert!(!off.assert(false, "boom")); assert!(off.assert_failures.is_empty());
        let mut on = DebugLog::new(DebugConfig { with_ghost_debug: true, ndebug: false, with_assert_abort: true });
        on.print("x"); assert_eq!(on.printed.len(), 1);
        assert!(on.assert(false, "boom")); assert_eq!(on.assert_failures[0], "GHOST_ASSERT failed: boom");
        assert!(!on.assert(true, "ok"));
    }
}
