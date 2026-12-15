//! Rust counterpart of upstream Blender file `intern/clog/clog.cc`.
//!
//! Implementation of the C Logging Library: the category registry,
//! include/exclude identifier filters, message formatting (timestamp,
//! memory, category, level, source location, multi-line indenting,
//! ANSI colour), and the session-wide public API.
//!
//! This file is self-contained (not module-wired), so the small public
//! types from the header counterpart are restated here. Following the
//! workspace convention, OS effects are recorded as [`LogAction`]s
//! instead of being performed: writes to the output descriptor,
//! flushing, aborting on fatal, invoking callbacks, querying the clock
//! / memory / tty, and toggling the Windows console mode. Callers pass
//! the queried values (tick, memory in use, tty-ness) in, and receive
//! the actions the original would have taken, in order. The one
//! deliberate deviation: basename extraction for a path without any
//! separator returns the whole text, where the original's unsigned
//! offset underflows (undefined behaviour).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/clog/clog.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1014;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::BTreeSet;

// ---------------------------------------------------------------------
// Public types (restated from the header; this file is self-contained)
// ---------------------------------------------------------------------

/// Severity / verbosity level; lower is more severe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum ClgLevel {
    Fatal = 0,
    Error = 1,
    Warn = 2,
    Info = 3,
    Debug = 4,
    Trace = 5,
}

/// Number of levels.
pub const CLG_LEVEL_LEN: usize = ClgLevel::Trace as usize + 1;

impl ClgLevel {
    /// The less verbose of two levels.
    pub fn min(self, other: ClgLevel) -> ClgLevel {
        if self <= other {
            self
        } else {
            other
        }
    }
}

/// Maximum identifier length kept at registration (`char[64]` storage
/// including the terminating NUL).
pub const CLG_IDENTIFIER_MAX_LEN: usize = 63;

/// Truncate an identifier to the fixed storage size.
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

/// One registered logging category.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClgLogType {
    pub identifier: String,
    pub level: ClgLevel,
}

/// A declared logging-site handle; `type_index` is resolved lazily and
/// cleared when the context is freed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClgLogRef {
    pub identifier: &'static str,
    pub type_index: Option<usize>,
}

impl ClgLogRef {
    pub const fn new(identifier: &'static str) -> ClgLogRef {
        ClgLogRef {
            identifier,
            type_index: None,
        }
    }
}

/// Which of the three context callbacks an action refers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CallbackKind {
    Error,
    Fatal,
    Backtrace,
}

/// A registered callback, identified by name; invoking it is recorded
/// as an action rather than performed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Callback {
    pub name: &'static str,
}

/// An OS / host effect the original performs, recorded in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogAction {
    /// `write(fd, bytes)` under the global log mutex.
    Write { fd: i32, bytes: Vec<u8> },
    /// `fflush(output_file)`.
    Flush { fd: i32 },
    /// Invoke a user callback with the output handle.
    InvokeCallback {
        kind: CallbackKind,
        name: &'static str,
        fd: i32,
    },
    /// `abort()` after a fatal message (or uninitialised use).
    Abort,
    /// `fprintf(stderr, ...)` diagnostic.
    WriteStderr { message: String },
    /// Windows: `SetConsoleMode` enabling virtual-terminal processing.
    EnableVirtualTerminal { previous_mode: u32, new_mode: u32 },
    /// Windows: restore the console mode saved at output-set time.
    RestoreConsoleMode { mode: u32 },
}

/// Path separator used for basename extraction on this platform.
pub const PATHSEP_CHAR: char = if cfg!(windows) { '\\' } else { '/' };

// ---------------------------------------------------------------------
// Mini string buffer
// ---------------------------------------------------------------------

/// Initial (stack) capacity of the formatting buffer.
pub const CLOG_BUF_LEN_INIT: usize = 512;

/// Upper bound accepted by the formatted-append path; a formatted
/// message needing at least this much total space is dropped.
pub const CLOG_FORMAT_LEN_MAX: usize = 65535;

/// Growable byte buffer modelling `CLogStringBuf`: starts on a fixed
/// stack buffer and moves to heap allocation (doubling) when it
/// outgrows it, so a whole message is emitted with a single write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CLogStringBuf {
    data: Vec<u8>,
    len_alloc: usize,
    is_alloc: bool,
}

impl Default for CLogStringBuf {
    fn default() -> Self {
        Self::new()
    }
}

impl CLogStringBuf {
    /// Initialise over a stack buffer of [`CLOG_BUF_LEN_INIT`] bytes.
    pub fn new() -> CLogStringBuf {
        CLogStringBuf::with_stack_len(CLOG_BUF_LEN_INIT)
    }

    /// Initialise over a stack buffer of `buf_stack_len` bytes.
    pub fn with_stack_len(buf_stack_len: usize) -> CLogStringBuf {
        CLogStringBuf {
            data: Vec::new(),
            len_alloc: buf_stack_len,
            is_alloc: false,
        }
    }

    /// Current length in bytes.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Whether nothing has been appended yet.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Modelled allocation size (stack length until first growth).
    pub fn len_alloc(&self) -> usize {
        self.len_alloc
    }

    /// Whether the buffer has moved to heap allocation.
    pub fn is_alloc(&self) -> bool {
        self.is_alloc
    }

