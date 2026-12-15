//! Rust counterpart of upstream Blender file `intern/clog/CLG_log.h`.
//!
//! The C Logging Library ("clog") public interface: severity levels,
//! per-category log types, lazily-initialised log references, the
//! session-wide configuration entry points, and the `CLOG_*` logging
//! macros.
//!
//! Usage model, mirroring the original:
//! - Declare one [`ClgLogRef`] per logging category. Identifiers are by
//!   convention lower-case and dot separated (`module.sub_module`), which
//!   is what the include/exclude filters match against (`module.*`).
//! - Logging through a reference lazily registers its category; there is
//!   no way to remove a category once created.
//! - A message is emitted when the category's level is at least as
//!   verbose as the message level (see [`ClgLevel::allows`]), except for
//!   the `*_nocheck` forms, which emit regardless of filters/levels and
//!   are only silenced by the global quiet flag (see
//!   [`nocheck_allows`]).
//!
//! This file is self-contained (not module-wired): it declares the types
//! and the pure decision logic of the header. The stateful implementation
//! lives in the counterpart of `clog.cc`; OS effects there are recorded
//! as actions rather than performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/clog/CLG_log.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 206;

/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---------------------------------------------------------------------
// Severity levels
// ---------------------------------------------------------------------

/// Severity / verbosity level. Lower is more severe; a category set to
/// level `L` emits every message whose level is `<= L`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum ClgLevel {
    /// Similar to assert: log the message, then a stack trace and abort.
    Fatal = 0,
    /// An error we can recover from; should not happen.
    Error = 1,
    /// General warnings, which aren't necessary to show to users.
    Warn = 2,
    /// Information about devices, files, configuration, user operations.
    Info = 3,
    /// Debugging information for developers.
    Debug = 4,
    /// Very verbose code execution tracing.
    Trace = 5,
}

/// Number of levels (`CLG_LEVEL_LEN` in the original).
pub const CLG_LEVEL_LEN: usize = ClgLevel::Trace as usize + 1;

impl ClgLevel {
    /// All levels, most severe first.
    pub const ALL: [ClgLevel; CLG_LEVEL_LEN] = [
        ClgLevel::Fatal,
        ClgLevel::Error,
        ClgLevel::Warn,
        ClgLevel::Info,
        ClgLevel::Debug,
        ClgLevel::Trace,
    ];

    /// Numeric value, matching the original enum discriminants.
    pub fn as_i32(self) -> i32 {
        self as i32
    }

    /// Level from its numeric value; `None` outside `0..CLG_LEVEL_LEN`.
    pub fn from_i32(value: i32) -> Option<ClgLevel> {
        ClgLevel::ALL.get(usize::try_from(value).ok()?).copied()
    }

    /// The `CLOG_CHECK` predicate: a category configured at `self`
    /// emits a message of `message_level` iff `self >= message_level`.
    pub fn allows(self, message_level: ClgLevel) -> bool {
        self >= message_level
    }

    /// The less verbose of two levels (used to cap filtered-out
    /// categories at `Warn` when they are registered).
    pub fn min(self, other: ClgLevel) -> ClgLevel {
        if self <= other {
            self
        } else {
            other
        }
    }
}

// ---------------------------------------------------------------------
// Log types and references
// ---------------------------------------------------------------------

/// Capacity of the identifier storage in the original (`char[64]`,
/// including the terminating NUL, so at most 63 visible characters).
pub const CLG_IDENTIFIER_CAPACITY: usize = 64;

/// Maximum number of identifier characters kept when a category is
/// registered; longer identifiers are truncated to this length.
pub const CLG_IDENTIFIER_MAX_LEN: usize = CLG_IDENTIFIER_CAPACITY - 1;

/// Truncate an identifier the way registration does: at most
/// [`CLG_IDENTIFIER_MAX_LEN`] bytes, never splitting a UTF-8 boundary
/// (the original truncated bytes; identifiers are ASCII by convention).
pub fn truncate_identifier(identifier: &str) -> &str {
    if identifier.len() <= CLG_IDENTIFIER_MAX_LEN {
        return identifier;
    }
    let mut end = CLG_IDENTIFIER_MAX_LEN;
    while !identifier.is_char_boundary(end) {
        end -= 1;
    }
    &identifier[..end]
}

