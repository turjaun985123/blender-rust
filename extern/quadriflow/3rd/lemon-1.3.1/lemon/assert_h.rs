//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/assert.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Extended assertion handling: `LEMON_ASSERT(exp,msg)` / `LEMON_DEBUG`
//! with abort, custom-handler, or disabled modes.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/assert.h";
pub const ORIGINAL_LINES: u32 = 214;
pub const STATUS: &str = "written-partial: preprocessor mode selection (LEMON_ASSERT_ABORT/CUSTOM/DISABLE, NDEBUG) replaced by AssertMode value and cfg-gated macros; abort replaced by panic";
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssertMode { Abort, Custom, Disabled }
/// Compile-time flags mirroring the macros the header inspects.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AssertConfig {
    pub assert_abort: bool,
    pub assert_custom: bool,
    pub enable_asserts: bool,
    pub disable_asserts: bool,
    pub ndebug: bool,
    pub custom_handler_defined: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssertConfigError { NotSetProperly, CustomHandlerMissing }
impl std::fmt::Display for AssertConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotSetProperly => write!(f, "LEMON assertion system is not set properly"),
            Self::CustomHandlerMissing => write!(f, "LEMON_CUSTOM_ASSERT_HANDLER is not set"),
        }
    }
}
impl std::error::Error for AssertConfigError {}
/// Resolve the mode exactly as the header's `#if` ladder does,
/// including its two `#error` consistency checks.
pub fn resolve_mode(cfg: &AssertConfig) -> Result<AssertMode, AssertConfigError> {
    let chosen = cfg.assert_abort as u32 + cfg.assert_custom as u32;
    if chosen > 1 { return Err(AssertConfigError::NotSetProperly); }
    if (chosen == 1 || cfg.enable_asserts) && (cfg.disable_asserts || cfg.ndebug) {
        return Err(AssertConfigError::NotSetProperly);
    }
    if cfg.assert_abort {
        Ok(AssertMode::Abort)
    } else if cfg.assert_custom {
        if cfg.custom_handler_defined { Ok(AssertMode::Custom) }
        else { Err(AssertConfigError::CustomHandlerMissing) }
    } else if cfg.disable_asserts || cfg.ndebug {
        Ok(AssertMode::Disabled)
    } else {
        Ok(AssertMode::Abort)
    }
}
/// Format a failure exactly like `assert_fail_abort`:
/// `file:line: function: message (assertion 'exp' failed)`.
pub fn format_assert_failure(file: &str, line: u32, function: Option<&str>,
                             message: &str, assertion: Option<&str>) -> String {
    let mut s = format!("{file}:{line}: ");
    if let Some(fun) = function { s.push_str(fun); s.push_str(": "); }
    s.push_str(message);
    if let Some(a) = assertion { s.push_str(&format!(" (assertion '{a}' failed)")); }
    s
}
/// `assert_fail_abort`: print to stderr, then abort (panic here).
pub fn assert_fail_abort(file: &str, line: u32, function: Option<&str>,
                         message: &str, assertion: Option<&str>) -> ! {
    let text = format_assert_failure(file, line, function, message, assertion);
    eprintln!("{text}");
    panic!("{text}");
}
pub fn lemon_assert(mode: AssertMode, cond: bool, file: &str, line: u32,
                    function: Option<&str>, message: &str, assertion: Option<&str>,
                    custom: &mut dyn FnMut(&str, u32, Option<&str>, &str, Option<&str>)) {
    if cond { return; }
    match mode {
        AssertMode::Disabled => {}
        AssertMode::Custom => custom(file, line, function, message, assertion),
        AssertMode::Abort => assert_fail_abort(file, line, function, message, assertion),
    }
}
/// `LEMON_ASSERT(exp, msg)`, compiled out without debug assertions.
#[macro_export]
macro_rules! lemon_assert {
    ($exp:expr, $msg:expr) => {{
        #[cfg(debug_assertions)]
        if !($exp) {
            panic!("{}:{}: {} (assertion '{}' failed)",
                   file!(), line!(), $msg, stringify!($exp));
        }
    }};
}
/// `LEMON_DEBUG(exp)`: message is the stringified expression.
#[macro_export]
macro_rules! lemon_debug {
    ($exp:expr) => {{
        #[cfg(debug_assertions)]
        if !($exp) {
            panic!("{}:{}: {}", file!(), line!(), stringify!($exp));
        }
    }};
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mode_ladder() {
        assert_eq!(resolve_mode(&AssertConfig::default()), Ok(AssertMode::Abort));
        let ndebug = AssertConfig { ndebug: true, ..Default::default() };
        assert_eq!(resolve_mode(&ndebug), Ok(AssertMode::Disabled));
        let both = AssertConfig { assert_abort: true, assert_custom: true, ..Default::default() };
        assert_eq!(resolve_mode(&both), Err(AssertConfigError::NotSetProperly));
        let conflict = AssertConfig { enable_asserts: true, disable_asserts: true, ..Default::default() };
        assert_eq!(resolve_mode(&conflict), Err(AssertConfigError::NotSetProperly));
        let custom = AssertConfig { assert_custom: true, ..Default::default() };
        assert_eq!(resolve_mode(&custom), Err(AssertConfigError::CustomHandlerMissing));
    }
    #[test]
    fn format_and_dispatch() {
        assert_eq!(format_assert_failure("a.cc", 7, Some("f"), "bad", Some("x>0")),
                   "a.cc:7: f: bad (assertion 'x>0' failed)");
        assert_eq!(format_assert_failure("a.cc", 7, None, "bad", None), "a.cc:7: bad");
        let mut seen = String::new();
        lemon_assert(AssertMode::Custom, false, "a.cc", 1, None, "m", None,
                     &mut |f, l, _, m, _| seen = format!("{f}:{l}:{m}"));
        assert_eq!(seen, "a.cc:1:m");
        lemon_assert(AssertMode::Disabled, false, "a.cc", 1, None, "m", None,
                     &mut |_, _, _, _, _| panic!("must not run"));
    }
}
