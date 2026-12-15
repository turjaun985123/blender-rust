//! Rust port of upstream Blender file `source/creator/creator.cc`
//! (self-contained stand-ins; no module wiring).
//!
//! This is Blender's `main()`: a long, order-sensitive start-up
//! sequence — guarded-allocator switch, build-info timestamp
//! formatting, logging, context creation, type-system registration,
//! argument passes interleaved with sub-system initialisation (the
//! environment pass must run before app-dir init, background mode must
//! be known before signal setup and window-manager init, and so on),
//! then either the deferred/background exit path or the GUI main loop.
//! It also owns the `app_state` global, the early-exit cleanup
//! callback, the memory-error and fatal-log callbacks, the
//! `LD_PRELOAD` restore, the optional GMP/TBB allocator glue and the
//! Python-module (`bpy`) entry/exit pair.
//!
//! Sub-system calls are recorded as ordered [`StartupAction`]s; the
//! sequencing decisions — which steps run under which build/runtime
//! configuration, the pre-scan for debug flags, macOS `-psn_` Finder
//! argument handling, commit date/time formatting from the timestamp,
//! early-exit cleanup contents, and the final background-vs-GUI branch
//! with its exit-code rules — are implemented for real.

pub const ORIGINAL_PATH: &str = "source/creator/creator.cc";
pub const ORIGINAL_LINES: u32 = 680;
pub const STATUS: &str = "written-partial: sub-system initialisation, window-manager loop and allocator/GMP internals recorded as ordered actions; sequencing and decision logic implemented";

// ---------------------------------------------------------------------
// Application state (defined here, declared in creator_intern.h)
// ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignalState {
    pub use_crash_handler: bool,
    pub use_console_crash_handler: bool,
    pub use_abort_handler: bool,
}

/// The `app_state` global as initialised in this file; argument
/// handlers mutate it, signal setup and the exit path read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplicationState {
    pub signal: SignalState,
    pub exit_code_on_error_python: u8,
    /// Name of the deferred argument handler, if one was registered.
    pub main_arg_deferred: Option<&'static str>,
}

impl ApplicationState {
    pub fn startup_defaults() -> ApplicationState {
        ApplicationState {
            signal: SignalState {
                use_crash_handler: true,
                use_console_crash_handler: false,
                use_abort_handler: true,
            },
            exit_code_on_error_python: 0,
            main_arg_deferred: None,
        }
    }
}

impl Default for ApplicationState {
    fn default() -> Self {
        ApplicationState::startup_defaults()
    }
}

// ---------------------------------------------------------------------
// Build / runtime configuration
// ---------------------------------------------------------------------

/// Compile-time switches the sequence branches on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildConfig {
    pub python_module: bool,
    pub headless: bool,
    pub with_python: bool,
    pub with_buildinfo: bool,
    pub with_cycles: bool,
    pub with_freestyle: bool,
    pub with_binreloc: bool,
    pub with_libmv: bool,
    pub with_opengl_backend: bool,
    pub subprocess_support: bool,
    /// TBB malloc proxy + MSVC + release + GMP: install the GMP
    /// allocator forwarding to TBB's scalable allocator.
    pub gmp_tbb_allocator: bool,
    pub windows: bool,
    pub macos: bool,
    pub freebsd: bool,
    /// `NDEBUG` undefined: unbuffered stdout for debugging.
    pub debug_build: bool,
}

impl BuildConfig {
    /// Win32 Unicode argument conversion is used on Windows except in
    /// the Python-module build (module loading controls argv there).
    pub fn use_win32_unicode_args(&self) -> bool {
        self.windows && !self.python_module
    }

    /// Background mode is forced for the Python module and headless
    /// builds, with the audio device forced to `None`.
    pub fn forces_background(&self) -> bool {
        self.python_module || self.headless
    }
}

// ---------------------------------------------------------------------
// Recorded start-up actions
// ---------------------------------------------------------------------