/// One registered logging category (`CLG_LogType`). Each logger ID has
/// exactly one of these, owned by the logging context; references only
/// borrow it (here: by index into the context's registry).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClgLogType {
    /// Category identifier, already truncated to fit the fixed storage.
    pub identifier: String,
    /// Identifier of the owning context (the original stores a pointer
    /// back to its `CLogContext`).
    pub context_id: u64,
    /// Current verbosity threshold for this category.
    pub level: ClgLevel,
}

impl ClgLogType {
    /// Create a category, truncating `identifier` as registration does.
    pub fn new(identifier: &str, context_id: u64, level: ClgLevel) -> ClgLogType {
        ClgLogType {
            identifier: truncate_identifier(identifier).to_owned(),
            context_id,
            level,
        }
    }

    /// Whether a message at `message_level` passes this category.
    pub fn allows(&self, message_level: ClgLevel) -> bool {
        self.level.allows(message_level)
    }
}

/// A handle declared at each logging site (`CLG_LogRef`). Construction
/// registers the reference in the global list (so all categories can be
/// enumerated and so the resolved type can be cleared on shutdown);
/// the category itself is resolved lazily on first use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClgLogRef {
    /// Category identifier as declared, e.g. `"render.cycles"`.
    pub identifier: &'static str,
    /// Index of the resolved [`ClgLogType`] in the context registry,
    /// or `None` until first use / after shutdown clears it.
    pub type_index: Option<usize>,
}

impl ClgLogRef {
    /// Declare a reference. In the original the constructor also links
    /// the reference into the global list; here the caller registers it
    /// with the global state (see the `clog.cc` counterpart), because a
    /// bare constructor cannot safely mutate a global list.
    pub const fn new(identifier: &'static str) -> ClgLogRef {
        ClgLogRef {
            identifier,
            type_index: None,
        }
    }

    /// Whether the category has been resolved (`CLOG_ENSURE` would be a
    /// no-op).
    pub fn is_resolved(&self) -> bool {
        self.type_index.is_some()
    }
}

// ---------------------------------------------------------------------
// Callback and configuration surface
// ---------------------------------------------------------------------

/// Callback invoked with the output handle on error / fatal / backtrace
/// events. The original takes `void (*)(void *file_handle)`; the handle
/// is represented by its file descriptor number.
pub type ClgCallback = fn(output_fd: i32);

/// The session-wide configuration entry points of the header, as a
/// trait so the implementation (and test doubles) can provide them.
/// Each method corresponds to one `CLG_*` function:
///
/// - `init` / `exit`: main initializer and destructor (per session,
///   not per logger).
/// - `output_set`: redirect output to the given file handle.
/// - `output_use_source_set`: append `file:line function` to messages.
/// - `output_use_basename_set`: strip directories from the source path.
/// - `output_use_timestamp_set`: prefix elapsed-time timestamps.
/// - `output_use_memory_set`: prefix memory-in-use figures.
/// - `error_fn_set` / `fatal_fn_set` / `backtrace_fn_set`: callbacks.
/// - `type_filter_include` / `type_filter_exclude`: category filters;
///   `type_match` is the (already length-limited) pattern text.
/// - `level_set`: set the default level and every existing category.
/// - `quiet_set` / `quiet_get`: when quiet, `*_nocheck` messages are
///   silenced unless explicitly enabled by filter/level. This lets
///   command-line tools control output without unnecessary noise; it
///   does not silence filters/levels that were explicitly enabled.
pub trait ClgApi {
    fn init(&mut self);
    fn exit(&mut self);
    fn output_set(&mut self, output_fd: i32, is_tty: bool);
    fn output_use_source_set(&mut self, value: bool);
    fn output_use_basename_set(&mut self, value: bool);
    fn output_use_timestamp_set(&mut self, value: bool, now_tick_ms: u64);
    fn output_use_memory_set(&mut self, value: bool);
    fn error_fn_set(&mut self, error_fn: Option<ClgCallback>);
    fn fatal_fn_set(&mut self, fatal_fn: Option<ClgCallback>);
    fn backtrace_fn_set(&mut self, backtrace_fn: Option<ClgCallback>);
    fn type_filter_include(&mut self, type_match: &str);
    fn type_filter_exclude(&mut self, type_match: &str);
    fn level_set(&mut self, level: ClgLevel);
    fn quiet_set(&mut self, quiet: bool);
    fn quiet_get(&self) -> bool;
}