    /// The buffered bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.data
    }

    /// The buffered text (lossy; log text is expected to be UTF-8).
    pub fn as_str(&self) -> String {
        String::from_utf8_lossy(&self.data).into_owned()
    }

    /// Ensure room for `len` bytes total: double the allocation, or
    /// take `len` if that is larger. No-op when it already fits.
    pub fn reserve(&mut self, len: usize) {
        if len > self.len_alloc {
            self.len_alloc *= 2;
            self.len_alloc = self.len_alloc.max(len);
            self.is_alloc = true;
        }
    }

    /// Append `str` (the original takes an explicit length; a slice
    /// carries its own).
    pub fn append(&mut self, str: &str) {
        self.append_bytes(str.as_bytes());
    }

    /// Append raw bytes.
    pub fn append_bytes(&mut self, bytes: &[u8]) {
        self.reserve(self.data.len() + bytes.len());
        self.data.extend_from_slice(bytes);
    }

    /// Append `len` copies of byte `c`.
    pub fn append_char(&mut self, c: u8, len: usize) {
        self.reserve(self.data.len() + len);
        self.data.resize(self.data.len() + len, c);
    }

    /// Append an already-formatted message, modelling the
    /// `vsnprintf` loop: if it fits the spare capacity it is appended;
    /// if growing to fit would reach [`CLOG_FORMAT_LEN_MAX`] the
    /// message is silently dropped; otherwise grow and append.
    pub fn append_formatted(&mut self, formatted: &str) {
        let len_avail = self.len_alloc.saturating_sub(self.data.len());
        if formatted.len() < len_avail {
            self.data.extend_from_slice(formatted.as_bytes());
            return;
        }
        // +1 for the null terminator the original accounts for.
        let len_alloc = self.data.len() + formatted.len() + 1;
        if len_alloc >= CLOG_FORMAT_LEN_MAX {
            return;
        }
        self.reserve(len_alloc);
        self.data.extend_from_slice(formatted.as_bytes());
    }

    /// Indent continuation lines to align under the first line: after
    /// every newline, insert `indent_len` spaces with a `|` marker at
    /// position `indent_len - 2`. No-op for indents under 2 or when
    /// there is no newline.
    pub fn indent_multiline(&mut self, indent_len: usize) {
        if indent_len < 2 {
            return;
        }
        let num_newlines = self.data.iter().filter(|&&b| b == b'\n').count();
        if num_newlines == 0 {
            return;
        }
        let old = std::mem::take(&mut self.data);
        self.len_alloc = old.len() + num_newlines * indent_len;
        self.is_alloc = true;
        let mut out = Vec::with_capacity(self.len_alloc);
        for &byte in &old {
            out.push(byte);
            if byte == b'\n' {
                let start = out.len();
                out.resize(start + indent_len, b' ');
                out[start + indent_len - 2] = b'|';
            }
        }
        self.data = out;
    }
}

// ---------------------------------------------------------------------
// Colour and level text
// ---------------------------------------------------------------------

/// ANSI colour slots used by the formatter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum ELogColor {
    Default = 0,
    Red = 1,
    Green = 2,
    Yellow = 3,
    Dim = 4,
    Reset = 5,
}

/// Number of colour slots.
pub const COLOR_LEN: usize = ELogColor::Reset as usize + 1;

/// Build the colour table: all empty strings when colour is off,
/// otherwise the bold/dim ANSI escapes the original uses.
pub fn color_table_init(use_color: bool) -> [&'static str; COLOR_LEN] {
    let mut table = [""; COLOR_LEN];
    if use_color {
        table[ELogColor::Default as usize] = "\u{1b}[1;37m";
        table[ELogColor::Red as usize] = "\u{1b}[1;31m";
        table[ELogColor::Green as usize] = "\u{1b}[1;32m";
        table[ELogColor::Yellow as usize] = "\u{1b}[1;33m";
        table[ELogColor::Dim as usize] = "\u{1b}[2;37m";
        table[ELogColor::Reset as usize] = "\u{1b}[0m";
    }
    table
}

/// Display text for a level. Note `Warn` prints as `WARNING`.
pub fn level_as_text(level: ClgLevel) -> &'static str {
    match level {
        ClgLevel::Fatal => "FATAL",
        ClgLevel::Error => "ERROR",
        ClgLevel::Warn => "WARNING",
        ClgLevel::Info => "INFO",
        ClgLevel::Debug => "DEBUG",
        ClgLevel::Trace => "TRACE",
    }
}

/// Colour for a level: red for fatal/error, yellow for warnings,
/// default otherwise.
pub fn level_to_color(level: ClgLevel) -> ELogColor {
    match level {
        ClgLevel::Fatal | ClgLevel::Error => ELogColor::Red,
        ClgLevel::Warn => ELogColor::Yellow,
        ClgLevel::Info | ClgLevel::Debug | ClgLevel::Trace => ELogColor::Default,
    }
}

// ---------------------------------------------------------------------
// Context: registry, filters, output configuration
// ---------------------------------------------------------------------

/// One include/exclude filter pattern (`CLG_IDFilter`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdFilter {
    pub match_text: String,
}

/// Platform facts needed when (re)setting the output, supplied by the
/// caller in place of the original's `isatty` / console-mode queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputPlatform {
    /// Unix-like: colour iff the descriptor is a tty.
    Posix,
    /// Windows: colour only on Windows 10+ with a tty and a successful
    /// `SetConsoleMode(ENABLE_VIRTUAL_TERMINAL_PROCESSING)`.
    Windows {
        windows10_or_greater: bool,
        previous_console_mode: u32,
        set_console_mode_succeeds: bool,
    },
}

/// `ENABLE_VIRTUAL_TERMINAL_PROCESSING` console-mode flag.
pub const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;

/// The logging context (`CLogContext`): registered categories, filters,
/// output configuration, and callbacks. The original guards the type
/// list with a pthread mutex and serialises writes with a global
/// mutex; here `&mut self` provides the same exclusion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CLogContext {
    /// Registered categories in registration order. (The original
    /// prepends to a singly linked list; order is unobservable there
    /// beyond iteration, and registration order keeps indices stable.)
    pub types: Vec<ClgLogType>,
    /// `[exclude, include]` filter lists, most recently added first.
    pub filters: [Vec<IdFilter>; 2],
    pub use_color: bool,
    pub use_source: bool,
    pub use_basename: bool,
    pub use_timestamp: bool,
    pub use_memory: bool,
    /// Borrowed output descriptor (the original also keeps the
    /// `FILE *`; the descriptor is what writes use).
    pub output_fd: i32,
    /// Tick (ms) at which timestamping was enabled.
    pub timestamp_tick_start: u64,
    /// Level given to newly registered categories that pass the
    /// filters; also the level `level_set` applies everywhere.
    pub default_level: ClgLevel,
    pub error_fn: Option<Callback>,
    pub fatal_fn: Option<Callback>,
    pub backtrace_fn: Option<Callback>,
    /// Windows console mode saved at output-set time, restored on free.
    pub previous_console_mode: Option<u32>,
}

