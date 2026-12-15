//! Rust port of upstream Blender file `source/creator/creator_signals.cc`
//! (self-contained stand-ins; no module wiring).
//!
//! Everything here is compiled out for the Python-module build. The
//! unit installs three kinds of handlers and implements what they do:
//!
//! * crash handling (`SIGSEGV` on POSIX, an unhandled-exception filter
//!   on Windows) that writes a crash log — header, report list,
//!   backtrace, Python backtrace — exactly once even if several
//!   threads crash together, optionally shows a dialog on Windows,
//!   purges the session temp directory and re-raises so the process
//!   really dies with the original signal;
//! * an abort handler that only purges the temp directory;
//! * a background-mode `SIGINT` handler where the first Ctrl-C asks
//!   the render loop to break and the second kills the process;
//! * floating-point exception trapping for debugging (`SIGFPE` plus
//!   the per-platform mask unmasking).
//!
//! Signal registration and process termination are recorded as
//! [`SignalAction`]s; the decision logic (which handlers a given
//! configuration installs, the once-only crash guard, crash-log
//! assembly and destination fallback, the two-stage Ctrl-C) is real.

pub const ORIGINAL_PATH: &str = "source/creator/creator_signals.cc";
pub const ORIGINAL_LINES: u32 = 294;
pub const STATUS: &str = "written-partial: OS signal registration, backtrace capture, Windows exception dialog and process termination recorded as actions; crash-log file writing modelled as assembled text";

// ---------------------------------------------------------------------
// Signals and platform
// ---------------------------------------------------------------------

/// Signals this unit deals with, by POSIX number (the values the
/// original compares against and re-raises).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Signal {
    SigInt = 2,
    SigAbrt = 6,
    SigFpe = 8,
    SigSegv = 11,
}

impl Signal {
    pub fn number(self) -> i32 {
        self as i32
    }
}

/// Platform families the `#ifdef`s distinguish.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Linux,
    Windows,
    /// macOS on x86 (`OSX_SSE_FPE`): SSE floating-point exceptions.
    MacOsX86,
    /// macOS on ARM and other POSIX: no FPE trapping available.
    OtherPosix,
}

impl Platform {
    pub fn is_windows(self) -> bool {
        matches!(self, Platform::Windows)
    }

    /// Whether `sig_handle_fpe` exists at all on this platform
    /// (`__linux__ || _WIN32 || OSX_SSE_FPE`).
    pub fn has_fpe_handler(self) -> bool {
        matches!(self, Platform::Linux | Platform::Windows | Platform::MacOsX86)
    }
}

/// The application-state switches that gate handler installation
/// (written by `--disable-crash-handler` and friends).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignalConfig {
    pub use_crash_handler: bool,
    pub use_console_crash_handler: bool,
    pub use_abort_handler: bool,
}

impl Default for SignalConfig {
    /// Start-up defaults from `creator.cc`.
    fn default() -> Self {
        SignalConfig {
            use_crash_handler: true,
            use_console_crash_handler: false,
            use_abort_handler: true,
        }
    }
}

/// An OS operation a setup or handler function performs, recorded
/// instead of executed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignalAction {
    /// `signal(signum, handler)`.
    InstallHandler { signal: Signal, handler: &'static str },
    /// `SetUnhandledExceptionFilter(windows_exception_handler)`.
    InstallWindowsExceptionFilter,
    /// `SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOALIGNMENTFAULTEXCEPT
    /// | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX)`: keep Windows
    /// error dialogs from hanging the application.
    SetWindowsErrorModeNoDialogs,
    /// Linux/glibc `feenableexcept(FE_DIVBYZERO | FE_INVALID | FE_OVERFLOW)`.
    EnableFeExceptions,
    /// macOS x86: unmask overflow/invalid/divide-by-zero in the SSE
    /// exception mask.
    UnmaskSseFpExceptions,
    /// Windows/MSVC `_controlfp_s`: enable all FP exceptions, then hide
    /// denormal, underflow and inexact.
    SetWindowsFpControl,
    /// Delete the session temporary directory contents.
    PurgeTempDir,
    /// Restore the default disposition and re-raise the signal
    /// (`kill(getpid(), signum)` / `TerminateProcess` on Windows).
    RestoreDefaultAndReraise { signal: Signal },
    /// Print a line to stdout.
    PrintStdout(String),
    /// Print a line to stderr.
    PrintStderr(String),
    /// `exit(code)` from inside a handler.
    Exit(i32),
    /// Show the Windows crash dialog (foreground, non-console only).
    ShowWindowsCrashDialog { crashlog_path: String, version: String },
}