/// The `*_NOCHECK` emission predicate: emit when not quiet, or when the
/// category level explicitly allows the message anyway.
pub fn nocheck_allows(quiet: bool, category_level: ClgLevel, message_level: ClgLevel) -> bool {
    !quiet || category_level.allows(message_level)
}

/// Source location attached to a message: the original passes
/// `__FILE__ ":" STRINGIFY(__LINE__)` plus `__func__`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClgSource<'a> {
    /// `"path/to/file.cc:123"` style file-and-line text.
    pub file_line: &'a str,
    /// Enclosing function name.
    pub function: &'a str,
}

impl<'a> ClgSource<'a> {
    /// Build from separate file and line parts, as the macros do.
    pub fn from_file_line(file: &'a str, line: u32, function: &'a str) -> ClgSourceOwned {
        ClgSourceOwned {
            file_line: format!("{file}:{line}"),
            function: function.to_owned(),
        }
    }
}

/// Owned variant of [`ClgSource`], for callers that format the
/// file-and-line text themselves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClgSourceOwned {
    pub file_line: String,
    pub function: String,
}

impl ClgSourceOwned {
    /// Borrow as a [`ClgSource`].
    pub fn as_source(&self) -> ClgSource<'_> {
        ClgSource {
            file_line: &self.file_line,
            function: &self.function,
        }
    }
}

// ---------------------------------------------------------------------
// Logging macros
// ---------------------------------------------------------------------
//
// The original macros resolve the reference (`CLOG_ENSURE`), test the
// level, and only then format the message. These counterparts take any
// logger expression exposing `check(level) -> bool` and
// `log(level, source, message)` methods, and likewise evaluate the
// format arguments only when the message will be emitted.

/// `CLOG_CHECK`: resolve the category, then test its level.
#[macro_export]
macro_rules! clog_check {
    ($logger:expr, $level:expr) => {
        $logger.check($level)
    };
}

/// `CLOG_AT_LEVEL` with a format string.
#[macro_export]
macro_rules! clog_at_level {
    ($logger:expr, $level:expr, $($arg:tt)*) => {{
        let logger = &mut $logger;
        if logger.check($level) {
            let source = $crate::ClgSource::from_file_line(
                file!(),
                line!(),
                module_path!(),
            );
            logger.log($level, source.as_source(), &format!($($arg)*));
        }
    }};
}

/// `CLOG_STR_AT_LEVEL` with a single pre-formatted string.
#[macro_export]
macro_rules! clog_str_at_level {
    ($logger:expr, $level:expr, $message:expr) => {{
        let logger = &mut $logger;
        if logger.check($level) {
            let source = $crate::ClgSource::from_file_line(
                file!(),
                line!(),
                module_path!(),
            );
            logger.log($level, source.as_source(), $message);
        }
    }};
}

/// `CLOG_FATAL`: log, stack trace, abort (the abort is the
/// implementation's recorded action, not performed here).
#[macro_export]
macro_rules! clog_fatal {
    ($logger:expr, $($arg:tt)*) => {
        $crate::clog_at_level!($logger, $crate::ClgLevel::Fatal, $($arg)*)
    };
}

/// `CLOG_ERROR`.
#[macro_export]
macro_rules! clog_error {
    ($logger:expr, $($arg:tt)*) => {
        $crate::clog_at_level!($logger, $crate::ClgLevel::Error, $($arg)*)
    };
}