impl CLogContext {
    /// Create a context: default level `Warn`, source locations on,
    /// output to stdout (fd 1). Colour follows the tty-ness of the
    /// initial output, supplied by the caller.
    pub fn new(stdout_is_tty: bool) -> CLogContext {
        let mut ctx = CLogContext {
            types: Vec::new(),
            filters: [Vec::new(), Vec::new()],
            use_color: false,
            use_source: true,
            use_basename: false,
            use_timestamp: false,
            use_memory: false,
            output_fd: 1,
            timestamp_tick_start: 0,
            default_level: ClgLevel::Warn,
            error_fn: None,
            fatal_fn: None,
            backtrace_fn: None,
            previous_console_mode: None,
        };
        ctx.output_set(1, stdout_is_tty, OutputPlatform::Posix);
        ctx
    }

    /// Redirect output and recompute colour support. Returns the
    /// recorded console-mode action on Windows, if any.
    pub fn output_set(
        &mut self,
        fd: i32,
        is_tty: bool,
        platform: OutputPlatform,
    ) -> Vec<LogAction> {
        self.output_fd = fd;
        let mut actions = Vec::new();
        match platform {
            OutputPlatform::Posix => {
                self.use_color = is_tty;
            }
            OutputPlatform::Windows {
                windows10_or_greater,
                previous_console_mode,
                set_console_mode_succeeds,
            } => {
                self.previous_console_mode = Some(previous_console_mode);
                self.use_color = false;
                if windows10_or_greater && is_tty && set_console_mode_succeeds {
                    self.use_color = true;
                    actions.push(LogAction::EnableVirtualTerminal {
                        previous_mode: previous_console_mode,
                        new_mode: previous_console_mode
                            | ENABLE_VIRTUAL_TERMINAL_PROCESSING,
                    });
                }
            }
        }
        actions
    }

    pub fn output_use_source_set(&mut self, value: bool) {
        self.use_source = value;
    }

    pub fn output_use_basename_set(&mut self, value: bool) {
        self.use_basename = value;
    }

    /// Toggle timestamps; enabling restarts the elapsed-time origin
    /// at `now_tick_ms` (the caller's clock query).
    pub fn output_use_timestamp_set(&mut self, value: bool, now_tick_ms: u64) {
        self.use_timestamp = value;
        if self.use_timestamp {
            self.timestamp_tick_start = now_tick_ms;
        }
    }

    pub fn output_use_memory_set(&mut self, value: bool) {
        self.use_memory = value;
    }

    pub fn error_fn_set(&mut self, error_fn: Option<Callback>) {
        self.error_fn = error_fn;
    }

    pub fn fatal_fn_set(&mut self, fatal_fn: Option<Callback>) {
        self.fatal_fn = fatal_fn;
    }

    pub fn backtrace_fn_set(&mut self, backtrace_fn: Option<Callback>) {
        self.backtrace_fn = backtrace_fn;
    }

    fn type_filter_append(list: &mut Vec<IdFilter>, type_match: &str) {
        if type_match.is_empty() {
            return;
        }
        list.insert(
            0,
            IdFilter {
                match_text: type_match.to_owned(),
            },
        );
    }

    /// Add an exclude pattern. Checked before include patterns, so an
    /// excluded category stays excluded even if also included.
    pub fn type_filter_exclude(&mut self, type_match: &str) {
        Self::type_filter_append(&mut self.filters[0], type_match);
    }

    /// Add an include pattern. Including anything raises the default
    /// level to at least `Info`, so included categories are audible.
    pub fn type_filter_include(&mut self, type_match: &str) {
        Self::type_filter_append(&mut self.filters[1], type_match);
        if self.default_level <= ClgLevel::Warn {
            self.default_level = ClgLevel::Info;
        }
    }

    /// Set the default level and apply it to every existing category,
    /// overriding per-category filter outcomes.
    pub fn level_set(&mut self, level: ClgLevel) {
        self.default_level = level;
        for ty in &mut self.types {
            ty.level = level;
        }
    }

    /// Filter test for an identifier, with very basic globbing:
    /// - `foo` matches everything starting with `foo`.
    /// - `*bar*` matches `foo.bar`, `baz.bar`, `foo.barbaz`.
    /// - `*` matches everything.
    /// - `foo.*` is kept for backwards compatibility and matches
    ///   `foo` itself and anything under `foo.`.
    ///
    /// Exclude patterns are consulted first; the first match decides.
    /// With no filters at all and a default level of `Info` or above,
    /// everything matches; otherwise nothing does.
    pub fn filter_check(&self, identifier: &str) -> bool {
        if self.filters[0].is_empty()
            && self.filters[1].is_empty()
            && self.default_level >= ClgLevel::Info
        {
            return true;
        }
        for (index, list) in self.filters.iter().enumerate() {
            for filter in list {
                if filter_matches(&filter.match_text, identifier) {
                    return index == 1;
                }
            }
        }
        false
    }

    /// Find a registered category by (truncated) identifier. Only used
    /// to obtain an initial handle, never per logging call.
    pub fn type_find_by_name(&self, identifier: &str) -> Option<usize> {
        let identifier = truncate_identifier(identifier);
        self.types
            .iter()
            .position(|ty| ty.identifier == identifier)
    }

    /// Register a new category. Its level is the default level when it
    /// passes the filters, otherwise the default capped at `Warn` (so
    /// errors and warnings still show). Returns its index.
    pub fn type_register(&mut self, identifier: &str) -> usize {
        debug_assert!(self.type_find_by_name(identifier).is_none());
        let identifier = truncate_identifier(identifier).to_owned();
        let level = if self.filter_check(&identifier) {
            self.default_level
        } else {
            self.default_level.min(ClgLevel::Warn)
        };
        self.types.push(ClgLogType { identifier, level });
        self.types.len() - 1
    }

    /// Actions for the error callback, if one is set.
    pub fn error_action(&self) -> Vec<LogAction> {
        match self.error_fn {
            Some(callback) => vec![LogAction::InvokeCallback {
                kind: CallbackKind::Error,
                name: callback.name,
                fd: self.output_fd,
            }],
            None => Vec::new(),
        }
    }