// ---------------------------------------------------------------------
// Handler installation (main_signal_setup*)
// ---------------------------------------------------------------------

/// `main_signal_setup`: crash handler if enabled (exception filter on
/// Windows, `SIGSEGV` handler elsewhere), Windows error-mode
/// suppression unconditionally on Windows, abort handler if enabled.
pub fn main_signal_setup(config: &SignalConfig, platform: Platform) -> Vec<SignalAction> {
    let mut actions = Vec::new();
    if config.use_crash_handler {
        if platform.is_windows() {
            actions.push(SignalAction::InstallWindowsExceptionFilter);
        } else {
            actions.push(SignalAction::InstallHandler {
                signal: Signal::SigSegv,
                handler: "sig_handle_crash_fn",
            });
        }
    }
    if platform.is_windows() {
        actions.push(SignalAction::SetWindowsErrorModeNoDialogs);
    }
    if config.use_abort_handler {
        actions.push(SignalAction::InstallHandler {
            signal: Signal::SigAbrt,
            handler: "sig_handle_abort",
        });
    }
    actions
}

/// `main_signal_setup_background`: Ctrl-C handling for background mode
/// (asserts background mode in the original; the caller guarantees it).
pub fn main_signal_setup_background() -> Vec<SignalAction> {
    vec![SignalAction::InstallHandler {
        signal: Signal::SigInt,
        handler: "sig_handle_blender_esc",
    }]
}

/// `main_signal_setup_fpe`: trap floating-point errors where the
/// platform supports it. The handler only prints a line — its real
/// purpose is a breakpoint location in debug sessions — so the mask
/// unmasking is what makes the trap fire.
pub fn main_signal_setup_fpe(platform: Platform, have_feenableexcept: bool) -> Vec<SignalAction> {
    if !platform.has_fpe_handler() {
        return Vec::new();
    }
    let mut actions = vec![SignalAction::InstallHandler {
        signal: Signal::SigFpe,
        handler: "sig_handle_fpe",
    }];
    match platform {
        Platform::Linux if have_feenableexcept => {
            actions.push(SignalAction::EnableFeExceptions)
        }
        Platform::MacOsX86 => actions.push(SignalAction::UnmaskSseFpExceptions),
        Platform::Windows => actions.push(SignalAction::SetWindowsFpControl),
        _ => {}
    }
    actions
}

// ---------------------------------------------------------------------
// Individual handlers
// ---------------------------------------------------------------------

/// `sig_handle_fpe`: note the trap on stderr and return (execution
/// continues; a debugger breakpoint is the intended use).
pub fn sig_handle_fpe() -> Vec<SignalAction> {
    vec![SignalAction::PrintStderr("debug: SIGFPE trapped\n".into())]
}

/// State for the background Ctrl-C handler: how many SIGINTs seen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlenderEscState {
    pub sigint_count: u32,
    /// Mirrors `G.is_break`: set on every invocation so the render
    /// loop notices, whatever the signal was.
    pub is_break: bool,
}

/// `sig_handle_blender_esc`: always set the break flag; on `SIGINT`
/// the first press prints how to really kill Blender, the second
/// prints and exits with code 2. Other signals only set the flag.
pub fn sig_handle_blender_esc(state: &mut BlenderEscState, signal_number: i32) -> Vec<SignalAction> {
    state.is_break = true;
    if signal_number != Signal::SigInt.number() {
        return Vec::new();
    }
    if state.sigint_count > 0 {
        return vec![
            SignalAction::PrintStdout("\nBlender killed\n".into()),
            SignalAction::Exit(2),
        ];
    }
    state.sigint_count += 1;
    vec![SignalAction::PrintStdout(
        "\nSent an internal break event. Press ^C again to kill Blender\n".into(),
    )]
}

/// `sig_handle_abort`: purge the temp directory, nothing else (the
/// abort then proceeds with its default outcome).
pub fn sig_handle_abort() -> Vec<SignalAction> {
    vec![SignalAction::PurgeTempDir]
}

/// `sig_cleanup_and_terminate`: purge, restore the default handler
/// and re-raise so the process dies by the original signal.
pub fn sig_cleanup_and_terminate(signal: Signal) -> Vec<SignalAction> {
    vec![
        SignalAction::PurgeTempDir,
        SignalAction::RestoreDefaultAndReraise { signal },
    ]
}

// ---------------------------------------------------------------------
// Crash log generation
// ---------------------------------------------------------------------