/// `CLOG_WARN`.
#[macro_export]
macro_rules! clog_warn {
    ($logger:expr, $($arg:tt)*) => {
        $crate::clog_at_level!($logger, $crate::ClgLevel::Warn, $($arg)*)
    };
}

/// `CLOG_INFO`.
#[macro_export]
macro_rules! clog_info {
    ($logger:expr, $($arg:tt)*) => {
        $crate::clog_at_level!($logger, $crate::ClgLevel::Info, $($arg)*)
    };
}

/// `CLOG_DEBUG`.
#[macro_export]
macro_rules! clog_debug {
    ($logger:expr, $($arg:tt)*) => {
        $crate::clog_at_level!($logger, $crate::ClgLevel::Debug, $($arg)*)
    };
}

/// `CLOG_TRACE`.
#[macro_export]
macro_rules! clog_trace {
    ($logger:expr, $($arg:tt)*) => {
        $crate::clog_at_level!($logger, $crate::ClgLevel::Trace, $($arg)*)
    };
}

/// `CLOG_STR_FATAL`.
#[macro_export]
macro_rules! clog_str_fatal {
    ($logger:expr, $message:expr) => {
        $crate::clog_str_at_level!($logger, $crate::ClgLevel::Fatal, $message)
    };
}

/// `CLOG_STR_ERROR`.
#[macro_export]
macro_rules! clog_str_error {
    ($logger:expr, $message:expr) => {
        $crate::clog_str_at_level!($logger, $crate::ClgLevel::Error, $message)
    };
}

/// `CLOG_STR_WARN`.
#[macro_export]
macro_rules! clog_str_warn {
    ($logger:expr, $message:expr) => {
        $crate::clog_str_at_level!($logger, $crate::ClgLevel::Warn, $message)
    };
}

/// `CLOG_STR_INFO`.
#[macro_export]
macro_rules! clog_str_info {
    ($logger:expr, $message:expr) => {
        $crate::clog_str_at_level!($logger, $crate::ClgLevel::Info, $message)
    };
}

/// `CLOG_STR_DEBUG`.
#[macro_export]
macro_rules! clog_str_debug {
    ($logger:expr, $message:expr) => {
        $crate::clog_str_at_level!($logger, $crate::ClgLevel::Debug, $message)
    };
}

/// `CLOG_STR_TRACE`.
#[macro_export]
macro_rules! clog_str_trace {
    ($logger:expr, $message:expr) => {
        $crate::clog_str_at_level!($logger, $crate::ClgLevel::Trace, $message)
    };
}

/// `CLOG_INFO_NOCHECK`: log regardless of filters and levels (for a
/// few important messages like blend save and load); only the quiet
/// flag silences it. The logger must expose `check_nocheck(level)`.
#[macro_export]
macro_rules! clog_info_nocheck {
    ($logger:expr, $($arg:tt)*) => {{
        let logger = &mut $logger;
        if logger.check_nocheck($crate::ClgLevel::Info) {
            let source = $crate::ClgSource::from_file_line(
                file!(),
                line!(),
                module_path!(),
            );
            logger.log(
                $crate::ClgLevel::Info,
                source.as_source(),
                &format!($($arg)*),
            );
        }
    }};
}

/// `CLOG_STR_INFO_NOCHECK`.
#[macro_export]
macro_rules! clog_str_info_nocheck {
    ($logger:expr, $message:expr) => {{
        let logger = &mut $logger;
        if logger.check_nocheck($crate::ClgLevel::Info) {
            let source = $crate::ClgSource::from_file_line(
                file!(),
                line!(),
                module_path!(),
            );
            logger.log($crate::ClgLevel::Info, source.as_source(), $message);
        }
    }};
}