    /// Actions for a fatal message: fatal callback if set, flush,
    /// abort.
    pub fn fatal_action(&self) -> Vec<LogAction> {
        let mut actions = Vec::new();
        if let Some(callback) = self.fatal_fn {
            actions.push(LogAction::InvokeCallback {
                kind: CallbackKind::Fatal,
                name: callback.name,
                fd: self.output_fd,
            });
        }
        actions.push(LogAction::Flush {
            fd: self.output_fd,
        });
        actions.push(LogAction::Abort);
        actions
    }

    /// Actions for the backtrace callback. The original dereferences
    /// the callback unconditionally here; callers check it is set.
    pub fn backtrace_action(&self) -> Vec<LogAction> {
        match self.backtrace_fn {
            Some(callback) => vec![
                LogAction::InvokeCallback {
                    kind: CallbackKind::Backtrace,
                    name: callback.name,
                    fd: self.output_fd,
                },
                LogAction::Flush {
                    fd: self.output_fd,
                },
            ],
            None => Vec::new(),
        }
    }

    /// Free the context: on Windows the saved console mode is
    /// restored. Categories and filters are dropped with `self`.
    pub fn free(self) -> Vec<LogAction> {
        match self.previous_console_mode {
            Some(mode) => vec![LogAction::RestoreConsoleMode { mode }],
            None => Vec::new(),
        }
    }
}

/// One filter pattern against one identifier; see
/// [`CLogContext::filter_check`] for the pattern language.
pub fn filter_matches(pattern: &str, identifier: &str) -> bool {
    if pattern == "*" || identifier.starts_with(pattern) {
        return true;
    }
    if pattern.len() >= 2 && pattern.starts_with('*') && pattern.ends_with('*') {
        let inner = &pattern[1..pattern.len() - 1];
        if identifier.contains(inner) {
            return true;
        }
    } else if let Some(prefix) = pattern.strip_suffix(".*") {
        // `foo.*` matches `foo` and `foo.<anything>`.
        if identifier == prefix
            || (identifier.len() > prefix.len()
                && identifier.starts_with(prefix)
                && identifier.as_bytes()[prefix.len()] == b'.')
        {
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------------
// Message formatting
// ---------------------------------------------------------------------

/// Format an elapsed-time prefix from a tick delta in milliseconds:
/// `MM:SS.mmm  `, or `HH:MM:SS.mmm  ` once an hour has passed.
pub fn format_timestamp(elapsed_ms: u64) -> String {
    let h = elapsed_ms / (1000 * 60 * 60);
    let m = (elapsed_ms / (1000 * 60)) % 60;
    let s = (elapsed_ms / 1000) % 60;
    let r = elapsed_ms % 1000;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}.{r:03}  ")
    } else {
        format!("{m:02}:{s:02}.{r:03}  ")
    }
}

/// Format the memory prefix: whole mebibytes as `123M`, padded to a
/// width of 5, plus two trailing spaces.
pub fn format_memory(memory_in_use_bytes: u64) -> String {
    let text = format!("{}M", memory_in_use_bytes / (1024 * 1024));
    let num_spaces = 5usize.saturating_sub(text.len());
    format!("{text}{}", " ".repeat(num_spaces + 2))
}

/// Append the level prefix: only levels more severe than `Info` are
/// labelled (`FATAL `, `ERROR `, `WARNING `), colourised when enabled.
pub fn write_level(buf: &mut CLogStringBuf, level: ClgLevel, use_color: bool) {
    if level >= ClgLevel::Info {
        return;
    }
    if use_color {
        let table = color_table_init(true);
        buf.append(table[level_to_color(level) as usize]);
        buf.append(level_as_text(level));
        buf.append(table[ELogColor::Reset as usize]);
    } else {
        buf.append(level_as_text(level));
    }
    buf.append(" ");
}

/// Append the category identifier, padded to a width of 16 plus one
/// separating space.
pub fn write_type(buf: &mut CLogStringBuf, identifier: &str) {
    buf.append(identifier);
    let num_spaces = 16usize.saturating_sub(identifier.len());
    buf.append_char(b' ', num_spaces + 1);
}

/// Strip directories from a `file:line` text when `use_basename`:
/// keep everything after the last path separator. A text without a
/// separator is kept whole.
pub fn basename_of(file_line: &str, use_basename: bool) -> &str {
    if !use_basename {
        return file_line;
    }
    match file_line.rfind(PATHSEP_CHAR) {
        Some(index) => &file_line[index + PATHSEP_CHAR.len_utf8()..],
        None => file_line,
    }
}

/// Append `file:line function`, dimmed when colour is enabled.
pub fn write_file_line_fn(
    buf: &mut CLogStringBuf,
    file_line: &str,
    function: &str,
    use_basename: bool,
    use_color: bool,
) {
    let table = color_table_init(use_color);
    if use_color {
        buf.append(table[ELogColor::Dim as usize]);
    }
    buf.append(basename_of(file_line, use_basename));
    buf.append(" ");
    buf.append(function);
    if use_color {
        buf.append(table[ELogColor::Reset as usize]);
    }
}

/// Inputs the original queries from the OS while formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatInputs {
    /// Current tick in milliseconds (clock query).
    pub now_tick_ms: u64,
    /// Memory in use in bytes (guardedalloc query).
    pub memory_in_use_bytes: u64,
}

impl CLogContext {
    /// Assemble one log line (without performing the write):
    /// optional timestamp, optional memory, padded category, `| `,
    /// level label, message, optional source line, multi-line
    /// indenting, trailing newline. `formatted` selects the
    /// formatted-append path with its length cap.
    pub fn format_message(
        &self,
        identifier: &str,
        level: ClgLevel,
        file_line: &str,
        function: &str,
        message: &str,
        formatted: bool,
        inputs: FormatInputs,
    ) -> Vec<u8> {
        let mut buf = CLogStringBuf::new();
        if self.use_timestamp {
            let elapsed = inputs.now_tick_ms.wrapping_sub(self.timestamp_tick_start);
            buf.append(&format_timestamp(elapsed));
        }
        if self.use_memory {
            buf.append(&format_memory(inputs.memory_in_use_bytes));
        }
        write_type(&mut buf, identifier);
        buf.append("| ");
        let multiline_indent_len = buf.len();

        write_level(&mut buf, level, self.use_color);
        if formatted {
            buf.append_formatted(message);
        } else {
            buf.append(message);
        }

        if self.use_source {
            buf.append("\n");
            write_file_line_fn(
                &mut buf,
                file_line,
                function,
                self.use_basename,
                self.use_color,
            );
        }

        buf.indent_multiline(multiline_indent_len);
        buf.append("\n");
        buf.as_bytes().to_vec()
    }