/// Build identity used in the crash-log header; `None` fields model a
/// build without build-info (`Unknown revision` header).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CrashBuildInfo {
    pub version: String,
    pub commit_date: Option<String>,
    pub commit_time: Option<String>,
    pub hash: Option<String>,
}

impl CrashBuildInfo {
    /// The `# Blender x.y.z, ...` first line of the crash log.
    pub fn header_line(&self) -> String {
        match (&self.commit_date, &self.commit_time, &self.hash) {
            (Some(date), Some(time), Some(hash)) => format!(
                "# {}, Commit date: {} {}, Hash {}\n",
                self.version, date, time, hash
            ),
            _ => format!("# {}, Unknown revision\n", self.version),
        }
    }

    /// Version string for the Windows crash dialog.
    pub fn dialog_version(&self, fallback_hash: &str) -> String {
        match (&self.commit_date, &self.commit_time, &self.hash) {
            (Some(date), Some(time), Some(hash)) => {
                format!("{}, Commit date: {} {}, hash: `{}`", self.version, date, time, hash)
            }
            _ => format!("{}, hash: `{}`", self.version, fallback_hash),
        }
    }
}

/// Where crash-log text goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CrashLogSink {
    File(String),
    /// Console handler requested, or the file could not be opened.
    Stderr,
}

/// Inputs gathered before writing a crash log. The report list,
/// backtrace and Python backtrace are pre-rendered text stand-ins;
/// `reports: None` models there being no window manager (the handler
/// may run after WM/Main exit and must null-check).
#[derive(Clone, Debug)]
pub struct CrashLogInput {
    pub filepath: String,
    pub use_console_crash_handler: bool,
    /// `Some(error)` when opening the file failed with that message.
    pub file_open_error: Option<String>,
    pub build: CrashBuildInfo,
    pub reports: Option<String>,
    pub backtrace: String,
    /// Python backtrace text; empty when Python is not active or not
    /// built in.
    pub python_backtrace: String,
}

/// Result of `crashlog_file_generate`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrashLogOutput {
    pub sink: CrashLogSink,
    pub text: String,
    /// Console messages printed along the way (`Writing: ...` unless
    /// the console handler is in use, plus the fallback warning).
    pub messages: Vec<SignalAction>,
}

/// `crashlog_file_generate`: announce the path (unless reporting to
/// the console), pick file vs stderr with fallback on open failure,
/// then assemble header + reports + backtrace + Python backtrace.
pub fn crashlog_file_generate(input: &CrashLogInput) -> CrashLogOutput {
    let mut messages = Vec::new();
    if !input.use_console_crash_handler {
        messages.push(SignalAction::PrintStdout(format!("Writing: {}\n", input.filepath)));
    }
    let sink = if input.use_console_crash_handler {
        CrashLogSink::Stderr
    } else if let Some(error) = &input.file_open_error {
        messages.push(SignalAction::PrintStderr(format!(
            "Unable to save '{}': {} , falling back to console\n",
            input.filepath, error
        )));
        CrashLogSink::Stderr
    } else {
        CrashLogSink::File(input.filepath.clone())
    };
    let mut text = input.build.header_line();
    if let Some(reports) = &input.reports {
        text.push_str(reports);
    }
    text.push_str("\n# backtrace\n");
    text.push_str(&input.backtrace);
    text.push_str(&input.python_backtrace);
    CrashLogOutput { sink, text, messages }
}

// ---------------------------------------------------------------------
// Crash entry points (once-only)
// ---------------------------------------------------------------------

/// The `std::call_once` guard: the crash body runs at most once even
/// if several threads crash simultaneously; later entries do nothing
/// (on POSIX the first entry re-raises and ends the process anyway).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CrashOnce {
    pub fired: bool,
}

impl CrashOnce {
    /// Claim the single crash-handling run.
    pub fn claim(&mut self) -> bool {
        if self.fired {
            false
        } else {
            self.fired = true;
            true
        }
    }
}

/// POSIX `sig_handle_crash_fn`: once only — write the crash log to
/// the globals crash path, then clean up and re-raise the signal.
/// Returns the log output (if this call won the once-guard) and the
/// terminating actions.
pub fn sig_handle_crash_fn(
    once: &mut CrashOnce,
    signal: Signal,
    log_input: &CrashLogInput,
) -> (Option<CrashLogOutput>, Vec<SignalAction>) {
    if !once.claim() {
        return (None, Vec::new());
    }
    let log = crashlog_file_generate(log_input);
    (Some(log), sig_cleanup_and_terminate(signal))
}