/// One step of the start-up (or shutdown) sequence, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartupAction {
    RegisterAtExit,
    UnbufferStdout,
    RestoreLdPreload(String),
    SetEnvIfNew { key: &'static str, value: &'static str },
    ConvertWin32UnicodeArgs,
    RunCompilationSubprocess(String),
    SwitchToGuardedAllocator,
    InitMemleakDetection,
    FormatBuildCommitDateTime { date: String, time: String },
    InitLogging,
    CreateContext,
    InitBinreloc,
    InitLibmvLogging,
    InitGmpAllocator,
    SetMemoryErrorCallback,
    /// macOS Finder launch: drop the `-psn_...` argument, optionally
    /// replacing it with the first file to open.
    HandleMacOsPsnArg { first_file: Option<String> },
    FreeBsdClearFpMask,
    InitProgramPath,
    InitThreadApi,
    InitGlobals,
    InitCppTypes,
    RegisterMultiFunctions,
    InitCompositor,
    InitIdTypes,
    InitIdPropertyTypes,
    InitModifiers,
    InitSequencerModifiers,
    InitShaderFx,
    InitVolumes,
    RegisterDepsgraphNodeTypes,
    InitCallbacks,
    CreateArgs,
    SetupArgs,
    ParseArgPass(i32),
    ForceFactoryStartup,
    InitAppDir,
    InitTaskScheduler { flush_denormals_to_zero: bool },
    InitFftwThreading,
    SetupSignals,
    InitCyclesLogging,
    EnsureMaxOpenFiles,
    InitImageBuffer,
    InitMovie,
    InitRna,
    InitRenderTextureRng,
    InitRenderEngines,
    InitNodeSystem,
    InitBrushSystem,
    InitParticleRng,
    ForceBackgroundMode,
    ForceAudioDeviceNone,
    SetupBackgroundSignals,
    RegisterBuiltinFont,
    InitSoundOnce,
    InitMaterials,
    InitWindowManager,
    WarnNoPython,
    InitFreestyle,
    /// Final argument pass with the load-file fallback handler.
    ParseFinalArgPass,
    RunAtExitCleanup,
    UnregisterAtExit,
    HandleDeferredArg(&'static str),
    FreeDeferredArg,
    /// `WM_exit` in background mode with this exit code (never returns).
    ExitBackground(i32),
    InitSplashOnStartup,
    /// `WM_main` GUI event loop (never returns).
    RunMainLoop,
    /// Python-module build: `main` returns 0 to the importer.
    ReturnToPythonModule,
}

// ---------------------------------------------------------------------
// Small decision helpers from the original
// ---------------------------------------------------------------------

/// Pre-scan of argv for the guarded-allocator switch: `-d`, `--debug`,
/// `--debug-memory` or `--debug-all` anywhere before a `--`, `-c` or
/// `--command` terminator switches from the lock-free to the fully
/// guarded allocator, and this must happen before any allocation.
pub fn wants_guarded_allocator(argv: &[String]) -> bool {
    for arg in argv {
        match arg.as_str() {
            "-d" | "--debug" | "--debug-memory" | "--debug-all" => return true,
            "--" | "-c" | "--command" => return false,
            _ => {}
        }
    }
    false
}

/// The OpenGL shader-compilation subprocess entry: argv[0] is the
/// literal `--compilation-subprocess` and argv[1] is its argument.
pub fn compilation_subprocess_arg(argv: &[String]) -> Option<&str> {
    if argv.first().map(String::as_str) == Some("--compilation-subprocess") {
        argv.get(1).map(String::as_str)
    } else {
        None
    }
}

/// `restore_ld_preload`: if `BLENDER_RESTORE_LD_PRELOAD` is set, its
/// value becomes `LD_PRELOAD` again so child processes do not inherit
/// Blender's modified preload.
pub fn ld_preload_to_restore(restore_value: Option<&str>) -> Option<String> {
    restore_value.map(str::to_string)
}

/// macOS Finder launches pass a single `-psn_<...>` argument; it is
/// dropped and replaced by the first file to open, if any. Returns
/// the effective argv when this case applies.
pub fn macos_psn_argv(argv: &[String], first_file: Option<&str>) -> Option<Vec<String>> {
    if argv.len() == 2 && argv[1].starts_with("-psn_") {
        let mut effective = vec![argv[0].clone()];
        if let Some(file) = first_file {
            effective.push(file.to_string());
        }
        Some(effective)
    } else {
        None
    }
}