    /// Shared tail of the two logging entry points: write the line,
    /// run the backtrace callback if set, then the level actions.
    /// `error_action` is only taken by the formatted entry point —
    /// an asymmetry of the original, preserved here.
    fn emit(
        &self,
        bytes: Vec<u8>,
        level: ClgLevel,
        take_error_action: bool,
    ) -> Vec<LogAction> {
        let mut actions = vec![LogAction::Write {
            fd: self.output_fd,
            bytes,
        }];
        if self.backtrace_fn.is_some() {
            actions.extend(self.backtrace_action());
        }
        if take_error_action && level == ClgLevel::Error {
            actions.extend(self.error_action());
        }
        if level == ClgLevel::Fatal {
            actions.extend(self.fatal_action());
        }
        actions
    }

    /// `CLG_log_str`: log a pre-formatted string. Note it does not
    /// take the error action; only the formatted entry point does.
    pub fn log_str(
        &self,
        identifier: &str,
        level: ClgLevel,
        file_line: &str,
        function: &str,
        message: &str,
        inputs: FormatInputs,
    ) -> Vec<LogAction> {
        let bytes =
            self.format_message(identifier, level, file_line, function, message, false, inputs);
        self.emit(bytes, level, false)
    }

    /// `CLG_logf`: log a formatted message (the caller supplies the
    /// formatted text, as `vsnprintf` would produce; the length cap
    /// still applies). Takes the error action at `Error` level.
    pub fn log_formatted(
        &self,
        identifier: &str,
        level: ClgLevel,
        file_line: &str,
        function: &str,
        message: &str,
        inputs: FormatInputs,
    ) -> Vec<LogAction> {
        let bytes =
            self.format_message(identifier, level, file_line, function, message, true, inputs);
        self.emit(bytes, level, true)
    }

    /// `CLG_log_raw`: write raw text without any formatting (and
    /// without the log mutex, as in the original).
    pub fn log_raw(&self, message: &str) -> Vec<LogAction> {
        vec![LogAction::Write {
            fd: self.output_fd,
            bytes: message.as_bytes().to_vec(),
        }]
    }
}

// ---------------------------------------------------------------------
// Public API over the global context
// ---------------------------------------------------------------------

/// Session state behind the public API: the single global context, the
/// global list of declared references, and the quiet flag (kept
/// separate so it survives freeing the context, as in the original).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClgGlobal {
    pub ctx: Option<CLogContext>,
    pub refs: Vec<ClgLogRef>,
    pub quiet: bool,
    /// Colour table initialised from the context at `init` time.
    pub color_table: [&'static str; COLOR_LEN],
}

impl Default for ClgGlobal {
    fn default() -> Self {
        Self::new()
    }
}

impl ClgGlobal {
    pub fn new() -> ClgGlobal {
        ClgGlobal {
            ctx: None,
            refs: Vec::new(),
            quiet: false,
            color_table: color_table_init(false),
        }
    }

    /// `CLG_init`: create the context and initialise the colour table
    /// from its colour support.
    pub fn init(&mut self, stdout_is_tty: bool) {
        let ctx = CLogContext::new(stdout_is_tty);
        self.color_table = color_table_init(ctx.use_color);
        self.ctx = Some(ctx);
    }

    /// `CLG_exit`: free the context and clear every reference's
    /// resolved type, so later use re-resolves against a new context.
    pub fn exit(&mut self) -> Vec<LogAction> {
        for reference in &mut self.refs {
            reference.type_index = None;
        }
        match self.ctx.take() {
            Some(ctx) => ctx.free(),
            None => Vec::new(),
        }
    }

    fn ctx_mut(&mut self) -> &mut CLogContext {
        self.ctx
            .as_mut()
            .expect("CLG API used without CLG_init")
    }

    pub fn output_set(
        &mut self,
        fd: i32,
        is_tty: bool,
        platform: OutputPlatform,
    ) -> Vec<LogAction> {
        self.ctx_mut().output_set(fd, is_tty, platform)
    }

    pub fn output_use_source_set(&mut self, value: bool) {
        self.ctx_mut().output_use_source_set(value);
    }

    pub fn output_use_basename_set(&mut self, value: bool) {
        self.ctx_mut().output_use_basename_set(value);
    }

    pub fn output_use_timestamp_set(&mut self, value: bool, now_tick_ms: u64) {
        self.ctx_mut().output_use_timestamp_set(value, now_tick_ms);
    }

    pub fn output_use_memory_set(&mut self, value: bool) {
        self.ctx_mut().output_use_memory_set(value);
    }

    pub fn error_fn_set(&mut self, error_fn: Option<Callback>) {
        self.ctx_mut().error_fn_set(error_fn);
    }

    pub fn fatal_fn_set(&mut self, fatal_fn: Option<Callback>) {
        self.ctx_mut().fatal_fn_set(fatal_fn);
    }

    pub fn backtrace_fn_set(&mut self, backtrace_fn: Option<Callback>) {
        self.ctx_mut().backtrace_fn_set(backtrace_fn);
    }

    pub fn type_filter_exclude(&mut self, type_match: &str) {
        self.ctx_mut().type_filter_exclude(type_match);
    }

    pub fn type_filter_include(&mut self, type_match: &str) {
        self.ctx_mut().type_filter_include(type_match);
    }

    pub fn level_set(&mut self, level: ClgLevel) {
        self.ctx_mut().level_set(level);
    }

    /// `CLG_quiet_set`: quieten `*_NOCHECK` messages that would
    /// otherwise print regardless of filters and levels. Explicitly
    /// enabled filters/levels are not silenced.
    pub fn quiet_set(&mut self, quiet: bool) {
        self.quiet = quiet;
    }

    pub fn quiet_get(&self) -> bool {
        self.quiet
    }

    /// `CLG_logref_register`: add a declared reference to the global
    /// list (for shutdown clearing and category enumeration). Returns
    /// its index in the list.
    pub fn logref_register(&mut self, identifier: &'static str) -> usize {
        self.refs.push(ClgLogRef::new(identifier));
        self.refs.len() - 1
    }