/// What the Windows unhandled-exception filter decided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowsExceptionOutcome {
    /// Stack overflow: the stack cannot be walked, so only the fault
    /// address/module are printed, then cleanup + terminate as SIGSEGV.
    StackOverflow { messages: Vec<SignalAction>, actions: Vec<SignalAction> },
    /// Ordinary crash handled (once): exception message printed, log
    /// written, dialog shown unless background/console, then cleanup.
    /// Note the original only terminates inside the dialog branch;
    /// in background/console mode it returns `EXCEPTION_EXECUTE_HANDLER`
    /// after logging, which this records faithfully.
    Handled {
        log: CrashLogOutput,
        actions: Vec<SignalAction>,
    },
    /// The once-guard was already claimed by another thread.
    AlreadyHandled,
    /// `EXCEPTION_EXECUTE_HANDLER` is returned in all paths.
    ExecuteHandler,
}

/// Inputs for the Windows exception filter.
#[derive(Clone, Debug)]
pub struct WindowsExceptionInput {
    pub is_stack_overflow: bool,
    pub fault_address: usize,
    pub module_name: Option<String>,
    pub background: bool,
    pub use_console_crash_handler: bool,
    pub crashlog_path: String,
    pub log_input: CrashLogInput,
    /// Hash fallback for the dialog when build-info is absent.
    pub fallback_hash: String,
}