/// Format a Unix timestamp as UTC `YYYY-MM-DD` and `HH:MM` (the
/// `gmtime` + `strftime` pair that fills the build-info commit
/// buffers). Out-of-range timestamps yield `date-unknown` for both,
/// matching the original's fallback. Civil-date conversion is the
/// standard days-from-epoch algorithm; no libc involved.
pub fn format_commit_date_time(timestamp: i64) -> (String, String) {
    // gmtime fails for values outside the representable range; the
    // practical bound here is years 1970..=9999.
    const MAX: i64 = 253_402_300_799; // 9999-12-31 23:59:59 UTC
    if !(0..=MAX).contains(&timestamp) {
        return ("date-unknown".into(), "date-unknown".into());
    }
    let days = timestamp.div_euclid(86_400);
    let secs = timestamp.rem_euclid(86_400);
    let (hour, minute) = (secs / 3600, (secs % 3600) / 60);
    // Howard Hinnant's civil-from-days, shifted to the Unix epoch.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (
        format!("{year:04}-{month:02}-{day:02}"),
        format!("{hour:02}:{minute:02}"),
    )
}

/// Early-exit cleanup contents (`callback_main_atexit`): the argument
/// object and (on Win32) the converted argv are always freed when
/// present; the heavier context/globals/app-dir/logging teardown only
/// runs while the early-exit record is still armed, i.e. before
/// regular initialisation completes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AtExitData {
    pub has_args: bool,
    pub has_win32_argv: bool,
    pub early_exit_armed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanupStep {
    DestroyArgs,
    FreeWin32Argv,
    FreeContext,
    FreeDepsgraphNodeTypes,
    ClearGlobals,
    ExitAppDir,
    ExitLogging,
}

pub fn at_exit_cleanup(data: &AtExitData) -> Vec<CleanupStep> {
    let mut steps = Vec::new();
    if data.has_args {
        steps.push(CleanupStep::DestroyArgs);
    }
    if data.has_win32_argv {
        steps.push(CleanupStep::FreeWin32Argv);
    }
    if data.early_exit_armed {
        steps.extend([
            CleanupStep::FreeContext,
            CleanupStep::FreeDepsgraphNodeTypes,
            CleanupStep::ClearGlobals,
            CleanupStep::ExitAppDir,
            CleanupStep::ExitLogging,
        ]);
    }
    steps
}

/// The memory-error callback writes the message to stderr and flushes;
/// the fatal-log callback writes a backtrace to the given stream.
/// Both are recorded, not performed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallbackAction {
    WriteStderr(String),
    FlushStderr,
    WriteBacktrace,
}

pub fn callback_mem_error(message: &str) -> Vec<CallbackAction> {
    vec![CallbackAction::WriteStderr(message.into()), CallbackAction::FlushStderr]
}

pub fn callback_clg_fatal() -> Vec<CallbackAction> {
    vec![CallbackAction::WriteBacktrace]
}

/// GMP allocator glue (TBB malloc proxy builds): allocation requests
/// forward to TBB's scalable allocator because GMP is built with
/// MinGW and TBB cannot hook its allocations automatically. Recorded
/// as the forwarding decision for each entry point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GmpAllocOp {
    Alloc { size: usize },
    Realloc { new_size: usize },
    Free,
}

pub fn gmp_allocator_forward(op: GmpAllocOp) -> &'static str {
    match op {
        GmpAllocOp::Alloc { .. } => "scalable_malloc",
        GmpAllocOp::Realloc { .. } => "scalable_realloc",
        GmpAllocOp::Free => "scalable_free",
    }
}

// ---------------------------------------------------------------------
// The main sequence
// ---------------------------------------------------------------------

/// Runtime inputs the sequence branches on (argument-parse results are
/// supplied by the caller, standing in for the globals they set).
#[derive(Clone, Debug)]
pub struct MainInput {
    pub argv: Vec<String>,
    pub config: BuildConfig,
    /// `BLENDER_RESTORE_LD_PRELOAD` environment value, if set.
    pub restore_ld_preload: Option<String>,
    /// Build commit timestamp, when build-info is compiled in.
    pub build_commit_timestamp: Option<i64>,
    /// macOS first-file-to-open, when the Finder provides one.
    pub macos_first_file: Option<String>,
    /// Background mode after the settings pass (`G.background`).
    pub background: bool,
    /// Break flag after the final pass (`G.is_break`).
    pub is_break: bool,
    pub app_state: ApplicationState,
    /// Exit code recorded by the deferred handler, when one ran.
    pub deferred_exit_code: i32,
}

/// Result of running the start-up sequence model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MainOutcome {
    pub actions: Vec<StartupAction>,
    /// Effective argv after macOS `-psn_` handling.
    pub effective_argv: Vec<String>,
    /// Process exit code when the sequence terminates here
    /// (compilation subprocess, background exit, Python module);
    /// `None` when the GUI main loop takes over.
    pub exit_code: Option<i32>,
}