    /// `CLG_logref_list_all`: the sorted set of unique declared
    /// identifiers.
    pub fn logref_list_all(&self) -> Vec<&'static str> {
        let identifiers: BTreeSet<&'static str> =
            self.refs.iter().map(|reference| reference.identifier).collect();
        identifiers.into_iter().collect()
    }

    /// `CLG_logref_init`: resolve a reference to its category,
    /// registering the category on first use. Using logging without
    /// initialisation is fatal in the original; here the diagnostic
    /// and abort are returned as recorded actions.
    pub fn logref_init(&mut self, ref_index: usize) -> Result<usize, Vec<LogAction>> {
        if self.refs[ref_index].type_index.is_some() {
            return Ok(self.refs[ref_index].type_index.unwrap());
        }
        if self.ctx.is_none() {
            return Err(vec![
                LogAction::WriteStderr {
                    message: "CLG logging used without initialization, aborting.\n"
                        .to_owned(),
                },
                LogAction::Abort,
            ]);
        }
        let identifier = self.refs[ref_index].identifier;
        let ctx = self.ctx.as_mut().unwrap();
        let type_index = match ctx.type_find_by_name(identifier) {
            Some(index) => index,
            None => ctx.type_register(identifier),
        };
        self.refs[ref_index].type_index = Some(type_index);
        Ok(type_index)
    }

    /// `CLOG_ENSURE` + level test (`CLOG_CHECK`).
    pub fn check(
        &mut self,
        ref_index: usize,
        level: ClgLevel,
    ) -> Result<bool, Vec<LogAction>> {
        let type_index = self.logref_init(ref_index)?;
        let ctx = self.ctx.as_ref().unwrap();
        Ok(ctx.types[type_index].level >= level)
    }

    /// Level test for the `*_NOCHECK` forms: emit unless quiet and
    /// not explicitly enabled.
    pub fn check_nocheck(
        &mut self,
        ref_index: usize,
        level: ClgLevel,
    ) -> Result<bool, Vec<LogAction>> {
        let type_index = self.logref_init(ref_index)?;
        let ctx = self.ctx.as_ref().unwrap();
        Ok(!self.quiet || ctx.types[type_index].level >= level)
    }

    /// Log a pre-formatted string through a reference, if its level
    /// allows. Returns the recorded actions (empty when filtered).
    pub fn log_str_at_level(
        &mut self,
        ref_index: usize,
        level: ClgLevel,
        file_line: &str,
        function: &str,
        message: &str,
        inputs: FormatInputs,
    ) -> Result<Vec<LogAction>, Vec<LogAction>> {
        if !self.check(ref_index, level)? {
            return Ok(Vec::new());
        }
        let type_index = self.refs[ref_index].type_index.unwrap();
        let ctx = self.ctx.as_ref().unwrap();
        let identifier = ctx.types[type_index].identifier.clone();
        Ok(ctx.log_str(&identifier, level, file_line, function, message, inputs))
    }

    /// Log a formatted message through a reference, if its level
    /// allows.
    pub fn log_formatted_at_level(
        &mut self,
        ref_index: usize,
        level: ClgLevel,
        file_line: &str,
        function: &str,
        message: &str,
        inputs: FormatInputs,
    ) -> Result<Vec<LogAction>, Vec<LogAction>> {
        if !self.check(ref_index, level)? {
            return Ok(Vec::new());
        }
        let type_index = self.refs[ref_index].type_index.unwrap();
        let ctx = self.ctx.as_ref().unwrap();
        let identifier = ctx.types[type_index].identifier.clone();
        Ok(ctx.log_formatted(
            &identifier,
            level,
            file_line,
            function,
            message,
            inputs,
        ))
    }

    /// `CLG_color_support_get`: resolve the reference, then report the
    /// context's colour support.
    pub fn color_support_get(
        &mut self,
        ref_index: usize,
    ) -> Result<bool, Vec<LogAction>> {
        self.logref_init(ref_index)?;
        Ok(self.ctx.as_ref().unwrap().use_color)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs() -> FormatInputs {
        FormatInputs {
            now_tick_ms: 0,
            memory_in_use_bytes: 0,
        }
    }

    fn write_text(actions: &[LogAction]) -> String {
        match &actions[0] {
            LogAction::Write { bytes, .. } => String::from_utf8(bytes.clone()).unwrap(),
            other => panic!("expected write, got {other:?}"),
        }
    }

    #[test]
    fn string_buf_growth() {
        let mut buf = CLogStringBuf::with_stack_len(8);
        buf.append("abcd");
        assert_eq!(buf.len_alloc(), 8);
        assert!(!buf.is_alloc());
        buf.append("efghij"); // needs 10: double 8 -> 16
        assert_eq!(buf.len_alloc(), 16);
        assert!(buf.is_alloc());
        assert_eq!(buf.as_str(), "abcdefghij");
        buf.append_char(b' ', 3);
        assert_eq!(buf.as_str(), "abcdefghij   ");
        buf.reserve(100);
        assert_eq!(buf.len_alloc(), 100);
    }

    #[test]
    fn string_buf_formatted_cap() {
        let mut buf = CLogStringBuf::new();
        buf.append_formatted("hello");
        assert_eq!(buf.as_str(), "hello");
        // A formatted message that would reach the cap is dropped.
        let huge = "x".repeat(CLOG_FORMAT_LEN_MAX);
        buf.append_formatted(&huge);
        assert_eq!(buf.as_str(), "hello");
        // One that fits under the cap grows the buffer and appends.
        let big = "y".repeat(1000);
        buf.append_formatted(&big);
        assert_eq!(buf.len(), 1005);
    }

    #[test]
    fn indent_multiline_rules() {
        let mut buf = CLogStringBuf::new();
        buf.append("one\ntwo\nthree");
        buf.indent_multiline(4);
        assert_eq!(buf.as_str(), "one\n  | two\n  | three");

        let mut single = CLogStringBuf::new();
        single.append("no newlines");
        single.indent_multiline(10);
        assert_eq!(single.as_str(), "no newlines");

        let mut tiny = CLogStringBuf::new();
        tiny.append("a\nb");
        tiny.indent_multiline(1);
        assert_eq!(tiny.as_str(), "a\nb");
    }

    #[test]
    fn level_text_and_color() {
        assert_eq!(level_as_text(ClgLevel::Warn), "WARNING");
        assert_eq!(level_as_text(ClgLevel::Info), "INFO");
        assert_eq!(level_to_color(ClgLevel::Fatal), ELogColor::Red);
        assert_eq!(level_to_color(ClgLevel::Error), ELogColor::Red);
        assert_eq!(level_to_color(ClgLevel::Warn), ELogColor::Yellow);
        assert_eq!(level_to_color(ClgLevel::Trace), ELogColor::Default);
        assert_eq!(color_table_init(false), [""; COLOR_LEN]);
        let table = color_table_init(true);
        assert_eq!(table[ELogColor::Red as usize], "\u{1b}[1;31m");
        assert_eq!(table[ELogColor::Reset as usize], "\u{1b}[0m");
    }

    #[test]
    fn filter_patterns() {
        // Prefix matching.
        assert!(filter_matches("foo", "foo"));
        assert!(filter_matches("foo", "foo.bar"));
        assert!(filter_matches("foo", "foobar"));
        assert!(!filter_matches("foo.bar", "foo"));
        // Wildcard.
        assert!(filter_matches("*", "anything.at.all"));
        // Contains.
        assert!(filter_matches("*bar*", "foo.bar"));
        assert!(filter_matches("*bar*", "baz.bar"));
        assert!(filter_matches("*bar*", "foo.barbaz"));
        assert!(!filter_matches("*bar*", "foo.baz"));
        assert!(filter_matches("**", "foo"));
        // Backwards-compatible `.*` suffix.
        assert!(filter_matches("foo.*", "foo"));
        assert!(filter_matches("foo.*", "foo.bar"));
        assert!(!filter_matches("foo.*", "foobar"));
        assert!(!filter_matches("foo.*", "bar.foo"));
    }

    #[test]
    fn filter_check_defaults_and_precedence() {
        let mut ctx = CLogContext::new(false);
        // No filters, default Warn: nothing is "included".
        assert!(!ctx.filter_check("foo"));
        ctx.level_set(ClgLevel::Info);
        // No filters, default Info+: everything matches.
        assert!(ctx.filter_check("foo"));

        let mut ctx = CLogContext::new(false);
        ctx.type_filter_include("render");
        assert_eq!(ctx.default_level, ClgLevel::Info);
        assert!(ctx.filter_check("render.cycles"));
        assert!(!ctx.filter_check("audio"));
        // Exclude wins over include.
        ctx.type_filter_exclude("render.eevee");
        assert!(!ctx.filter_check("render.eevee"));
        assert!(ctx.filter_check("render.cycles"));
        // Empty patterns are ignored.
        ctx.type_filter_include("");
        assert_eq!(ctx.filters[1].len(), 1);
    }

    #[test]
    fn registration_levels() {
        let mut ctx = CLogContext::new(false);
        ctx.type_filter_include("render");
        let included = ctx.type_register("render.cycles");
        let excluded = ctx.type_register("audio");
        assert_eq!(ctx.types[included].level, ClgLevel::Info);
        // Filtered out: default (Info) capped at Warn.
        assert_eq!(ctx.types[excluded].level, ClgLevel::Warn);
        assert_eq!(ctx.type_find_by_name("audio"), Some(excluded));
        assert_eq!(ctx.type_find_by_name("missing"), None);

        // level_set overrides every category and the default.
        ctx.level_set(ClgLevel::Debug);
        assert!(ctx.types.iter().all(|ty| ty.level == ClgLevel::Debug));
        assert_eq!(ctx.default_level, ClgLevel::Debug);
    }

    #[test]
    fn timestamp_and_memory_formats() {
        assert_eq!(format_timestamp(0), "00:00.000  ");
        assert_eq!(format_timestamp(61_234), "01:01.234  ");
        assert_eq!(format_timestamp(3_723_004), "01:02:03.004  ");
        assert_eq!(format_memory(5 * 1024 * 1024), "5M     ");
        assert_eq!(format_memory(12345 * 1024 * 1024), "12345M  ");
        assert_eq!(format_memory(0), "0M     ");
    }

    #[test]
    fn basic_message_format() {
        let mut ctx = CLogContext::new(false);
        let actions = ctx.log_str(
            "test",
            ClgLevel::Info,
            "src/main.cc:42",
            "main",
            "hello",
            inputs(),
        );
        // Category padded to 16 + 1, "| ", no level label at Info,
        // source on its own indented line.
        let indent = format!("{}| ", " ".repeat(17));
        assert_eq!(
            write_text(&actions),
            format!("test{}| hello\n{indent}src/main.cc:42 main\n", " ".repeat(13))
        );
        ctx.output_use_source_set(false);
        let actions = ctx.log_str("test", ClgLevel::Warn, "f:1", "g", "careful", inputs());
        assert_eq!(
            write_text(&actions),
            format!("test{}| WARNING careful\n", " ".repeat(13))
        );
    }

    #[test]
    fn message_with_timestamp_memory_and_basename() {
        let mut ctx = CLogContext::new(false);
        ctx.output_use_timestamp_set(true, 1000);
        ctx.output_use_memory_set(true);
        ctx.output_use_basename_set(true);
        let actions = ctx.log_str(
            "render.cycles",
            ClgLevel::Error,
            "source/blender/render.cc:7",
            "render",
            "failed",
            FormatInputs {
                now_tick_ms: 1000 + 61_234,
                memory_in_use_bytes: 42 * 1024 * 1024,
            },
        );
        let text = write_text(&actions);
        assert!(text.starts_with("01:01.234  42M    render.cycles    | ERROR failed\n"));
        assert!(text.contains("render.cc:7 render\n"));
        assert!(!text.contains("source/blender"));
    }

    #[test]
    fn colored_message_format() {
        let ctx = CLogContext::new(true);
        assert!(ctx.use_color);
        let actions = ctx.log_str("test", ClgLevel::Error, "f:1", "g", "bad", inputs());
        let text = write_text(&actions);
        assert!(text.contains("\u{1b}[1;31mERROR\u{1b}[0m bad"));
        assert!(text.contains("\u{1b}[2;37mf:1 g\u{1b}[0m"));
    }

    #[test]
    fn multiline_message_indent() {
        let mut ctx = CLogContext::new(false);
        ctx.output_use_source_set(false);
        let actions = ctx.log_str("test", ClgLevel::Info, "f:1", "g", "one\ntwo", inputs());
        let indent = format!("{}| ", " ".repeat(17));
        assert_eq!(
            write_text(&actions),
            format!("test{}| one\n{indent}two\n", " ".repeat(13))
        );
    }

    #[test]
    fn error_and_fatal_actions() {
        let mut ctx = CLogContext::new(false);
        ctx.error_fn_set(Some(Callback { name: "on_error" }));
        ctx.fatal_fn_set(Some(Callback { name: "on_fatal" }));
        ctx.backtrace_fn_set(Some(Callback { name: "on_backtrace" }));

        // Formatted entry point takes the error action; string one
        // does not. Both take the backtrace action.
        let formatted = ctx.log_formatted("t", ClgLevel::Error, "f:1", "g", "e", inputs());
        assert!(formatted.iter().any(|a| matches!(
            a,
            LogAction::InvokeCallback { kind: CallbackKind::Error, .. }
        )));
        let plain = ctx.log_str("t", ClgLevel::Error, "f:1", "g", "e", inputs());
        assert!(!plain.iter().any(|a| matches!(
            a,
            LogAction::InvokeCallback { kind: CallbackKind::Error, .. }
        )));
        assert!(plain.iter().any(|a| matches!(
            a,
            LogAction::InvokeCallback { kind: CallbackKind::Backtrace, .. }
        )));

        // Fatal: write, backtrace, fatal callback, flush, abort.
        let fatal = ctx.log_str("t", ClgLevel::Fatal, "f:1", "g", "boom", inputs());
        assert!(matches!(fatal[0], LogAction::Write { .. }));
        assert_eq!(fatal[fatal.len() - 2], LogAction::Flush { fd: 1 });
        assert_eq!(fatal[fatal.len() - 1], LogAction::Abort);
        assert!(fatal.iter().any(|a| matches!(
            a,
            LogAction::InvokeCallback { kind: CallbackKind::Fatal, name: "on_fatal", .. }
        )));

        // Raw: a bare write, nothing else.
        assert_eq!(
            ctx.log_raw("raw text"),
            vec![LogAction::Write {
                fd: 1,
                bytes: b"raw text".to_vec()
            }]
        );
    }

    #[test]
    fn windows_output_color() {
        let mut ctx = CLogContext::new(false);
        let actions = ctx.output_set(
            1,
            true,
            OutputPlatform::Windows {
                windows10_or_greater: true,
                previous_console_mode: 0x0007,
                set_console_mode_succeeds: true,
            },
        );
        assert!(ctx.use_color);
        assert_eq!(
            actions,
            vec![LogAction::EnableVirtualTerminal {
                previous_mode: 0x0007,
                new_mode: 0x0007 | ENABLE_VIRTUAL_TERMINAL_PROCESSING,
            }]
        );
        assert_eq!(
            ctx.free(),
            vec![LogAction::RestoreConsoleMode { mode: 0x0007 }]
        );

        let mut ctx = CLogContext::new(false);
        ctx.output_set(
            1,
            true,
            OutputPlatform::Windows {
                windows10_or_greater: false,
                previous_console_mode: 0,
                set_console_mode_succeeds: true,
            },
        );
        assert!(!ctx.use_color);
    }

    #[test]
    fn global_lifecycle_and_refs() {
        let mut global = ClgGlobal::new();
        let render = global.logref_register("render.cycles");
        let audio = global.logref_register("audio");
        let render_dup = global.logref_register("render.cycles");
        assert_eq!(global.logref_list_all(), vec!["audio", "render.cycles"]);

        // Use before init: diagnostic + abort actions.
        let err = global.logref_init(render).unwrap_err();
        assert!(matches!(err[0], LogAction::WriteStderr { .. }));
        assert_eq!(err[1], LogAction::Abort);

        global.init(false);
        global.type_filter_include("render");
        assert_eq!(global.check(render, ClgLevel::Info), Ok(true));
        assert_eq!(global.check(audio, ClgLevel::Info), Ok(false));
        assert_eq!(global.check(audio, ClgLevel::Warn), Ok(true));
        // Duplicate references resolve to the same category.
        assert_eq!(
            global.logref_init(render),
            global.logref_init(render_dup)
        );
        assert_eq!(global.color_support_get(render), Ok(false));

        // Filtered messages produce no actions.
        let actions = global
            .log_str_at_level(audio, ClgLevel::Info, "f:1", "g", "hidden", inputs())
            .unwrap();
        assert!(actions.is_empty());
        let actions = global
            .log_str_at_level(render, ClgLevel::Info, "f:1", "g", "shown", inputs())
            .unwrap();
        assert!(write_text(&actions).contains("shown"));

        // Quiet survives exit; references are cleared.
        global.quiet_set(true);
        global.exit();
        assert!(global.quiet_get());
        assert!(global.refs.iter().all(|r| r.type_index.is_none()));
        assert!(global.ctx.is_none());
    }

    #[test]
    fn nocheck_and_quiet() {
        let mut global = ClgGlobal::new();
        global.init(false);
        let reference = global.logref_register("blendfile");
        // Default level Warn, not quiet: nocheck Info still emits.
        assert_eq!(global.check_nocheck(reference, ClgLevel::Info), Ok(true));
        global.quiet_set(true);
        assert_eq!(global.check_nocheck(reference, ClgLevel::Info), Ok(false));
        // Explicitly enabled level is not silenced by quiet.
        global.level_set(ClgLevel::Info);
        assert_eq!(global.check_nocheck(reference, ClgLevel::Info), Ok(true));
    }

    #[test]
    fn identifier_truncation_at_registration() {
        let mut ctx = CLogContext::new(false);
        let long = "a".repeat(100);
        let index = ctx.type_register(&long);
        assert_eq!(ctx.types[index].identifier.len(), 63);
        assert_eq!(ctx.type_find_by_name(&long), Some(index));
    }
}