/// `windows_exception_handler`.
pub fn windows_exception_handler(
    once: &mut CrashOnce,
    input: &WindowsExceptionInput,
) -> WindowsExceptionOutcome {
    if input.is_stack_overflow {
        let mut messages = vec![
            SignalAction::PrintStderr("Error   : EXCEPTION_STACK_OVERFLOW\n".into()),
            SignalAction::PrintStderr(format!("Address : {:#x}\n", input.fault_address)),
        ];
        if let Some(module) = &input.module_name {
            messages.push(SignalAction::PrintStderr(format!("Module  : {module}\n")));
        }
        return WindowsExceptionOutcome::StackOverflow {
            messages,
            actions: sig_cleanup_and_terminate(Signal::SigSegv),
        };
    }
    if !once.claim() {
        return WindowsExceptionOutcome::AlreadyHandled;
    }
    let log = crashlog_file_generate(&input.log_input);
    let mut actions = Vec::new();
    // The dialog (and the terminate after it) is skipped in background
    // mode or with the console handler, to avoid blocking automation.
    if !input.background && !input.use_console_crash_handler {
        actions.push(SignalAction::ShowWindowsCrashDialog {
            crashlog_path: input.crashlog_path.clone(),
            version: input.log_input.build.dialog_version(&input.fallback_hash),
        });
        actions.extend(sig_cleanup_and_terminate(Signal::SigSegv));
    }
    WindowsExceptionOutcome::Handled { log, actions }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log_input() -> CrashLogInput {
        CrashLogInput {
            filepath: "/tmp/blender.crash.txt".into(),
            use_console_crash_handler: false,
            file_open_error: None,
            build: CrashBuildInfo {
                version: "Blender 5.0.0".into(),
                commit_date: Some("2026-12-15".into()),
                commit_time: Some("18:21".into()),
                hash: Some("7d892b4e".into()),
            },
            reports: Some("report line\n".into()),
            backtrace: "frame0\n".into(),
            python_backtrace: String::new(),
        }
    }

    #[test]
    fn setup_installs_handlers_per_config_and_platform() {
        let config = SignalConfig::default();
        let linux = main_signal_setup(&config, Platform::Linux);
        assert!(linux.contains(&SignalAction::InstallHandler {
            signal: Signal::SigSegv,
            handler: "sig_handle_crash_fn",
        }));
        assert!(linux.contains(&SignalAction::InstallHandler {
            signal: Signal::SigAbrt,
            handler: "sig_handle_abort",
        }));
        let windows = main_signal_setup(&config, Platform::Windows);
        assert!(windows.contains(&SignalAction::InstallWindowsExceptionFilter));
        assert!(windows.contains(&SignalAction::SetWindowsErrorModeNoDialogs));
        let disabled = SignalConfig { use_crash_handler: false, use_abort_handler: false, ..config };
        assert_eq!(main_signal_setup(&disabled, Platform::Linux), Vec::new());
        // Error-mode suppression happens even with handlers disabled.
        assert_eq!(
            main_signal_setup(&disabled, Platform::Windows),
            vec![SignalAction::SetWindowsErrorModeNoDialogs]
        );
    }

    #[test]
    fn fpe_setup_is_platform_specific() {
        assert!(main_signal_setup_fpe(Platform::OtherPosix, true).is_empty());
        let linux = main_signal_setup_fpe(Platform::Linux, true);
        assert!(linux.contains(&SignalAction::EnableFeExceptions));
        assert_eq!(main_signal_setup_fpe(Platform::Linux, false).len(), 1);
        assert!(main_signal_setup_fpe(Platform::MacOsX86, false)
            .contains(&SignalAction::UnmaskSseFpExceptions));
        assert!(main_signal_setup_fpe(Platform::Windows, false)
            .contains(&SignalAction::SetWindowsFpControl));
    }

    #[test]
    fn ctrl_c_breaks_first_then_kills() {
        let mut state = BlenderEscState::default();
        let first = sig_handle_blender_esc(&mut state, 2);
        assert!(state.is_break);
        assert!(matches!(&first[0], SignalAction::PrintStdout(s) if s.contains("Press ^C again")));
        let second = sig_handle_blender_esc(&mut state, 2);
        assert_eq!(second.last(), Some(&SignalAction::Exit(2)));
        // A different signal only sets the break flag.
        let mut other = BlenderEscState::default();
        assert!(sig_handle_blender_esc(&mut other, 15).is_empty());
        assert!(other.is_break);
    }

    #[test]
    fn crash_log_header_and_fallbacks() {
        let out = crashlog_file_generate(&log_input());
        assert_eq!(out.sink, CrashLogSink::File("/tmp/blender.crash.txt".into()));
        assert!(out.text.starts_with("# Blender 5.0.0, Commit date: 2026-12-15 18:21, Hash 7d892b4e\n"));
        assert!(out.text.contains("\n# backtrace\nframe0\n"));

        let mut no_build = log_input();
        no_build.build.commit_date = None;
        assert!(crashlog_file_generate(&no_build).text.contains("Unknown revision"));

        let mut unwritable = log_input();
        unwritable.file_open_error = Some("Permission denied".into());
        let out = crashlog_file_generate(&unwritable);
        assert_eq!(out.sink, CrashLogSink::Stderr);
        assert!(matches!(&out.messages[1], SignalAction::PrintStderr(s) if s.contains("falling back")));

        let mut console = log_input();
        console.use_console_crash_handler = true;
        let out = crashlog_file_generate(&console);
        assert_eq!(out.sink, CrashLogSink::Stderr);
        assert!(out.messages.is_empty());
    }

    #[test]
    fn crash_body_runs_once_then_reraises() {
        let mut once = CrashOnce::default();
        let (log, actions) = sig_handle_crash_fn(&mut once, Signal::SigSegv, &log_input());
        assert!(log.is_some());
        assert_eq!(
            actions,
            vec![
                SignalAction::PurgeTempDir,
                SignalAction::RestoreDefaultAndReraise { signal: Signal::SigSegv },
            ]
        );
        let (log2, actions2) = sig_handle_crash_fn(&mut once, Signal::SigSegv, &log_input());
        assert!(log2.is_none() && actions2.is_empty());
    }

    #[test]
    fn windows_dialog_skipped_in_background() {
        let base = WindowsExceptionInput {
            is_stack_overflow: false,
            fault_address: 0x1234,
            module_name: None,
            background: true,
            use_console_crash_handler: false,
            crashlog_path: "C:\\tmp\\blender.crash.txt".into(),
            log_input: log_input(),
            fallback_hash: "unknown".into(),
        };
        let mut once = CrashOnce::default();
        match windows_exception_handler(&mut once, &base) {
            WindowsExceptionOutcome::Handled { actions, .. } => assert!(actions.is_empty()),
            other => panic!("unexpected {other:?}"),
        }
        let foreground = WindowsExceptionInput { background: false, ..base.clone() };
        let mut once = CrashOnce::default();
        match windows_exception_handler(&mut once, &foreground) {
            WindowsExceptionOutcome::Handled { actions, .. } => {
                assert!(matches!(actions[0], SignalAction::ShowWindowsCrashDialog { .. }));
                assert!(actions.contains(&SignalAction::RestoreDefaultAndReraise {
                    signal: Signal::SigSegv
                }));
            }
            other => panic!("unexpected {other:?}"),
        }
        let overflow = WindowsExceptionInput {
            is_stack_overflow: true,
            module_name: Some("blender.exe".into()),
            ..base
        };
        let mut once = CrashOnce::default();
        match windows_exception_handler(&mut once, &overflow) {
            WindowsExceptionOutcome::StackOverflow { messages, .. } => {
                assert_eq!(messages.len(), 3);
            }
            other => panic!("unexpected {other:?}"),
        }
    }
}