/// `main()` as an ordered action sequence with its real branching.
///
/// Pass numbers: environment 1, settings 2, GUI settings 3, forced
/// settings 4, final 5 (see creator_intern.h). The GUI pass is skipped
/// in background mode; the forced pass always runs so audio forcing
/// can be overridden after background mode set it.
pub fn run_main(input: &MainInput) -> MainOutcome {
    let cfg = &input.config;
    let mut actions = vec![StartupAction::RegisterAtExit];
    if cfg.debug_build {
        actions.push(StartupAction::UnbufferStdout);
    }
    if let Some(value) = ld_preload_to_restore(input.restore_ld_preload.as_deref()) {
        actions.push(StartupAction::RestoreLdPreload(value));
    }
    // SYCL Level Zero v2 adapter selection for Cycles/oneAPI + OIDN.
    actions.push(StartupAction::SetEnvIfNew { key: "SYCL_UR_USE_LEVEL_ZERO_V2", value: "1" });
    if cfg.use_win32_unicode_args() {
        actions.push(StartupAction::ConvertWin32UnicodeArgs);
    }
    if cfg.with_opengl_backend && cfg.subprocess_support {
        if let Some(arg) = compilation_subprocess_arg(&input.argv) {
            actions.push(StartupAction::RunCompilationSubprocess(arg.to_string()));
            return MainOutcome {
                actions,
                effective_argv: input.argv.clone(),
                exit_code: Some(0),
            };
        }
    }
    if wants_guarded_allocator(&input.argv) {
        actions.push(StartupAction::SwitchToGuardedAllocator);
    }
    actions.push(StartupAction::InitMemleakDetection);
    if cfg.with_buildinfo {
        if let Some(timestamp) = input.build_commit_timestamp {
            let (date, time) = format_commit_date_time(timestamp);
            actions.push(StartupAction::FormatBuildCommitDateTime { date, time });
        }
    }
    actions.extend([
        StartupAction::InitLogging,
        StartupAction::CreateContext,
    ]);
    if cfg.with_binreloc {
        actions.push(StartupAction::InitBinreloc);
    }
    if cfg.with_libmv {
        actions.push(StartupAction::InitLibmvLogging);
    }
    if cfg.gmp_tbb_allocator {
        actions.push(StartupAction::InitGmpAllocator);
    }
    actions.push(StartupAction::SetMemoryErrorCallback);

    let mut effective_argv = input.argv.clone();
    if cfg.macos && !cfg.python_module && !cfg.headless {
        if let Some(argv) = macos_psn_argv(&input.argv, input.macos_first_file.as_deref()) {
            actions.push(StartupAction::HandleMacOsPsnArg {
                first_file: input.macos_first_file.clone(),
            });
            effective_argv = argv;
        }
    }
    if cfg.freebsd {
        actions.push(StartupAction::FreeBsdClearFpMask);
    }
    actions.extend([
        StartupAction::InitProgramPath,
        StartupAction::InitThreadApi,
        StartupAction::InitGlobals,
        StartupAction::InitCppTypes,
        StartupAction::RegisterMultiFunctions,
        StartupAction::InitCompositor,
        StartupAction::InitIdTypes,
        StartupAction::InitIdPropertyTypes,
        StartupAction::InitModifiers,
        StartupAction::InitSequencerModifiers,
        StartupAction::InitShaderFx,
        StartupAction::InitVolumes,
        StartupAction::RegisterDepsgraphNodeTypes,
        StartupAction::InitCallbacks,
    ]);

    if cfg.python_module {
        // Preferences/startup make no sense for the module build.
        actions.push(StartupAction::ForceFactoryStartup);
    } else {
        actions.extend([
            StartupAction::CreateArgs,
            StartupAction::SetupArgs,
            // Environment pass first: it can redirect data-file paths.
            StartupAction::ParseArgPass(1),
        ]);
    }
    actions.push(StartupAction::InitAppDir);
    actions.push(StartupAction::InitTaskScheduler {
        // Denormal flushing is skipped for the Python module so that
        // merely importing bpy does not change host computations.
        flush_denormals_to_zero: !cfg.python_module,
    });
    actions.push(StartupAction::InitFftwThreading);

    if !cfg.python_module {
        // Settings pass: establishes background mode, may hand over to
        // the animation player, applies the debug flags.
        actions.push(StartupAction::ParseArgPass(2));
        actions.push(StartupAction::SetupSignals);
    }
    // Regular initialisation from here: early-exit record disarmed.
    if cfg.with_cycles {
        actions.push(StartupAction::InitCyclesLogging);
    }
    actions.extend([
        StartupAction::EnsureMaxOpenFiles,
        StartupAction::InitImageBuffer,
        StartupAction::InitMovie,
        StartupAction::InitRna,
        StartupAction::InitRenderTextureRng,
        StartupAction::InitRenderEngines,
        StartupAction::InitNodeSystem,
        StartupAction::InitBrushSystem,
        StartupAction::InitParticleRng,
    ]);

    let background = input.background || cfg.forces_background();
    if cfg.forces_background() {
        actions.push(StartupAction::ForceBackgroundMode);
        actions.push(StartupAction::ForceAudioDeviceNone);
    } else if background {
        actions.push(StartupAction::SetupBackgroundSignals);
    }
    actions.extend([
        StartupAction::RegisterBuiltinFont,
        StartupAction::InitSoundOnce,
        StartupAction::InitMaterials,
    ]);

    if !cfg.python_module {
        if !background {
            actions.push(StartupAction::ParseArgPass(3));
        }
        actions.push(StartupAction::ParseArgPass(4));
    }
    actions.push(StartupAction::InitWindowManager);
    if !cfg.with_python {
        actions.push(StartupAction::WarnNoPython);
    }
    if cfg.with_freestyle {
        actions.push(StartupAction::InitFreestyle);
    }
    if !cfg.python_module {
        actions.push(StartupAction::ParseFinalArgPass);
    }
    actions.push(StartupAction::RunAtExitCleanup);
    actions.push(StartupAction::UnregisterAtExit);

    if cfg.python_module {
        actions.push(StartupAction::ReturnToPythonModule);
        return MainOutcome { actions, effective_argv, exit_code: Some(0) };
    }
    if background {
        let exit_code = if let Some(handler) = input.app_state.main_arg_deferred {
            actions.push(StartupAction::HandleDeferredArg(handler));
            actions.push(StartupAction::FreeDeferredArg);
            input.deferred_exit_code
        } else if input.is_break {
            1 // EXIT_FAILURE
        } else {
            0 // EXIT_SUCCESS
        };
        actions.push(StartupAction::ExitBackground(exit_code));
        MainOutcome { actions, effective_argv, exit_code: Some(exit_code) }
    } else {
        // A deferred argument in GUI mode is asserted impossible.
        actions.push(StartupAction::InitSplashOnStartup);
        actions.push(StartupAction::RunMainLoop);
        MainOutcome { actions, effective_argv, exit_code: None }
    }
}