/// `CLG_LOGREF_DECLARE_GLOBAL`: declare a global reference for `id`.
/// Expands to a `static` behind a lock-free cell the caller resolves
/// through the global state; here it is simply a named constant
/// template the caller copies into a mutable static of their choosing.
#[macro_export]
macro_rules! clg_logref_declare_global {
    ($name:ident, $id:expr) => {
        pub static $name: $crate::ClgLogRef = $crate::ClgLogRef::new($id);
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_values_and_len() {
        assert_eq!(CLG_LEVEL_LEN, 6);
        assert_eq!(ClgLevel::Fatal.as_i32(), 0);
        assert_eq!(ClgLevel::Trace.as_i32(), 5);
        for level in ClgLevel::ALL {
            assert_eq!(ClgLevel::from_i32(level.as_i32()), Some(level));
        }
        assert_eq!(ClgLevel::from_i32(-1), None);
        assert_eq!(ClgLevel::from_i32(6), None);
    }

    #[test]
    fn allows_is_threshold() {
        assert!(ClgLevel::Warn.allows(ClgLevel::Fatal));
        assert!(ClgLevel::Warn.allows(ClgLevel::Warn));
        assert!(!ClgLevel::Warn.allows(ClgLevel::Info));
        assert!(ClgLevel::Trace.allows(ClgLevel::Trace));
        assert_eq!(ClgLevel::Info.min(ClgLevel::Warn), ClgLevel::Warn);
        assert_eq!(ClgLevel::Error.min(ClgLevel::Warn), ClgLevel::Error);
    }

    #[test]
    fn identifier_truncation() {
        assert_eq!(truncate_identifier("render.cycles"), "render.cycles");
        let long = "a".repeat(100);
        assert_eq!(truncate_identifier(&long).len(), 63);
        let ty = ClgLogType::new(&long, 7, ClgLevel::Info);
        assert_eq!(ty.identifier.len(), 63);
        assert_eq!(ty.context_id, 7);
        assert!(ty.allows(ClgLevel::Error));
        assert!(!ty.allows(ClgLevel::Debug));
    }

    #[test]
    fn nocheck_predicate() {
        // Not quiet: always emitted, whatever the category level.
        assert!(nocheck_allows(false, ClgLevel::Fatal, ClgLevel::Info));
        // Quiet: only when explicitly enabled by level.
        assert!(!nocheck_allows(true, ClgLevel::Warn, ClgLevel::Info));
        assert!(nocheck_allows(true, ClgLevel::Info, ClgLevel::Info));
        assert!(nocheck_allows(true, ClgLevel::Debug, ClgLevel::Info));
    }

    #[test]
    fn logref_starts_unresolved() {
        let reference = ClgLogRef::new("module.sub_module");
        assert_eq!(reference.identifier, "module.sub_module");
        assert!(!reference.is_resolved());
    }

    #[test]
    fn source_formatting() {
        let owned = ClgSource::from_file_line("src/main.cc", 42, "main");
        assert_eq!(owned.file_line, "src/main.cc:42");
        assert_eq!(owned.as_source().function, "main");
    }

    struct Recorder {
        level: ClgLevel,
        quiet: bool,
        messages: Vec<(ClgLevel, String)>,
    }

    impl Recorder {
        fn check(&mut self, level: ClgLevel) -> bool {
            self.level.allows(level)
        }
        fn check_nocheck(&mut self, level: ClgLevel) -> bool {
            nocheck_allows(self.quiet, self.level, level)
        }
        fn log(&mut self, level: ClgLevel, _source: ClgSource<'_>, message: &str) {
            self.messages.push((level, message.to_owned()));
        }
    }

    #[test]
    fn macros_gate_on_level() {
        let mut rec = Recorder {
            level: ClgLevel::Warn,
            quiet: false,
            messages: Vec::new(),
        };
        crate::clog_info!(rec, "hidden {}", 1);
        crate::clog_warn!(rec, "shown {}", 2);
        crate::clog_str_error!(rec, "also shown");
        crate::clog_info_nocheck!(rec, "nocheck {}", 3);
        assert_eq!(
            rec.messages,
            vec![
                (ClgLevel::Warn, "shown 2".to_owned()),
                (ClgLevel::Error, "also shown".to_owned()),
                (ClgLevel::Info, "nocheck 3".to_owned()),
            ]
        );
        assert!(crate::clog_check!(rec, ClgLevel::Error));
        assert!(!crate::clog_check!(rec, ClgLevel::Debug));
    }
}