/// `main_python_exit`: shut the window manager down (exit, without
/// saving preferences) and clear the stored context. Only exists in
/// the Python-module build.
pub fn main_python_exit(has_context: bool) -> Vec<&'static str> {
    if has_context {
        vec!["WM_exit_ex(context, exit=true, save_prefs=false)", "clear stored context"]
    } else {
        vec!["WM_exit_ex(null context, exit=true, save_prefs=false)", "clear stored context"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> MainInput {
        MainInput {
            argv: vec!["blender".into()],
            config: BuildConfig { with_python: true, ..Default::default() },
            restore_ld_preload: None,
            build_commit_timestamp: None,
            macos_first_file: None,
            background: false,
            is_break: false,
            app_state: ApplicationState::startup_defaults(),
            deferred_exit_code: 0,
        }
    }

    fn position(actions: &[StartupAction], needle: &StartupAction) -> usize {
        actions.iter().position(|a| a == needle).expect("action present")
    }

    #[test]
    fn guarded_allocator_prescan_stops_at_terminators() {
        let v = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert!(wants_guarded_allocator(&v(&["blender", "-b", "--debug-memory"])));
        assert!(wants_guarded_allocator(&v(&["blender", "-d"])));
        assert!(!wants_guarded_allocator(&v(&["blender", "--", "--debug"])));
        assert!(!wants_guarded_allocator(&v(&["blender", "-c", "cmd", "--debug-all"])));
        assert!(!wants_guarded_allocator(&v(&["blender", "file.blend"])));
    }

    #[test]
    fn commit_timestamp_formats_as_utc_date_and_time() {
        assert_eq!(format_commit_date_time(0), ("1970-01-01".into(), "00:00".into()));
        // 2026-12-15 18:21 UTC.
        assert_eq!(
            format_commit_date_time(1_797_358_860),
            ("2026-12-15".into(), "18:21".into())
        );
        // Leap day.
        assert_eq!(format_commit_date_time(1_709_164_800).0, "2024-02-29");
        assert_eq!(
            format_commit_date_time(-1),
            ("date-unknown".into(), "date-unknown".into())
        );
    }

    #[test]
    fn gui_sequence_orders_passes_and_ends_in_main_loop() {
        let outcome = run_main(&input());
        let a = &outcome.actions;
        assert!(position(a, &StartupAction::ParseArgPass(1)) < position(a, &StartupAction::InitAppDir));
        assert!(position(a, &StartupAction::ParseArgPass(2)) < position(a, &StartupAction::SetupSignals));
        assert!(position(a, &StartupAction::ParseArgPass(3)) < position(a, &StartupAction::ParseArgPass(4)));
        assert!(position(a, &StartupAction::ParseArgPass(4)) < position(a, &StartupAction::InitWindowManager));
        assert!(position(a, &StartupAction::InitWindowManager) < position(a, &StartupAction::ParseFinalArgPass));
        assert_eq!(a.last(), Some(&StartupAction::RunMainLoop));
        assert_eq!(outcome.exit_code, None);
    }

    #[test]
    fn background_skips_gui_pass_and_exits_with_break_status() {
        let mut inp = input();
        inp.background = true;
        inp.is_break = true;
        let outcome = run_main(&inp);
        assert!(!outcome.actions.contains(&StartupAction::ParseArgPass(3)));
        assert!(outcome.actions.contains(&StartupAction::SetupBackgroundSignals));
        assert_eq!(outcome.exit_code, Some(1));
        inp.is_break = false;
        assert_eq!(run_main(&inp).exit_code, Some(0));
    }

    #[test]
    fn deferred_arg_supplies_background_exit_code() {
        let mut inp = input();
        inp.background = true;
        inp.app_state.main_arg_deferred = Some("arg_handle_command_set");
        inp.deferred_exit_code = 42;
        let outcome = run_main(&inp);
        assert_eq!(outcome.exit_code, Some(42));
        assert!(outcome
            .actions
            .contains(&StartupAction::HandleDeferredArg("arg_handle_command_set")));
    }

    #[test]
    fn python_module_forces_background_and_returns() {
        let mut inp = input();
        inp.config.python_module = true;
        let outcome = run_main(&inp);
        assert!(!outcome.actions.contains(&StartupAction::CreateArgs));
        assert!(outcome.actions.contains(&StartupAction::ForceFactoryStartup));
        assert!(outcome.actions.contains(&StartupAction::ForceBackgroundMode));
        assert!(outcome.actions.contains(&StartupAction::InitTaskScheduler {
            flush_denormals_to_zero: false
        }));
        assert_eq!(outcome.exit_code, Some(0));
    }

    #[test]
    fn compilation_subprocess_short_circuits() {
        let mut inp = input();
        inp.config.with_opengl_backend = true;
        inp.config.subprocess_support = true;
        inp.argv = vec!["--compilation-subprocess".into(), "pipe-name".into()];
        let outcome = run_main(&inp);
        assert_eq!(outcome.exit_code, Some(0));
        assert_eq!(
            outcome.actions.last(),
            Some(&StartupAction::RunCompilationSubprocess("pipe-name".into()))
        );
    }

    #[test]
    fn macos_psn_argument_is_replaced_by_first_file() {
        let argv = vec!["Blender".to_string(), "-psn_0_12345".to_string()];
        assert_eq!(
            macos_psn_argv(&argv, Some("/tmp/a.blend")),
            Some(vec!["Blender".into(), "/tmp/a.blend".into()])
        );
        assert_eq!(macos_psn_argv(&argv, None), Some(vec!["Blender".into()]));
        assert_eq!(macos_psn_argv(&["Blender".into(), "x.blend".into()], None), None);
    }

    #[test]
    fn early_exit_cleanup_is_heavier_than_normal_cleanup() {
        let early = AtExitData { has_args: true, has_win32_argv: true, early_exit_armed: true };
        assert_eq!(at_exit_cleanup(&early).len(), 7);
        let normal = AtExitData { has_args: true, has_win32_argv: false, early_exit_armed: false };
        assert_eq!(at_exit_cleanup(&normal), vec![CleanupStep::DestroyArgs]);
    }
}
