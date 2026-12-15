//! Rust port of upstream Blender file `source/creator/creator_args.cc`
//! (self-contained stand-ins; no module wiring).
//!
//! The command-line surface of Blender: every argument definition
//! (short/long form, parsing pass, handler, help text, build-condition),
//! every handler's validation and state mutation, the integer/range
//! parsers behind frame arguments, deferred argument handling, the
//! `--help`/`--version` text assembly, and the load-file fallback for
//! unrecognised arguments. Compiled out entirely for the Python-module
//! build upstream.
//!
//! Global state (`G`, `app_state`, the current scene) is the explicit
//! [`CreatorState`] record; effects on other sub-systems (rendering,
//! Python execution, window-manager state, logging filters, process
//! exit) are recorded as [`ArgAction`]s in order. Handler return
//! values keep the original convention: the number of *additional*
//! arguments consumed, `0` for none, `-1` to stop argument processing
//! (the `--` handler and failed file loads), `-2` for the animation
//! player when background mode already claimed the session.

pub const ORIGINAL_PATH: &str = "source/creator/creator_args.cc";
pub const ORIGINAL_LINES: u32 = 3436;
pub const STATUS: &str = "written-partial: render/Python/window-manager/logging execution recorded as actions; argument table, parsers, validation, state mutation and help assembly implemented";

pub const BLENDER_MAX_THREADS: i32 = 1024;
pub const MINAFRAME: i32 = -1_048_574;
pub const MAXFRAME: i32 = 1_048_574;
/// Argument passes (see creator_intern.h).
pub const ARG_PASS_ENVIRONMENT: i32 = 1;
pub const ARG_PASS_SETTINGS: i32 = 2;
pub const ARG_PASS_SETTINGS_GUI: i32 = 3;
pub const ARG_PASS_SETTINGS_FORCE: i32 = 4;
pub const ARG_PASS_FINAL: i32 = 5;

// ---------------------------------------------------------------------
// Build defines
// ---------------------------------------------------------------------

/// Which optional features this build has, for excluding arguments
/// from `--help` when they are not handled at all. Names match the
/// upper-case preprocessor defines upstream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildDefs {
    pub apple: bool,
    pub win32: bool,
    pub with_cycles: bool,
    pub with_ffmpeg: bool,
    pub with_freestyle: bool,
    pub with_libmv: bool,
    pub with_opengl_backend: bool,
    pub with_renderdoc: bool,
    pub with_input_ndof: bool,
    pub with_xr_openxr: bool,
    pub with_vulkan_backend: bool,
    pub with_metal_backend: bool,
    pub with_python: bool,
    pub with_python_security: bool,
    pub with_buildinfo: bool,
}

impl BuildDefs {
    /// `build_defs_init`: `force_all` (documentation extraction) turns
    /// every define on; otherwise the given build's defines are used.
    pub fn init(force_all: bool, build: BuildDefs) -> BuildDefs {
        if force_all {
            BuildDefs {
                apple: true,
                win32: true,
                with_cycles: true,
                with_ffmpeg: true,
                with_freestyle: true,
                with_libmv: true,
                with_opengl_backend: true,
                with_renderdoc: true,
                with_input_ndof: true,
                with_xr_openxr: true,
                with_vulkan_backend: true,
                with_metal_backend: true,
                with_python: true,
                with_python_security: true,
                with_buildinfo: true,
            }
        } else {
            build
        }
    }
}

// ---------------------------------------------------------------------
// Integer parsing utilities
// ---------------------------------------------------------------------

pub const ERR_NOT_A_NUMBER: &str = "not a number";
pub const ERR_EXCEEDS_RANGE: &str = "exceeds range";
pub const ERR_INCORRECT_COMMA: &str = "incorrect comma use";

/// `strtol` core: skip leading whitespace, optional sign, decimal
/// digits; the whole (sub)string must be consumed. Returns the value
/// as `i64` so range checks against `i32` bounds stay exact.
fn strtol_full(s: &str) -> Result<i64, &'static str> {
    let t = s.trim_start_matches([' ', '\t', '\n', '\x0b', '\x0c', '\r']);
    if t.is_empty() {
        return Err(ERR_NOT_A_NUMBER);
    }
    let (sign, digits) = match t.strip_prefix('-') {
        Some(rest) => (-1i64, rest),
        None => (1i64, t.strip_prefix('+').unwrap_or(t)),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ERR_NOT_A_NUMBER);
    }
    let mut value: i64 = 0;
    for b in digits.bytes() {
        value = value
            .checked_mul(10)
            .and_then(|v| v.checked_add(i64::from(b - b'0')))
            .ok_or(ERR_EXCEEDS_RANGE)?;
    }
    Ok(sign * value)
}

fn check_i32(value: i64) -> Result<i32, &'static str> {
    if (i64::from(i32::MIN)..=i64::from(i32::MAX)).contains(&value) {
        Ok(value as i32)
    } else {
        Err(ERR_EXCEEDS_RANGE)
    }
}

/// `parse_int_relative`: `+n` is relative to `pos` (`pos + n`), `-n`
/// counts back from `neg` (`neg - n + 1`, so `-1` is the last frame
/// when `neg` is the end frame), a bare number is absolute. Note a
/// leading `-` is always the relative form, never a negative literal.
pub fn parse_int_relative(s: &str, pos: i32, neg: i32) -> Result<i32, &'static str> {
    let value = if let Some(rest) = s.strip_prefix('+') {
        i64::from(pos) + strtol_full(rest)?
    } else if let Some(rest) = s.strip_prefix('-') {
        i64::from(neg) - strtol_full(rest)? + 1
    } else {
        strtol_full(s)?
    };
    check_i32(value)
}

/// `parse_int_range_sep_search`: byte index of the `..` range
/// separator, if present and not trailing (a range needs a value
/// after the separator). Within a comma-separated element the search
/// is bounded by that element, which the caller passes as `s`.
pub fn parse_int_range_sep_search(s: &str) -> Option<usize> {
    let idx = s.find("..")?;
    if idx + 2 >= s.len() {
        None
    } else {
        Some(idx)
    }
}

/// `parse_int_range_relative`: parse `a..b` given the separator index.
pub fn parse_int_range_relative(
    s: &str,
    sep: usize,
    pos: i32,
    neg: i32,
) -> Result<[i32; 2], &'static str> {
    Ok([
        parse_int_relative(&s[..sep], pos, neg)?,
        parse_int_relative(&s[sep + 2..], pos, neg)?,
    ])
}

pub fn parse_int_relative_clamp(
    s: &str,
    pos: i32,
    neg: i32,
    min: i32,
    max: i32,
) -> Result<i32, &'static str> {
    Ok(parse_int_relative(s, pos, neg)?.clamp(min, max))
}

pub fn parse_int_range_relative_clamp(
    s: &str,
    sep: usize,
    pos: i32,
    neg: i32,
    min: i32,
    max: i32,
) -> Result<[i32; 2], &'static str> {
    let [a, b] = parse_int_range_relative(s, sep, pos, neg)?;
    Ok([a.clamp(min, max), b.clamp(min, max)])
}

/// `parse_int_strict_range`: no clamping, fails outside `[min, max]`.
pub fn parse_int_strict_range(s: &str, min: i32, max: i32) -> Result<i32, &'static str> {
    let value = strtol_full(s)?;
    if value < i64::from(min) || value > i64::from(max) {
        Err(ERR_EXCEEDS_RANGE)
    } else {
        Ok(value as i32)
    }
}

pub fn parse_int(s: &str) -> Result<i32, &'static str> {
    parse_int_strict_range(s, i32::MIN, i32::MAX)
}

pub fn parse_int_clamp(s: &str, min: i32, max: i32) -> Result<i32, &'static str> {
    Ok(parse_int(s)?.clamp(min, max))
}

/// `parse_int_range_relative_clamp_n`: comma-separated list of values
/// or `a..b` ranges; single values become ranges with matching ends.
/// Empty elements (leading/trailing/doubled commas) are an error.
pub fn parse_int_range_relative_clamp_n(
    s: &str,
    pos: i32,
    neg: i32,
    min: i32,
    max: i32,
) -> Result<Vec<[i32; 2]>, &'static str> {
    let mut values = Vec::new();
    for element in s.split(',') {
        if element.is_empty() {
            return Err(ERR_INCORRECT_COMMA);
        }
        match parse_int_range_sep_search(element) {
            Some(sep) => {
                values.push(parse_int_range_relative_clamp(element, sep, pos, neg, min, max)?)
            }
            None => {
                let v = parse_int_relative_clamp(element, pos, neg, min, max)?;
                values.push([v, v]);
            }
        }
    }
    Ok(values)
}

// ---------------------------------------------------------------------
// Deferred argument handling
// ---------------------------------------------------------------------

/// A deferred callback: recognised early, executed after sub-systems
/// are up, in place of the main loop (e.g. `-c <command>`, extension
/// registration on Linux). On Windows the argv is duplicated because
/// the original is freed before the deferred run; here it is owned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeferredArg {
    pub handler: &'static str,
    pub argv: Vec<String>,
    pub exit_code: i32,
}

impl DeferredArg {
    pub fn setup(handler: &'static str, argv: Vec<String>) -> DeferredArg {
        DeferredArg { handler, argv, exit_code: 0 }
    }
}

// ---------------------------------------------------------------------
// Python context backup/restore decisions
// ---------------------------------------------------------------------

/// Snapshot of context pointers taken before running a script
/// (`BlendePyContextStore`); identities are opaque ids here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyContextStore {
    pub wm: Option<u64>,
    pub scene: Option<u64>,
    pub win: Option<u64>,
    pub has_win: bool,
}

/// `arg_py_context_backup`: remember manager/scene/window and switch
/// to the first window; without windows, warn that script context
/// data is missing (scripts are not expected to work usefully, but
/// must not crash).
pub fn arg_py_context_backup(
    wm: Option<u64>,
    scene: Option<u64>,
    first_window: Option<u64>,
    current_window: Option<u64>,
) -> (PyContextStore, Vec<ArgAction>) {
    let has_win = wm.is_some() && first_window.is_some();
    if has_win {
        (
            PyContextStore { wm, scene, win: current_window, has_win },
            vec![ArgAction::SetContextWindow(first_window)],
        )
    } else {
        (
            PyContextStore { wm, scene, win: None, has_win },
            vec![ArgAction::PrintStderr(
                "Python script running with missing context data.\n".into(),
            )],
        )
    }
}

/// `arg_py_context_restore`: the script may have loaded a file, so
/// only restore window/scene that still exist (or were null).
pub fn arg_py_context_restore(
    store: &PyContextStore,
    wm_still_exists: bool,
    win_still_exists: bool,
    scene_still_exists: bool,
) -> Vec<ArgAction> {
    let mut actions = Vec::new();
    if store.has_win && (store.win.is_none() || (wm_still_exists && win_still_exists)) {
        actions.push(ArgAction::SetContextWindow(store.win));
    }
    if store.scene.is_none() || scene_still_exists {
        actions.push(ArgAction::SetContextScene(store.scene));
    }
    actions
}

// ---------------------------------------------------------------------
// State and recorded actions
// ---------------------------------------------------------------------

/// Scene render settings the final-pass handlers mutate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneState {
    pub name: String,
    pub sfra: i32,
    pub efra: i32,
    pub frame_step: i32,
    pub render_output: String,
    pub engine: String,
    pub image_format: String,
    pub use_extension: bool,
}

impl Default for SceneState {
    fn default() -> Self {
        SceneState {
            name: "Scene".into(),
            sfra: 1,
            efra: 250,
            frame_step: 1,
            render_output: "/tmp/".into(),
            engine: "BLENDER_EEVEE".into(),
            image_format: "PNG".into(),
            use_extension: true,
        }
    }
}

/// Everything argument handlers read or write: the `G` global subset,
/// `app_state`, logging state, and stand-ins for the current scene,
/// engine/format registries and recent-files list.
#[derive(Clone, Debug)]
pub struct CreatorState {
    pub defs: BuildDefs,
    pub background: bool,
    pub is_break: bool,
    pub factory_startup: bool,
    pub quiet: bool,
    /// Debug flag names set (`G_DEBUG_*` without the prefix).
    pub debug_flags: Vec<&'static str>,
    pub debug_value: i32,
    pub gpu_debug_scope_name: String,
    pub gpu_debug_shader_source_name: String,
    pub profile_gpu: bool,
    /// `G_FLAG_*` names currently set.
    pub global_flags: Vec<&'static str>,
    pub autoexec_override: Option<bool>,
    /// `G_BACKGROUND_NO_DEPSGRAPH`, `G_LIBOVERRIDE_NO_AUTO_RESYNC`.
    pub file_flags: Vec<&'static str>,
    pub log_level: i32,
    pub log_file: Option<String>,
    // app_state
    pub use_crash_handler: bool,
    pub use_console_crash_handler: bool,
    pub use_abort_handler: bool,
    pub python_exit_code: u8,
    pub deferred: Option<DeferredArg>,
    // Scene / registries
    pub scene: Option<SceneState>,
    pub scene_names: Vec<String>,
    pub engines: Vec<String>,
    pub recent_files: Vec<String>,
    pub main_filepath: String,
    pub main_is_read_invalid: bool,
    /// Render gating results supplied by the render sub-system.
    pub disable_save_output_allowed: bool,
    pub rendering_allowed: bool,
    pub system_thread_count: i32,
    pub version_string: String,
    pub build_info_lines: Vec<String>,
    pub actions: Vec<ArgAction>,
}

impl Default for CreatorState {
    fn default() -> Self {
        CreatorState {
            defs: BuildDefs::default(),
            background: false,
            is_break: false,
            factory_startup: false,
            quiet: false,
            debug_flags: Vec::new(),
            debug_value: 0,
            gpu_debug_scope_name: String::new(),
            gpu_debug_shader_source_name: String::new(),
            profile_gpu: false,
            global_flags: Vec::new(),
            autoexec_override: None,
            file_flags: Vec::new(),
            log_level: 2, // CLG_LEVEL_WARN-ish default stand-in
            log_file: None,
            use_crash_handler: true,
            use_console_crash_handler: false,
            use_abort_handler: true,
            python_exit_code: 0,
            deferred: None,
            scene: Some(SceneState::default()),
            scene_names: vec!["Scene".into()],
            engines: vec!["BLENDER_EEVEE".into(), "CYCLES".into()],
            recent_files: Vec::new(),
            main_filepath: String::new(),
            main_is_read_invalid: false,
            disable_save_output_allowed: true,
            rendering_allowed: true,
            system_thread_count: 8,
            version_string: "Blender 5.0.0".into(),
            build_info_lines: Vec::new(),
            actions: Vec::new(),
        }
    }
}

impl CreatorState {
    fn set_flag(list: &mut Vec<&'static str>, flag: &'static str) {
        if !list.contains(&flag) {
            list.push(flag);
        }
    }
    fn clear_flag(list: &mut Vec<&'static str>, flag: &'static str) {
        list.retain(|f| *f != flag);
    }
    pub fn set_debug(&mut self, flag: &'static str) {
        Self::set_flag(&mut self.debug_flags, flag);
    }
    pub fn set_global_flag(&mut self, flag: &'static str) {
        Self::set_flag(&mut self.global_flags, flag);
    }
    pub fn clear_global_flag(&mut self, flag: &'static str) {
        Self::clear_flag(&mut self.global_flags, flag);
    }
    fn act(&mut self, action: ArgAction) {
        self.actions.push(action);
    }
    fn error(&mut self, message: String) {
        self.act(ArgAction::PrintStderr(message));
    }
}

/// An effect on another sub-system, recorded in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgAction {
    PrintStdout(String),
    PrintStderr(String),
    /// `exit(code)` / window-manager exit; processing stops.
    Exit(i32),
    BlenderAtExit,
    SetQuiet(bool),
    ForceAudioDevice(Option<String>),
    LogFilterInclude(String),
    LogFilterExclude(String),
    SetLogLevel(i32),
    SetLogOutputFile(String),
    LogShowSource,
    LogShowBacktrace,
    LogShowMemory,
    ListLogCategories,
    SetMemoryDebug,
    PrintArgs,
    EnableFailOnMemleak,
    SetClogAbortOnError,
    SetupFpeSignals,
    LibmvStartDebugLogging,
    SetVerbosity(i32),
    SetThreadsOverride(i32),
    SetGpuBackend(String),
    SetGpuDeviceOverride { index: i32, vendor_id: u32, device_id: u32 },
    ListGpuDevices,
    SetGpuVsync(i32),
    SetGpuCompilationSubprocesses(i32),
    SetAppTemplate(String),
    SetEnvVar { key: String, value: String },
    RunAnimationPlayer(Vec<String>),
    SetWindowGeometry([i32; 4]),
    SetNativePixels(bool),
    WindowStateNormal,
    WindowStateFullscreen,
    WindowStateMaximized,
    SetWindowFrame(bool),
    SetWindowFocus(bool),
    SetStartWithConsole(bool),
    RegisterBlendExtension { register: bool, all_users: bool },
    SetQos(String),
    PrintCliCommandHelp,
    ExecCliCommand { id: String, args: Vec<String> },
    TagSceneForEval,
    RenderFrames { frames: Vec<i32>, frame_step: i32 },
    RenderAnimation { start: i32, end: i32, frame_step: i32 },
    SetActiveScene(String),
    RunPythonFile(String),
    RunPythonText(String),
    RunPythonExpr(String),
    RunPythonConsole,
    PythonUseSystemEnv,
    PythonUseUserEnv,
    SetAddons(String),
    LoadBlendFile(String),
    LoadProjectDirectory(String),
    SetContextWindow(Option<u64>),
    SetContextScene(Option<u64>),
    ClearContextWindow,
    MoveReportsToWindowManager,
}

/// Shared by `--background` and `--command`: background mode plus the
/// forced `None` audio device (re-enable with `-setaudio Default`
/// afterwards; see the original's rationale about listing Blender as
/// an audio application and device-configuration overhead).
pub fn background_mode_set(state: &mut CreatorState) {
    state.background = true;
    state.act(ArgAction::ForceAudioDevice(Some("None".into())));
}

/// `--version` full text: version line plus build-info lines when
/// build-info is compiled in.
pub fn print_version_full(state: &CreatorState) -> String {
    let mut out = format!("{}\n", state.version_string);
    if state.defs.with_buildinfo {
        for line in &state.build_info_lines {
            out.push_str(&format!("\t{line}\n"));
        }
    }
    out
}

/// Short version line printed when entering background mode (includes
/// hash/build time when available, to tell broken from working builds
/// of the same hash).
pub fn print_version_short(state: &CreatorState) -> String {
    if state.defs.with_buildinfo && !state.build_info_lines.is_empty() {
        format!("{} ({})\n", state.version_string, state.build_info_lines[0])
    } else {
        format!("{}\n", state.version_string)
    }
}

// ---------------------------------------------------------------------
// Argument handlers
// ---------------------------------------------------------------------

fn missing(state: &mut CreatorState, message: String) -> i32 {
    state.error(message);
    0
}
fn invalid(state: &mut CreatorState, message: String) -> i32 {
    state.error(message);
    1
}

pub fn arg_handle_print_version(state: &mut CreatorState, _argv: &[String]) -> i32 {
    let text = print_version_full(state);
    state.act(ArgAction::PrintStdout(text));
    state.act(ArgAction::BlenderAtExit);
    state.act(ArgAction::Exit(0));
    0
}

pub fn arg_handle_print_help(state: &mut CreatorState, _argv: &[String]) -> i32 {
    let text = print_help(state, false);
    state.act(ArgAction::PrintStdout(text));
    state.act(ArgAction::BlenderAtExit);
    state.act(ArgAction::Exit(0));
    0
}

/// `--`: end option processing; following arguments pass unchanged
/// (accessible via Python `sys.argv`).
pub fn arg_handle_arguments_end(_state: &mut CreatorState, _argv: &[String]) -> i32 {
    -1
}

pub fn arg_handle_python_set(state: &mut CreatorState, enable: bool) -> i32 {
    if enable {
        state.set_global_flag("G_FLAG_SCRIPT_AUTOEXEC");
    } else {
        state.clear_global_flag("G_FLAG_SCRIPT_AUTOEXEC");
    }
    state.autoexec_override = Some(enable);
    0
}

pub fn arg_handle_internet_allow_set(state: &mut CreatorState, online: bool) -> i32 {
    state.clear_global_flag("G_FLAG_INTERNET_OVERRIDE_PREF_ANY");
    if online {
        state.set_global_flag("G_FLAG_INTERNET_ALLOW");
        state.set_global_flag("G_FLAG_INTERNET_OVERRIDE_PREF_ONLINE");
    } else {
        state.clear_global_flag("G_FLAG_INTERNET_ALLOW");
        state.set_global_flag("G_FLAG_INTERNET_OVERRIDE_PREF_OFFLINE");
    }
    0
}

pub fn arg_handle_crash_handler_console(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.use_console_crash_handler = true;
    0
}
pub fn arg_handle_crash_handler_disable(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.use_crash_handler = false;
    0
}
pub fn arg_handle_abort_handler_disable(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.use_abort_handler = false;
    0
}
pub fn arg_handle_debug_exit_on_error(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.act(ArgAction::EnableFailOnMemleak);
    state.act(ArgAction::SetClogAbortOnError);
    0
}
pub fn arg_handle_quiet_set(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.quiet = true;
    state.act(ArgAction::SetQuiet(true));
    0
}

pub fn arg_handle_background_mode_set(state: &mut CreatorState, _argv: &[String]) -> i32 {
    if !state.quiet {
        let text = print_version_short(state);
        state.act(ArgAction::PrintStdout(text));
    }
    background_mode_set(state);
    0
}

/// `-c/--command`: first encounter defers (background mode, quiet,
/// consume the rest); the deferred run executes the command, with
/// `help` listing commands. Exit code is recorded on the deferred
/// record by the caller via [`main_arg_deferred_handle`].
pub fn arg_handle_command_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if state.deferred.is_none() {
        if argv.len() < 2 {
            state.error(format!(
                "{} requires at least one argument, see 'help' for all commands.\n",
                argv[0]
            ));
            state.act(ArgAction::Exit(1));
            return (argv.len() - 1) as i32;
        }
        state.quiet = true;
        state.act(ArgAction::SetQuiet(true));
        background_mode_set(state);
        state.deferred = Some(DeferredArg::setup("arg_handle_command_set", argv.to_vec()));
    } else if argv.len() >= 2 {
        let id = argv[1].clone();
        if id == "help" {
            state.act(ArgAction::PrintCliCommandHelp);
            if let Some(d) = &mut state.deferred {
                d.exit_code = 0;
            }
        } else {
            state.act(ArgAction::ExecCliCommand { id, args: argv[2..].to_vec() });
        }
    }
    (argv.len() - 1) as i32
}

/// Run and clear the deferred callback, returning its exit code.
/// The handler is re-dispatched with its captured argv.
pub fn main_arg_deferred_handle(state: &mut CreatorState) -> i32 {
    let deferred = match state.deferred.clone() {
        Some(d) => d,
        None => return 0,
    };
    dispatch_handler(state, deferred.handler, &deferred.argv, "");
    let code = state.deferred.as_ref().map(|d| d.exit_code).unwrap_or(0);
    state.deferred = None;
    code
}

pub fn arg_handle_disable_depsgraph_on_file_load(state: &mut CreatorState, _argv: &[String]) -> i32 {
    CreatorState::set_flag(&mut state.file_flags, "G_BACKGROUND_NO_DEPSGRAPH");
    0
}
pub fn arg_handle_disable_liboverride_auto_resync(state: &mut CreatorState, _argv: &[String]) -> i32 {
    CreatorState::set_flag(&mut state.file_flags, "G_LIBOVERRIDE_NO_AUTO_RESYNC");
    0
}

/// Logging levels in `CLG_Level` order (fatal..trace).
pub const LOG_LEVELS: [&str; 6] = ["fatal", "error", "warning", "info", "debug", "trace"];

pub fn arg_handle_log_level_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(state, "\nError: '--log-level' no args given.\n".into());
    }
    let value = &argv[1];
    if let Some(idx) = LOG_LEVELS.iter().position(|l| l.eq_ignore_ascii_case(value)) {
        state.log_level = idx as i32;
    } else if let Ok(numeric) = parse_int_clamp(value, -1, i32::MAX) {
        // Numeric level for backwards compatibility, relative to info.
        let info = 3;
        state.log_level = if numeric < 0 {
            (LOG_LEVELS.len() - 1) as i32
        } else {
            (info + numeric).min((LOG_LEVELS.len() - 1) as i32)
        };
    } else {
        return invalid(state, format!("\nError: Invalid log level '--log-level {value}'.\n"));
    }
    let level = state.log_level;
    state.act(ArgAction::SetLogLevel(level));
    1
}

pub fn arg_handle_log_show_source_set(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.act(ArgAction::LogShowSource);
    0
}
pub fn arg_handle_log_show_backtrace_set(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.act(ArgAction::LogShowBacktrace);
    0
}
pub fn arg_handle_log_show_memory_set(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.act(ArgAction::LogShowMemory);
    0
}

pub fn arg_handle_log_file_set(
    state: &mut CreatorState,
    argv: &[String],
    open_error: Option<&str>,
) -> i32 {
    if argv.len() < 2 {
        return missing(state, "\nError: '--log-file' no args given.\n".into());
    }
    match open_error {
        Some(err) => state.error(format!("\nError: {err} '--log-file {}'.\n", argv[1])),
        None => {
            state.log_file = Some(argv[1].clone());
            state.act(ArgAction::SetLogOutputFile(argv[1].clone()));
        }
    }
    1
}

/// `--log <match>`: comma-separated category filters, `^` prefix
/// excludes; repeated commas are skipped.
pub fn arg_handle_log_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(state, "\nError: '--log' no args given.\n".into());
    }
    for part in argv[1].split(',').filter(|p| !p.is_empty()) {
        if let Some(excluded) = part.strip_prefix('^') {
            state.act(ArgAction::LogFilterExclude(excluded.into()));
        } else {
            state.act(ArgAction::LogFilterInclude(part.into()));
        }
    }
    1
}

pub fn arg_handle_list_clog_cats(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.act(ArgAction::ListLogCategories);
    state.act(ArgAction::BlenderAtExit);
    state.act(ArgAction::Exit(0));
    0
}

pub fn arg_handle_debug_mode_set(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.set_debug("G_DEBUG");
    let version = state.version_string.clone();
    state.act(ArgAction::PrintStdout(format!("{version}\n")));
    state.act(ArgAction::SetMemoryDebug);
    if state.defs.with_buildinfo && !state.build_info_lines.is_empty() {
        let build = state.build_info_lines.join(" ");
        state.act(ArgAction::PrintStdout(format!("Build: {build}\n")));
    }
    state.act(ArgAction::PrintArgs);
    0
}

/// Generic `--debug-*` flags that only OR a `G_DEBUG_*` bit.
pub fn arg_handle_debug_mode_generic_set(state: &mut CreatorState, flag: &'static str) -> i32 {
    state.set_debug(flag);
    0
}
pub fn arg_handle_debug_mode_io(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.set_debug("G_DEBUG_IO");
    0
}
pub fn arg_handle_debug_mode_all(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.set_debug("G_DEBUG_ALL");
    if state.defs.with_libmv {
        state.act(ArgAction::LibmvStartDebugLogging);
    }
    0
}
pub fn arg_handle_debug_mode_libmv(state: &mut CreatorState, _argv: &[String]) -> i32 {
    if state.defs.with_libmv {
        state.act(ArgAction::LibmvStartDebugLogging);
    }
    0
}
pub fn arg_handle_debug_mode_cycles(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.act(ArgAction::LogFilterInclude("cycles.*".into()));
    0
}
pub fn arg_handle_debug_mode_ffmpeg(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.act(ArgAction::LogFilterInclude("video.*".into()));
    0
}
pub fn arg_handle_debug_mode_memory_set(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.act(ArgAction::SetMemoryDebug);
    0
}

pub fn arg_handle_debug_value_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(state, "\nError: you must specify debug value to set.\n".into());
    }
    match parse_int(&argv[1]) {
        Ok(value) => state.debug_value = value,
        Err(err) => {
            return invalid(state, format!("\nError: {err} '--debug-value {}'.\n", argv[1]))
        }
    }
    1
}

pub fn arg_handle_debug_gpu_set(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.act(ArgAction::LogFilterInclude("gpu.*".into()));
    state.set_debug("G_DEBUG_GPU");
    0
}
pub fn arg_handle_debug_gpu_compile_shaders_set(state: &mut CreatorState, _a: &[String]) -> i32 {
    state.set_debug("G_DEBUG_GPU_COMPILE_SHADERS");
    0
}
pub fn arg_handle_debug_gpu_scope_capture_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(state, "\nError: you must specify a scope name to capture.\n".into());
    }
    state.gpu_debug_scope_name = argv[1].clone();
    1
}
pub fn arg_handle_debug_gpu_shader_source(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(state, "\nError: you must specify a shader name to capture.\n".into());
    }
    state.gpu_debug_shader_source_name = argv[1].clone();
    1
}
pub fn arg_handle_debug_gpu_shader_no_preprocessor(state: &mut CreatorState, _a: &[String]) -> i32 {
    state.set_debug("G_DEBUG_GPU_SHADER_NO_PREPROCESSOR");
    0
}
pub fn arg_handle_debug_gpu_shader_no_dce(state: &mut CreatorState, _a: &[String]) -> i32 {
    state.set_debug("G_DEBUG_GPU_SHADER_NO_DCE");
    0
}
pub fn arg_handle_debug_gpu_no_texture_pool_set(state: &mut CreatorState, _a: &[String]) -> i32 {
    state.set_debug("G_DEBUG_GPU_NO_TEXTURE_POOL");
    0
}
pub fn arg_handle_debug_gpu_renderdoc_set(state: &mut CreatorState, _a: &[String]) -> i32 {
    if state.defs.with_renderdoc {
        state.set_debug("G_DEBUG_GPU_RENDERDOC");
        state.set_debug("G_DEBUG_GPU");
        state.set_debug("G_DEBUG_GPU_SHADER_DEBUG_INFO");
    }
    0
}
pub fn arg_handle_debug_gpu_shader_debug_info_set(state: &mut CreatorState, _a: &[String]) -> i32 {
    state.set_debug("G_DEBUG_GPU_SHADER_DEBUG_INFO");
    0
}

/// GPU backends compiled into this build, in the original's check
/// order (opengl, vulkan, metal); `all` lists every backend for docs.
pub fn gpu_backends_supported(defs: &BuildDefs, all: bool) -> Vec<&'static str> {
    let mut out = Vec::new();
    if all || defs.with_opengl_backend {
        out.push("opengl");
    }
    if all || defs.with_vulkan_backend {
        out.push("vulkan");
    }
    if all || defs.with_metal_backend {
        out.push("metal");
    }
    out
}

pub fn arg_handle_gpu_backend_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(state, "\nError: GPU backend must follow '--gpu-backend'.\n".into());
    }
    let supported = gpu_backends_supported(&state.defs, false);
    if supported.contains(&argv[1].as_str()) {
        state.act(ArgAction::SetGpuBackend(argv[1].clone()));
    } else {
        return invalid(
            state,
            format!(
                "\nError: Unrecognized GPU backend for '--gpu-backend', expected one of [{}].\n",
                supported.join(", ")
            ),
        );
    }
    1
}

/// Parsed `--gpu-device` specifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuDeviceSpec {
    Help,
    Index(i32),
    Id { vendor_id: u32, device_id: u32, index: i32 },
}

pub fn parse_gpu_device_spec(spec: &str) -> Result<GpuDeviceSpec, &'static str> {
    if spec == "help" {
        return Ok(GpuDeviceSpec::Help);
    }
    if !spec.contains('/') {
        return parse_int_strict_range(spec, 0, i32::MAX).map(GpuDeviceSpec::Index);
    }
    let parts: Vec<&str> = spec.split('/').collect();
    if parts.len() != 3 {
        return Err("unrecognized");
    }
    let hex = |s: &str| -> Option<u64> {
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
            None
        } else {
            u64::from_str_radix(s, 16).ok()
        }
    };
    match (hex(parts[0]), hex(parts[1]), hex(parts[2])) {
        (Some(v), Some(d), Some(i))
            if v <= u64::from(u32::MAX) && d <= u64::from(u32::MAX) && i <= i32::MAX as u64 =>
        {
            Ok(GpuDeviceSpec::Id { vendor_id: v as u32, device_id: d as u32, index: i as i32 })
        }
        _ => Err("failed to parse"),
    }
}

pub fn arg_handle_gpu_device_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    // Errors here exit the process (after app-dir init + at-exit),
    // because the argument is parsed in the environment pass.
    if argv.len() < 2 {
        state.error("\nError: GPU device specifier must follow '--gpu-device'.\n".into());
        state.act(ArgAction::Exit(1));
        return 0;
    }
    match parse_gpu_device_spec(&argv[1]) {
        Ok(GpuDeviceSpec::Help) => {
            state.act(ArgAction::PrintStdout(
                "Blender GPU Device Listing (Vulkan):\nPass an Index or Device-ID to '--gpu-device'.\n"
                    .into(),
            ));
            if state.defs.with_vulkan_backend {
                state.act(ArgAction::ListGpuDevices);
            } else {
                state.act(ArgAction::PrintStdout("  (Vulkan backend not built)\n".into()));
            }
            state.act(ArgAction::Exit(0));
        }
        Ok(GpuDeviceSpec::Index(index)) => state.act(ArgAction::SetGpuDeviceOverride {
            index,
            vendor_id: u32::MAX,
            device_id: u32::MAX,
        }),
        Ok(GpuDeviceSpec::Id { vendor_id, device_id, index }) => {
            state.act(ArgAction::SetGpuDeviceOverride { index, vendor_id, device_id })
        }
        Err(kind) => {
            state.error(format!(
                "\nError: {kind} '--gpu-device {}', expected '<vendor-hex>/<device-hex>/<index-hex>', '<index>' or 'help'.\n",
                argv[1]
            ));
            state.act(ArgAction::Exit(1));
        }
    }
    1
}

pub fn arg_handle_gpu_vsync_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(state, "\nError: VSync value must follow '--gpu-vsync'.\n".into());
    }
    let vsync = match argv[1].as_str() {
        "on" => 1,
        "off" => 0,
        "auto" => -1,
        _ => {
            return invalid(
                state,
                format!("\nError: expected a value in [on, off, auto] '--gpu-vsync {}'.\n", argv[1]),
            )
        }
    };
    state.act(ArgAction::SetGpuVsync(vsync));
    1
}

pub fn arg_handle_gpu_compilation_subprocesses_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    let max = state.system_thread_count;
    if argv.len() < 2 {
        return missing(
            state,
            format!(
                "\nError: you must specify a number of subprocesses in [0..{max}] '--gpu-compilation-subprocesses'.\n"
            ),
        );
    }
    match parse_int_strict_range(&argv[1], 0, max) {
        Ok(n) => state.act(ArgAction::SetGpuCompilationSubprocesses(n)),
        Err(err) => {
            return invalid(
                state,
                format!(
                    "\nError: {err} '--gpu-compilation-subprocesses {}', expected number in [0..{max}].\n",
                    argv[1]
                ),
            )
        }
    }
    1
}

pub fn arg_handle_debug_fpe_set(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.act(ArgAction::SetupFpeSignals);
    0
}

pub fn arg_handle_app_template(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(state, "\nError: App template must follow '--app-template'.\n".into());
    }
    let template = if argv[1] == "default" { String::new() } else { argv[1].clone() };
    state.act(ArgAction::SetAppTemplate(template));
    1
}

pub fn arg_handle_factory_startup_set(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.factory_startup = true;
    state.set_global_flag("G_FLAG_USERPREF_NO_SAVE_ON_EXIT");
    0
}
pub fn arg_handle_enable_event_simulate(state: &mut CreatorState, _argv: &[String]) -> i32 {
    state.set_global_flag("G_FLAG_EVENT_SIMULATE");
    0
}

/// `--env-system-<name>` -> `BLENDER_SYSTEM_<NAME>` environment
/// variable. The key is derived from the argument itself: skip
/// `--env`, upper-case, dashes become underscores.
pub fn env_system_var_name(arg: &str) -> String {
    let mut name = String::from("BLENDER");
    for ch in arg.chars().skip(5) {
        name.push(if ch == '-' { '_' } else { ch.to_ascii_uppercase() });
    }
    name
}

pub fn arg_handle_env_system_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        state.error(format!("{} requires one argument\n", argv[0]));
        state.act(ArgAction::Exit(1));
        return 0;
    }
    let key = env_system_var_name(&argv[0]);
    state.act(ArgAction::SetEnvVar { key, value: argv[1].clone() });
    1
}

/// `-a` in the settings pass is the animation player; ignored (with
/// the `-2` return) when `-b` came first.
pub fn arg_handle_playback_mode(state: &mut CreatorState, argv: &[String]) -> i32 {
    if !state.background {
        state.act(ArgAction::RunAnimationPlayer(argv[1..].to_vec()));
        state.act(ArgAction::Exit(0));
        0
    } else {
        -2
    }
}

pub fn arg_handle_window_geometry(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 5 {
        state.error("Error: requires four arguments '-p / --window-geometry'\n".into());
        state.act(ArgAction::Exit(1));
        return 0;
    }
    let mut params = [0i32; 4];
    for i in 0..4 {
        match parse_int(&argv[i + 1]) {
            Ok(v) => params[i] = v,
            Err(err) => {
                state.error(format!("\nError: {err} '-p / --window-geometry {}'.\n", argv[1]));
                state.act(ArgAction::Exit(1));
                return 0;
            }
        }
    }
    state.act(ArgAction::SetWindowGeometry(params));
    4
}

pub fn arg_handle_native_pixels_set(state: &mut CreatorState, _a: &[String]) -> i32 {
    state.act(ArgAction::SetNativePixels(false));
    0
}
pub fn arg_handle_window_border(state: &mut CreatorState, _a: &[String]) -> i32 {
    state.act(ArgAction::WindowStateNormal);
    0
}
pub fn arg_handle_window_fullscreen(state: &mut CreatorState, _a: &[String]) -> i32 {
    state.act(ArgAction::WindowStateFullscreen);
    0
}
pub fn arg_handle_window_maximized(state: &mut CreatorState, _a: &[String]) -> i32 {
    state.act(ArgAction::WindowStateMaximized);
    0
}
pub fn arg_handle_no_window_frame(state: &mut CreatorState, _a: &[String]) -> i32 {
    state.act(ArgAction::SetWindowFrame(false));
    0
}
pub fn arg_handle_no_window_focus(state: &mut CreatorState, _a: &[String]) -> i32 {
    state.act(ArgAction::SetWindowFocus(false));
    0
}
pub fn arg_handle_start_with_console(state: &mut CreatorState, _a: &[String]) -> i32 {
    state.act(ArgAction::SetStartWithConsole(true));
    0
}

/// Blend-file extension registration. On Linux the work is deferred
/// (it needs initialised sub-systems); on Windows/macOS it runs
/// immediately. Quiet + background mode either way.
fn extension_registration(
    state: &mut CreatorState,
    argv: &[String],
    handler: &'static str,
    register: bool,
    all_users: bool,
) -> i32 {
    state.quiet = true;
    state.act(ArgAction::SetQuiet(true));
    background_mode_set(state);
    let defer = !state.defs.win32 && !state.defs.apple;
    if defer && state.deferred.is_none() {
        state.deferred = Some(DeferredArg::setup(handler, argv.to_vec()));
        return (argv.len() - 1) as i32;
    }
    state.act(ArgAction::RegisterBlendExtension { register, all_users });
    if register {
        (argv.len() - 1) as i32
    } else {
        0
    }
}
pub fn arg_handle_register_extension(state: &mut CreatorState, argv: &[String]) -> i32 {
    extension_registration(state, argv, "arg_handle_register_extension", true, false)
}
pub fn arg_handle_register_extension_all(state: &mut CreatorState, argv: &[String]) -> i32 {
    extension_registration(state, argv, "arg_handle_register_extension_all", true, true)
}
pub fn arg_handle_unregister_extension(state: &mut CreatorState, argv: &[String]) -> i32 {
    extension_registration(state, argv, "arg_handle_unregister_extension", false, false)
}
pub fn arg_handle_unregister_extension_all(state: &mut CreatorState, argv: &[String]) -> i32 {
    extension_registration(state, argv, "arg_handle_unregister_extension_all", false, true)
}

pub fn arg_handle_qos_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(state, "\nError: '--qos' no args given.\n".into());
    }
    if !state.defs.win32 {
        state.error("\nError: '--qos' is Windows only.\n".into());
        return 1;
    }
    let level = argv[1].to_ascii_lowercase();
    if ["default", "high", "eco"].contains(&level.as_str()) {
        state.act(ArgAction::SetQos(level));
    } else {
        return invalid(state, format!("\nError: Invalid QoS level '--qos {}'.\n", argv[1]));
    }
    1
}

pub fn arg_handle_audio_disable(state: &mut CreatorState, _a: &[String]) -> i32 {
    state.act(ArgAction::ForceAudioDevice(Some("None".into())));
    0
}
pub fn arg_handle_audio_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        state.error("-setaudio requires one argument\n".into());
        state.act(ArgAction::Exit(1));
        return 0;
    }
    // `Default` unsets any forced device.
    let device = if argv[1] == "Default" { None } else { Some(argv[1].clone()) };
    state.act(ArgAction::ForceAudioDevice(device));
    1
}

// ---- Final-pass handlers (need a loaded scene unless noted) ----

fn no_scene(state: &mut CreatorState, arg_id: &str) -> i32 {
    state.error(format!("\nError: no blend loaded. cannot use '{arg_id}'.\n"));
    0
}

pub fn arg_handle_output_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(
            state,
            "\nError: you must specify a path after '-o  / --render-output'.\n".into(),
        );
    }
    match &mut state.scene {
        Some(scene) => {
            scene.render_output = argv[1].clone();
            state.act(ArgAction::TagSceneForEval);
        }
        None => state.error(
            "\nError: no blend loaded. cannot use '-o / --render-output'.\n".into(),
        ),
    }
    1
}

pub fn arg_handle_engine_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        state.error(
            "\nEngine not specified, give 'help' for a list of available engines.\n".into(),
        );
        return 0;
    }
    let mut engine = argv[1].clone();
    if engine == "help" {
        let mut listing = String::from("Blender Engine Listing:\n");
        for name in &state.engines {
            listing.push_str(&format!("\t{name}\n"));
        }
        state.act(ArgAction::PrintStdout(listing));
        state.act(ArgAction::Exit(0));
        return 1;
    }
    // Backwards compatibility alias.
    if engine == "BLENDER_EEVEE_NEXT" {
        engine = "BLENDER_EEVEE".into();
    }
    if state.scene.is_none() {
        state.error(
            "\nError: no blend loaded. order the arguments so '-E / --engine' is after a blend is loaded.\n"
                .into(),
        );
    } else if state.engines.contains(&engine) {
        if let Some(scene) = &mut state.scene {
            scene.engine = engine;
        }
        state.act(ArgAction::TagSceneForEval);
    } else {
        state.error(format!("\nError: engine not found '{engine}'\n"));
        state.act(ArgAction::Exit(1));
    }
    1
}

/// Render formats always available, plus those compiled in per build.
pub const IMAGE_FORMATS_BASE: [&str; 8] =
    ["TGA", "RAWTGA", "JPEG", "IRIS", "PNG", "BMP", "HDR", "TIFF"];
pub const IMAGE_FORMATS_OPTIONAL: [&str; 7] = [
    "OPEN_EXR",
    "OPEN_EXR_MULTILAYER",
    "FFMPEG",
    "CINEON",
    "DPX",
    "JP2",
    "WEBP",
];

pub fn arg_handle_image_type_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(
            state,
            "\nError: you must specify a format after '-F  / --render-format'.\n".into(),
        );
    }
    if state.scene.is_none() {
        state.error(
            "\nError: no blend loaded. order the arguments so '-F  / --render-format' is after the blend is loaded.\n"
                .into(),
        );
        return 1;
    }
    let format = argv[1].as_str();
    let known = IMAGE_FORMATS_BASE.contains(&format)
        || (IMAGE_FORMATS_OPTIONAL.contains(&format)
            && (format != "FFMPEG" || state.defs.with_ffmpeg));
    if known {
        if let Some(scene) = &mut state.scene {
            scene.image_format = format.into();
        }
        state.act(ArgAction::TagSceneForEval);
    } else {
        state.error(
            "\nError: Format from '-F / --render-format' not known or not compiled in this release.\n"
                .into(),
        );
    }
    1
}

pub fn arg_handle_threads_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(
            state,
            format!(
                "\nError: you must specify a number of threads in [0..{BLENDER_MAX_THREADS}] '-t / --threads'.\n"
            ),
        );
    }
    match parse_int_strict_range(&argv[1], 0, BLENDER_MAX_THREADS) {
        Ok(threads) => state.act(ArgAction::SetThreadsOverride(threads)),
        Err(err) => {
            return invalid(
                state,
                format!(
                    "\nError: {err} '-t / --threads {}', expected number in [0..{BLENDER_MAX_THREADS}].\n",
                    argv[1]
                ),
            )
        }
    }
    1
}

pub fn arg_handle_verbosity_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(state, "\nError: you must specify a verbosity level.\n".into());
    }
    match parse_int(&argv[1]) {
        Ok(level) => {
            if state.defs.with_libmv {
                state.act(ArgAction::SetVerbosity(level));
            }
        }
        Err(err) => {
            state.error(format!("\nError: {err} '--verbose {}'.\n", argv[1]));
        }
    }
    1
}

pub fn arg_handle_extension_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(state, "\nError: you must specify a path after '- '.\n".into());
    }
    if state.scene.is_none() {
        state.error(
            "\nError: no blend loaded. order the arguments so '-o ' is after '-x '.\n".into(),
        );
        return 1;
    }
    match argv[1].chars().next() {
        Some('0') => {
            if let Some(scene) = &mut state.scene {
                scene.use_extension = false;
            }
            state.act(ArgAction::TagSceneForEval);
        }
        Some('1') => {
            if let Some(scene) = &mut state.scene {
                scene.use_extension = true;
            }
            state.act(ArgAction::TagSceneForEval);
        }
        _ => state.error(
            "\nError: Use '-x 1 / -x 0' To set the extension option or '--use-extension'\n".into(),
        ),
    }
    1
}

fn add_log_render_filter(state: &mut CreatorState) {
    state.act(ArgAction::LogFilterInclude("render.*".into()));
}

/// Expand parsed frame ranges into the exact frame list to render,
/// warning about (and skipping) negative ranges. Ranges render one
/// frame at a time upstream, for exact equivalence with passing
/// multiple frames.
pub fn expand_frame_ranges(
    ranges: &[[i32; 2]],
    arg_id: &str,
    arg_value: &str,
) -> (Vec<i32>, Vec<String>) {
    let mut frames = Vec::new();
    let mut warnings = Vec::new();
    for [start, end] in ranges {
        if start > end {
            warnings.push(format!("\nWarning: negative range ignored '{arg_id} {arg_value}'.\n"));
            continue;
        }
        frames.extend(*start..=*end);
    }
    (frames, warnings)
}

pub fn arg_handle_render_frame(state: &mut CreatorState, argv: &[String]) -> i32 {
    let arg_id = "-f / --render-frame";
    let (sfra, efra, step) = match &state.scene {
        Some(scene) => (scene.sfra, scene.efra, scene.frame_step),
        None => return no_scene(state, arg_id),
    };
    add_log_render_filter(state);
    if argv.len() < 2 {
        return missing(state, format!("\nError: frame number must follow '{arg_id}'.\n"));
    }
    let ranges =
        match parse_int_range_relative_clamp_n(&argv[1], sfra, efra, MINAFRAME, MAXFRAME) {
            Ok(ranges) => ranges,
            Err(err) => {
                return invalid(state, format!("\nError: {err} '{arg_id} {}'.\n", argv[1]))
            }
        };
    if !state.disable_save_output_allowed || !state.rendering_allowed {
        return 1;
    }
    let (frames, warnings) = expand_frame_ranges(&ranges, arg_id, &argv[1]);
    for warning in warnings {
        state.error(warning);
    }
    state.act(ArgAction::RenderFrames { frames, frame_step: step });
    1
}

pub fn arg_handle_render_animation(state: &mut CreatorState, _argv: &[String]) -> i32 {
    let (sfra, efra, step) = match &state.scene {
        Some(scene) => (scene.sfra, scene.efra, scene.frame_step),
        None => {
            state.error("\nError: no blend loaded. cannot use '-a'.\n".into());
            return 0;
        }
    };
    add_log_render_filter(state);
    if state.disable_save_output_allowed && state.rendering_allowed {
        state.act(ArgAction::RenderAnimation { start: sfra, end: efra, frame_step: step });
    }
    0
}

pub fn arg_handle_scene_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(state, "\nError: Scene name must follow '-S / --scene'.\n".into());
    }
    if state.scene_names.contains(&argv[1]) {
        if let Some(scene) = &mut state.scene {
            scene.name = argv[1].clone();
        }
        state.act(ArgAction::SetActiveScene(argv[1].clone()));
    }
    1
}

fn frame_bound_set(state: &mut CreatorState, argv: &[String], is_start: bool) -> i32 {
    let arg_id = if is_start { "-s / --frame-start" } else { "-e / --frame-end" };
    let current = match &state.scene {
        Some(scene) => {
            if is_start {
                scene.sfra
            } else {
                scene.efra
            }
        }
        None => return no_scene(state, arg_id),
    };
    if argv.len() < 2 {
        return missing(state, format!("\nError: frame number must follow '{arg_id}'.\n"));
    }
    // Relative to the bound itself; `-1` means the bound's own frame
    // via neg = current - 1.
    match parse_int_relative_clamp(&argv[1], current, current - 1, MINAFRAME, MAXFRAME) {
        Ok(value) => {
            if let Some(scene) = &mut state.scene {
                if is_start {
                    scene.sfra = value;
                } else {
                    scene.efra = value;
                }
            }
            state.act(ArgAction::TagSceneForEval);
        }
        Err(err) => state.error(format!("\nError: {err} '{arg_id} {}'.\n", argv[1])),
    }
    1
}
pub fn arg_handle_frame_start_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    frame_bound_set(state, argv, true)
}
pub fn arg_handle_frame_end_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    frame_bound_set(state, argv, false)
}

pub fn arg_handle_frame_skip_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    let arg_id = "-j / --frame-jump";
    if state.scene.is_none() {
        return no_scene(state, arg_id);
    }
    if argv.len() < 2 {
        return missing(
            state,
            format!("\nError: number of frames to step must follow '{arg_id}'.\n"),
        );
    }
    match parse_int_clamp(&argv[1], 1, MAXFRAME) {
        Ok(step) => {
            if let Some(scene) = &mut state.scene {
                scene.frame_step = step;
            }
            state.act(ArgAction::TagSceneForEval);
        }
        Err(err) => state.error(format!("\nError: {err} '{arg_id} {}'.\n", argv[1])),
    }
    1
}

/// Python script handlers share the failure rule: when the script
/// fails and `--python-exit-code` set a non-zero code, exit with it.
/// `script_ok` is supplied by the Python sub-system stand-in.
fn python_result(
    state: &mut CreatorState,
    script_ok: bool,
    what: &str,
    subject: &str,
) -> i32 {
    if !state.defs.with_python {
        state.error("This Blender was built without Python support\n".into());
        return 1;
    }
    if !script_ok && state.python_exit_code != 0 {
        state.error(format!("\nError: script failed, {what}: '{subject}', exiting.\n"));
        let code = i32::from(state.python_exit_code);
        state.act(ArgAction::Exit(code));
    }
    1
}

pub fn arg_handle_python_file_run(state: &mut CreatorState, argv: &[String], ok: bool) -> i32 {
    if argv.len() < 2 {
        return missing(
            state,
            format!("\nError: you must specify a filepath after '{}'.\n", argv[0]),
        );
    }
    if state.defs.with_python {
        state.act(ArgAction::RunPythonFile(argv[1].clone()));
    }
    python_result(state, ok, "file", &argv[1].clone())
}

pub fn arg_handle_python_text_run(
    state: &mut CreatorState,
    argv: &[String],
    text_exists: bool,
    ok: bool,
) -> i32 {
    if argv.len() < 2 {
        return missing(
            state,
            format!("\nError: you must specify a text block after '{}'.\n", argv[0]),
        );
    }
    let mut script_ok = ok;
    if state.defs.with_python {
        if text_exists {
            state.act(ArgAction::RunPythonText(argv[1].clone()));
        } else {
            state.error(format!("\nError: text block not found {}.\n", argv[1]));
            script_ok = false;
        }
    }
    python_result(state, script_ok, "text", &argv[1].clone())
}

pub fn arg_handle_python_expr_run(state: &mut CreatorState, argv: &[String], ok: bool) -> i32 {
    if argv.len() < 2 {
        return missing(
            state,
            format!("\nError: you must specify a Python expression after '{}'.\n", argv[0]),
        );
    }
    if state.defs.with_python {
        state.act(ArgAction::RunPythonExpr(argv[1].clone()));
    }
    python_result(state, ok, "expr", &argv[1].clone())
}

pub fn arg_handle_python_console_run(state: &mut CreatorState, _argv: &[String]) -> i32 {
    if state.defs.with_python {
        state.act(ArgAction::RunPythonConsole);
    } else {
        state.error("This Blender was built without python support\n".into());
    }
    0
}

pub fn arg_handle_python_exit_code_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(
            state,
            "\nError: you must specify an exit code number '--python-exit-code'.\n".into(),
        );
    }
    match parse_int_strict_range(&argv[1], 0, 255) {
        Ok(code) => state.python_exit_code = code as u8,
        Err(err) => {
            return invalid(
                state,
                format!(
                    "\nError: {err} '--python-exit-code {}', expected number in [0..255].\n",
                    argv[1]
                ),
            )
        }
    }
    1
}

pub fn arg_handle_python_use_system_env_set(state: &mut CreatorState, _a: &[String]) -> i32 {
    if state.defs.with_python {
        state.act(ArgAction::PythonUseSystemEnv);
    }
    0
}
pub fn arg_handle_python_use_user_env_set(state: &mut CreatorState, _a: &[String]) -> i32 {
    if state.defs.with_python {
        state.act(ArgAction::PythonUseUserEnv);
    }
    0
}

pub fn arg_handle_addons_set(state: &mut CreatorState, argv: &[String]) -> i32 {
    if argv.len() < 2 {
        return missing(
            state,
            "\nError: you must specify a comma separated list after '--addons'.\n".into(),
        );
    }
    if state.defs.with_python {
        state.act(ArgAction::SetAddons(argv[1].clone()));
    }
    1
}

pub fn arg_handle_profile_gpu_set(state: &mut CreatorState, _a: &[String]) -> i32 {
    state.profile_gpu = true;
    0
}

// ---------------------------------------------------------------------
// Loading files (fallback for unrecognised arguments)
// ---------------------------------------------------------------------

/// File-system facts about the path being loaded, supplied by caller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoadFileFacts {
    pub is_directory: bool,
    pub exists: bool,
    pub has_blend_extension: bool,
    pub load_succeeds: bool,
}

/// `handle_load_file` decision logic. On success in background mode
/// the context window is cleared so the scene comes from the file.
/// Failure in background mode sets the break flag and stops argument
/// processing; failure in GUI mode may fall back to an empty file
/// (new-file behaviour) unless the path is an existing blend file,
/// where silently treating it as new could cause data loss on save.
pub fn handle_load_file(
    state: &mut CreatorState,
    filepath: &str,
    load_empty_file: bool,
    facts: LoadFileFacts,
) -> bool {
    if facts.is_directory {
        state.act(ArgAction::LoadProjectDirectory(filepath.into()));
    } else {
        state.act(ArgAction::LoadBlendFile(filepath.into()));
    }
    state.act(ArgAction::MoveReportsToWindowManager);
    if facts.load_succeeds {
        if state.background {
            state.act(ArgAction::ClearContextWindow);
        }
        return true;
    }
    if state.background {
        state.is_break = true;
        return false;
    }
    if facts.is_directory {
        return false;
    }
    let generic_error = if !load_empty_file {
        true
    } else if !facts.has_blend_extension {
        // Non-blend file: continue with a warning state.
        state.main_is_read_invalid = true;
        return true;
    } else {
        facts.exists
    };
    if generic_error {
        state.error(format!("Error: file could not be loaded, exiting! {filepath}\n"));
        state.act(ArgAction::Exit(1));
        return false;
    }
    // Behave as if loaded: saving will write to this path.
    state.main_filepath = filepath.into();
    state.act(ArgAction::PrintStdout(format!(
        "... opened default scene instead; saving will write to: {filepath}\n"
    )));
    true
}

/// Fallback handler: anything unparsed is assumed to be a blend file
/// (with a warning when it looks like an unknown argument).
pub fn main_args_handle_load_file(
    state: &mut CreatorState,
    argv: &[String],
    facts: LoadFileFacts,
) -> i32 {
    let filepath = &argv[0];
    if filepath.starts_with('-') {
        state.error(format!("unknown argument, loading as file: {filepath}\n"));
    }
    if handle_load_file(state, filepath, true, facts) {
        0
    } else {
        -1
    }
}

pub fn arg_handle_load_last_file(state: &mut CreatorState, facts: LoadFileFacts) -> i32 {
    match state.recent_files.first().cloned() {
        None => {
            state.error(
                "Warning: no recent files known, opening default startup file instead.\n".into(),
            );
            -1
        }
        Some(path) => {
            if handle_load_file(state, &path, false, facts) {
                0
            } else {
                -1
            }
        }
    }
}

// ---------------------------------------------------------------------
// Argument definition table (main_args_setup)
// ---------------------------------------------------------------------

/// Build condition under which an argument is registered. With
/// `all = true` (documentation) every argument is registered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgCondition {
    Always,
    WithFfmpeg,
    WithFreestyle,
    WithLibmv,
    WithCycles,
    WithOpenGlBackend,
    WithRenderdoc,
    WithXrOpenxr,
}

impl ArgCondition {
    pub fn satisfied(self, defs: &BuildDefs, all: bool) -> bool {
        all || match self {
            ArgCondition::Always => true,
            ArgCondition::WithFfmpeg => defs.with_ffmpeg,
            ArgCondition::WithFreestyle => defs.with_freestyle,
            ArgCondition::WithLibmv => defs.with_libmv,
            ArgCondition::WithCycles => defs.with_cycles,
            ArgCondition::WithOpenGlBackend => defs.with_opengl_backend,
            ArgCondition::WithRenderdoc => defs.with_renderdoc,
            ArgCondition::WithXrOpenxr => defs.with_xr_openxr,
        }
    }
}

/// One registered argument: forms, pass, handler, help doc, build
/// condition, and the handler's data payload (debug flag name or
/// boolean variant selector) where the original passes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArgDef {
    pub short: Option<&'static str>,
    pub long: Option<&'static str>,
    pub pass: i32,
    pub handler: &'static str,
    pub doc: &'static str,
    pub condition: ArgCondition,
    pub data: &'static str,
}

const fn arg(
    short: Option<&'static str>,
    long: Option<&'static str>,
    pass: i32,
    handler: &'static str,
    doc: &'static str,
) -> ArgDef {
    ArgDef { short, long, pass, handler, doc, condition: ArgCondition::Always, data: "" }
}
const fn arg_cond(
    long: &'static str,
    pass: i32,
    handler: &'static str,
    doc: &'static str,
    condition: ArgCondition,
) -> ArgDef {
    ArgDef { short: None, long: Some(long), pass, handler, doc, condition, data: "" }
}
const fn arg_data(
    short: Option<&'static str>,
    long: Option<&'static str>,
    pass: i32,
    handler: &'static str,
    doc: &'static str,
    data: &'static str,
) -> ArgDef {
    ArgDef { short, long, pass, handler, doc, condition: ArgCondition::Always, data }
}
const fn debug_flag(long: &'static str, flag: &'static str, doc: &'static str) -> ArgDef {
    arg_data(None, Some(long), ARG_PASS_SETTINGS, "arg_handle_debug_mode_generic_set", doc, flag)
}

/// Every argument `main_args_setup` registers, in registration order.
/// Doc strings are the help text (first line is the value placeholder
/// where the argument takes one, as upstream).
pub const ARG_DEFS: &[ArgDef] = &[
    // End of option processing, recognised in every pass.
    arg(Some("--"), None, -1, "arg_handle_arguments_end",
        "\n\tEnd option processing, following arguments passed unchanged. Access via Python's 'sys.argv'."),
    // Pass 1: environment setup.
    arg(None, Some("--python-use-system-env"), 1, "arg_handle_python_use_system_env_set",
        "\n\tAllow Python to use system environment variables such as 'PYTHONPATH'.\n\tThis also enables user environment, see: '--python-use-user-env'."),
    arg(None, Some("--python-use-user-env"), 1, "arg_handle_python_use_user_env_set",
        "\n\tAllow Python to use user's site-packages directory.\n\tThis disables full isolation for the Python environment."),
    arg(None, Some("--env-system-datafiles"), 1, "arg_handle_env_system_set",
        "\n\tSet the BLENDER_SYSTEM_DATAFILES environment variable."),
    arg(None, Some("--env-system-scripts"), 1, "arg_handle_env_system_set",
        "\n\tSet the BLENDER_SYSTEM_SCRIPTS environment variable."),
    arg(None, Some("--env-system-python"), 1, "arg_handle_env_system_set",
        "\n\tSet the BLENDER_SYSTEM_PYTHON environment variable."),
    arg(None, Some("--env-system-extensions"), 1, "arg_handle_env_system_set",
        "\n\tSet the BLENDER_SYSTEM_EXTENSIONS environment variable."),
    arg(Some("-t"), Some("--threads"), 1, "arg_handle_threads_set",
        "<threads>\n\tUse amount of <threads> for rendering and other operations\n\t[1-1024], 0 to use the system's processor count."),
    arg(None, Some("--log"), 1, "arg_handle_log_set",
        "<match>\n\tEnable logging categories, taking a single comma separated argument.\n\n\t--log \"*\": log everything\n\t--log \"event\": logs every category starting with 'event'.\n\t--log \"render,cycles\": log both render and cycles messages.\n\t--log \"*mesh*\": log every category containing 'mesh' sub-string.\n\t--log \"*,^operator\": log everything except operators, with '^prefix' to exclude."),
    arg(None, Some("--log-level"), 1, "arg_handle_log_level_set",
        "<level>\n\tSet the logging verbosity level.\n\n\tfatal: Fatal errors only\n\terror: Errors only\n\twarning: Warnings\n\tinfo: Information about devices, files, configuration, operations\n\tdebug: Verbose messages for developers\n\ttrace: Very verbose code execution tracing"),
    arg(None, Some("--log-show-source"), 1, "arg_handle_log_show_source_set",
        "\n\tShow source file and function name in output."),
    arg(None, Some("--log-show-backtrace"), 1, "arg_handle_log_show_backtrace_set",
        "\n\tShow a back trace for each log message (debug builds only)."),
    arg(None, Some("--log-show-memory"), 1, "arg_handle_log_show_memory_set",
        "\n\tShow memory usage for each log message."),
    arg(None, Some("--log-file"), 1, "arg_handle_log_file_set",
        "<filepath>\n\tSet a file to output the log to."),
    arg(None, Some("--gpu-backend"), 1, "arg_handle_gpu_backend_set",
        "\n\tForce to use a specific GPU backend. Valid options: 'vulkan', 'metal', 'opengl'."),
    arg(None, Some("--gpu-device"), 1, "arg_handle_gpu_device_set",
        "<device>\n\tSelect a specific GPU device, overriding the GPU device from user preferences for this\n\trun only. Accepted forms:\n\n\t* '<vendor-hex>/<device-hex>/<index-hex>' (matches the identifier used in user\n\t  preferences, with vendor PCI ID, device PCI ID and enumeration index all hex-encoded).\n\t* '<index>' (no slashes) picks the Nth supported device by enumeration order, decimal.\n\t* 'help' prints supported Vulkan devices and exits.\n\n\tOnly used with the Vulkan backend. Other backends print a warning and ignore this option.\n\tIf the requested Vulkan device is unavailable, Blender falls back to the saved GPU\n\tpreference unless '--gpu-device-no-fallback' is also set."),
    arg_data(None, Some("--gpu-device-no-fallback"), 1, "arg_handle_debug_mode_generic_set",
        "\n\tFail instead of falling back when '--gpu-device' does not match a usable Vulkan device.",
        "G_DEBUG_GPU_DEVICE_NO_FALLBACK"),
    arg_data(None, Some("--debug-gpu-backend-no-fallback"), 1, "arg_handle_debug_mode_generic_set",
        "\n\tFail instead of falling back to another GPU backend when the selected one is not supported.\n\tSkips the GPU backend support check.",
        "G_DEBUG_GPU_BACKEND_NO_FALLBACK"),
    arg(None, Some("--gpu-vsync"), 1, "arg_handle_gpu_vsync_set",
        "\n\tSet the VSync.\n\tValid options are: 'on', 'off' & 'auto' for adaptive sync.\n\n\t* The default settings depend on the GPU driver.\n\t* Disabling VSync can be useful for testing performance.\n\t* 'auto' is only supported by the OpenGL backend."),
    arg_cond("--gpu-compilation-subprocesses", 1, "arg_handle_gpu_compilation_subprocesses_set",
        "\n\tOverride the Max Compilation Subprocesses setting (OpenGL only).",
        ArgCondition::WithOpenGlBackend),
    arg(None, Some("--profile-gpu"), 1, "arg_handle_profile_gpu_set",
        "\n\tEnable CPU & GPU performance profiling for GPU debug groups\n\t(Outputs a profile.json file in the Trace Event Format to the current directory)"),
    // Pass 2: background mode & settings.
    arg(Some("-h"), Some("--help"), 2, "arg_handle_print_help",
        "\n\tPrint this help text and exit."),
    arg(Some("/?"), None, 2, "arg_handle_print_help",
        "\n\tPrint this help text and exit (Windows only)."),
    arg(Some("-v"), Some("--version"), 2, "arg_handle_print_version",
        "\n\tPrint Blender version and exit."),
    arg(None, Some("--log-list-categories"), 2, "arg_handle_list_clog_cats",
        "\n\tList all available logging categories for '--log', and exit."),
    arg_data(Some("-y"), Some("--enable-autoexec"), 2, "arg_handle_python_set",
        "\n\tEnable automatic Python script execution.", "true"),
    arg_data(Some("-Y"), Some("--disable-autoexec"), 2, "arg_handle_python_set",
        "\n\tDisable automatic Python script execution (Python-drivers & startup scripts), (default).", "false"),
    arg_data(None, Some("--offline-mode"), 2, "arg_handle_internet_allow_set",
        "\n\tDisallow internet access, overriding the preference.", "false"),
    arg_data(None, Some("--online-mode"), 2, "arg_handle_internet_allow_set",
        "\n\tAllow internet access, overriding the preference.", "true"),
    arg(None, Some("--console-crash-handler"), 2, "arg_handle_crash_handler_console",
        "\n\tUse the console to report crashes."),
    arg(None, Some("--disable-crash-handler"), 2, "arg_handle_crash_handler_disable",
        "\n\tDisable the crash handler."),
    arg(None, Some("--disable-abort-handler"), 2, "arg_handle_abort_handler_disable",
        "\n\tDisable the abort handler."),
    arg(Some("-q"), Some("--quiet"), 2, "arg_handle_quiet_set",
        "\n\tSuppress status printing (warnings & errors are still printed)."),
    arg(Some("-b"), Some("--background"), 2, "arg_handle_background_mode_set",
        "\n\tRun in background (often used for UI-less rendering).\n\n\tThe audio device is disabled in background-mode by default\n\tand can be re-enabled by passing in '-setaudio Default' afterwards."),
    arg(Some("-c"), Some("--command"), 2, "arg_handle_command_set",
        "<command>\n\tRun a command which consumes all remaining arguments.\n\tUse '-c help' to list all other commands.\n\tPass '--help' after the command to see its help text.\n\n\tThis implies '--background' mode."),
    arg(None, Some("--qos"), 2, "arg_handle_qos_set",
        "<level>\n\tSet the Quality of Service (QoS) mode for hybrid CPU architectures (Windows only).\n\n\tdefault: Uses the default behavior of the OS.\n\thigh: Always makes use of performance cores.\n\teco: Schedules Blender threads exclusively to efficiency cores."),
    arg(None, Some("--disable-depsgraph-on-file-load"), 2, "arg_handle_disable_depsgraph_on_file_load",
        "\n\tBackground mode: Do not systematically build and evaluate ViewLayers' dependency graphs\n\twhen loading a blend-file in background mode ('-b' or '-c' options).\n\n\tScripts requiring evaluated data then need to explicitly ensure that\n\tan evaluated depsgraph is available\n\t(e.g. by calling 'depsgraph = context.evaluated_depsgraph_get()').\n\n\tNOTE: this is a temporary option, in the future depsgraph will never be\n\tautomatically generated on file load in background mode."),
    arg(None, Some("--disable-liboverride-auto-resync"), 2, "arg_handle_disable_liboverride_auto_resync",
        "\n\tDo not perform library override automatic resync when loading a new blend-file.\n\n\tNOTE: this is an alternative way to get the same effect as when setting the\n\t'No Override Auto Resync' User Preferences Debug option."),
    arg(Some("-a"), None, 2, "arg_handle_playback_mode",
        "<options> <file(s)>\n\tInstead of showing Blender's user interface, this runs Blender as an animation player,\n\tto view movies and image sequences rendered in Blender (ignored if '-b' is set).\n\n\tPlayback Arguments:\n\n\t-p <sx> <sy>\n\t\tOpen with lower left corner at <sx>, <sy>.\n\t-m\n\t\tRead from disk (Do not buffer).\n\t-f <fps> <fps_base>\n\t\tSpecify FPS to start with.\n\t-j <frame>\n\t\tSet frame step to <frame>.\n\t-s <frame>\n\t\tPlay from <frame>.\n\t-e <frame>\n\t\tPlay until <frame>.\n\t-c <cache_memory>\n\t\tAmount of memory in megabytes to allow for caching images during playback.\n\t\tZero disables (clamping to a fixed number of frames instead)."),
    arg(Some("-d"), Some("--debug"), 2, "arg_handle_debug_mode_set",
        "\n\tTurn debugging on.\n\n\t* Enables memory error detection\n\t* Disables mouse grab (to interact with a debugger in some cases)\n\t* Keeps Python's 'sys.stdin' rather than setting it to None"),
    arg_cond("--debug-ffmpeg", 2, "arg_handle_debug_mode_ffmpeg",
        "\n\tEnable debug messages from FFmpeg video input and output.", ArgCondition::WithFfmpeg),
    ArgDef { short: None, long: Some("--debug-freestyle"), pass: 2,
        handler: "arg_handle_debug_mode_generic_set",
        doc: "\n\tEnable debug messages for Freestyle.",
        condition: ArgCondition::WithFreestyle, data: "G_DEBUG_FREESTYLE" },
    debug_flag("--debug-python", "G_DEBUG_PYTHON", "\n\tEnable debug messages for Python."),
    debug_flag("--debug-events", "G_DEBUG_EVENTS", "\n\tEnable debug messages for the event system."),
    debug_flag("--debug-handlers", "G_DEBUG_HANDLERS", "\n\tEnable debug messages for event handling."),
    debug_flag("--debug-wm", "G_DEBUG_WM",
        "\n\tEnable debug messages for the window manager, shows all operators in search, shows keymap errors."),
    ArgDef { short: None, long: Some("--debug-xr"), pass: 2,
        handler: "arg_handle_debug_mode_generic_set",
        doc: "\n\tEnable debug messages for virtual reality contexts.\n\tEnables the OpenXR API validation layer, (OpenXR) debug messages and general information prints.",
        condition: ArgCondition::WithXrOpenxr, data: "G_DEBUG_XR" },
    ArgDef { short: None, long: Some("--debug-xr-time"), pass: 2,
        handler: "arg_handle_debug_mode_generic_set",
        doc: "\n\tEnable debug messages for virtual reality frame rendering times.",
        condition: ArgCondition::WithXrOpenxr, data: "G_DEBUG_XR_TIME" },
    debug_flag("--debug-ghost", "G_DEBUG_GHOST", "\n\tEnable debug messages for Ghost (Linux only)."),
    debug_flag("--debug-wintab", "G_DEBUG_WINTAB", "\n\tEnable debug messages for Wintab."),
    arg(None, Some("--debug-all"), 2, "arg_handle_debug_mode_all",
        "\n\tEnable all debug messages."),
    arg(None, Some("--debug-io"), 2, "arg_handle_debug_mode_io",
        "\n\tEnable debug messages for I/O."),
    arg(None, Some("--debug-fpe"), 2, "arg_handle_debug_fpe_set",
        "\n\tEnable floating-point exceptions."),
    arg_cond("--debug-libmv", 2, "arg_handle_debug_mode_libmv",
        "\n\tEnable debug messages from libmv library.", ArgCondition::WithLibmv),
    arg_cond("--debug-cycles", 2, "arg_handle_debug_mode_cycles",
        "\n\tEnable debug messages from Cycles.", ArgCondition::WithCycles),
    arg(None, Some("--debug-memory"), 2, "arg_handle_debug_mode_memory_set",
        "\n\tEnable fully guarded memory allocation and debugging."),
    arg(None, Some("--debug-value"), 2, "arg_handle_debug_value_set",
        "<value>\n\tSet debug value of <value> on startup."),
    debug_flag("--debug-jobs", "G_DEBUG_JOBS", "\n\tEnable time profiling for background jobs."),
    arg(None, Some("--debug-gpu"), 2, "arg_handle_debug_gpu_set",
        "\n\tEnable GPU debug context and information for OpenGL 4.3+."),
    arg(None, Some("--debug-gpu-compile-shaders"), 2, "arg_handle_debug_gpu_compile_shaders_set",
        "\n\tCompile all statically defined shaders to test platform compatibility."),
    arg(None, Some("--debug-gpu-no-texture-pool"), 2, "arg_handle_debug_gpu_no_texture_pool_set",
        "\n\tDisable memory aliasing optimizations in the GPU texture pool."),
    arg(None, Some("--debug-gpu-scope-capture"), 2, "arg_handle_debug_gpu_scope_capture_set",
        "\n\tCapture the GPU commands issued inside the given scope name."),
    arg(None, Some("--debug-gpu-shader-source"), 2, "arg_handle_debug_gpu_shader_source",
        "\n\tSave the compiled GPU shader source code for the given shader name.\n\tThe given name can contain leading or trailing wildcard \"*\" to match multiple shaders.\n\tFiles are saved in the current working directory inside a directory named \"Shaders\"."),
    arg(None, Some("--debug-gpu-shader-no-preprocessor"), 2, "arg_handle_debug_gpu_shader_no_preprocessor",
        "\n\tSkip preprocessor pass and rely on driver or shader compiler preprocessor instead.\n\tAlso disable dead code elimination."),
    arg(None, Some("--debug-gpu-shader-no-dce"), 2, "arg_handle_debug_gpu_shader_no_dce",
        "\n\tSkip dead code elimination pass."),
    arg_cond("--debug-gpu-renderdoc", 2, "arg_handle_debug_gpu_renderdoc_set",
        "\n\tEnable RenderDoc integration for GPU frame grabbing and debugging.",
        ArgCondition::WithRenderdoc),
    arg(None, Some("--debug-gpu-shader-debug-info"), 2, "arg_handle_debug_gpu_shader_debug_info_set",
        "\n\tEnable shader debug info generation (Vulkan only)."),
    debug_flag("--debug-depsgraph", "G_DEBUG_DEPSGRAPH",
        "\n\tEnable all debug messages from dependency graph."),
    debug_flag("--debug-depsgraph-build", "G_DEBUG_DEPSGRAPH_BUILD",
        "\n\tEnable debug messages from dependency graph related on graph construction."),
    debug_flag("--debug-depsgraph-eval", "G_DEBUG_DEPSGRAPH_EVAL",
        "\n\tEnable debug messages from dependency graph related on evaluation."),
    debug_flag("--debug-depsgraph-tag", "G_DEBUG_DEPSGRAPH_TAG",
        "\n\tEnable debug messages from dependency graph related on tagging."),
    debug_flag("--debug-depsgraph-time", "G_DEBUG_DEPSGRAPH_TIME",
        "\n\tEnable debug messages from dependency graph related on timing."),
    debug_flag("--debug-depsgraph-no-threads", "G_DEBUG_DEPSGRAPH_NO_THREADS",
        "\n\tSwitch dependency graph to a single threaded evaluation."),
    debug_flag("--debug-depsgraph-pretty", "G_DEBUG_DEPSGRAPH_PRETTY",
        "\n\tEnable colors for dependency graph debug messages."),
    debug_flag("--debug-depsgraph-uid", "G_DEBUG_DEPSGRAPH_UID",
        "\n\tVerify validity of session-wide identifiers assigned to ID data-blocks."),
    debug_flag("--debug-gpu-force-workarounds", "G_DEBUG_GPU_FORCE_WORKAROUNDS",
        "\n\tEnable workarounds for typical GPU issues and disable all GPU extensions."),
    debug_flag("--debug-gpu-no-hw-raytracing", "G_DEBUG_GPU_NO_HW_RAYTRACING",
        "\n\tForce disable hardware raytracing support (Vulkan only)."),
    arg(None, Some("--debug-exit-on-error"), 2, "arg_handle_debug_exit_on_error",
        "\n\tImmediately exit when internal errors are detected."),
    arg(None, Some("--verbose"), 2, "arg_handle_verbosity_set",
        "<verbose>\n\tSet the logging verbosity level for debug messages that support it."),
    arg(None, Some("--app-template"), 2, "arg_handle_app_template",
        "<template>\n\tSet the application template (matching the directory name), use 'default' for none."),
    arg(Some("-X"), Some("--factory-startup"), 2, "arg_handle_factory_startup_set",
        "\n\tSkip reading the 'startup.blend' in the user's home directory."),
    arg(None, Some("--enable-event-simulate"), 2, "arg_handle_enable_event_simulate",
        "\n\tEnable event simulation testing feature 'bpy.types.Window.event_simulate'."),
    // Pass 3: window settings.
    arg(Some("-p"), Some("--window-geometry"), 3, "arg_handle_window_geometry",
        "<sx> <sy> <w> <h>\n\tOpen with lower left corner at <sx>, <sy> and width and height as <w>, <h>."),
    arg(Some("-w"), Some("--window-border"), 3, "arg_handle_window_border",
        "\n\tForce opening with borders, in a normal (non maximized) state."),
    arg(Some("-W"), Some("--window-fullscreen"), 3, "arg_handle_window_fullscreen",
        "\n\tForce opening full-screen."),
    arg(Some("-M"), Some("--window-maximized"), 3, "arg_handle_window_maximized",
        "\n\tForce opening maximized."),
    arg(None, Some("--no-window-frame"), 3, "arg_handle_no_window_frame",
        "\n\tDisable all window decorations (Linux only)."),
    arg(None, Some("--no-window-focus"), 3, "arg_handle_no_window_focus",
        "\n\tOpen behind other windows and without taking focus."),
    arg(Some("-con"), Some("--start-console"), 3, "arg_handle_start_with_console",
        "\n\tStart with the console window open (ignored if '-b' is set), (Windows only)."),
    arg(Some("-r"), Some("--register"), 3, "arg_handle_register_extension",
        "\n\tRegister blend-file extension for current user, then exit (Windows & Linux only)."),
    arg(None, Some("--register-allusers"), 3, "arg_handle_register_extension_all",
        "\n\tRegister blend-file extension for all users, then exit (Windows & Linux only)."),
    arg(None, Some("--unregister"), 3, "arg_handle_unregister_extension",
        "\n\tUnregister blend-file extension for current user, then exit (Windows & Linux only)."),
    arg(None, Some("--unregister-allusers"), 3, "arg_handle_unregister_extension_all",
        "\n\tUnregister blend-file extension for all users, then exit (Windows & Linux only)."),
    arg(None, Some("--no-native-pixels"), 3, "arg_handle_native_pixels_set",
        "\n\tDo not use native pixel size, for high resolution displays (MacBook 'Retina')."),
    // Pass 4: forced settings (audio).
    arg(Some("-noaudio"), None, 4, "arg_handle_audio_disable",
        "\n\tForce sound system to None."),
    arg(Some("-setaudio"), None, 4, "arg_handle_audio_set",
        "\n\tForce sound system to a specific device.\n\t'None' 'Default' 'SDL' 'OpenAL' 'CoreAudio' 'JACK' 'PulseAudio' 'WASAPI'."),
    // Pass 5: actions.
    arg(Some("-f"), Some("--render-frame"), 5, "arg_handle_render_frame",
        "<frame>\n\tRender frame <frame> and save it.\n\n\t* +<frame> start frame relative, -<frame> end frame relative.\n\t* A comma separated list of frames can also be used (no spaces).\n\t* A range of frames can be expressed using '..' separator between the first and last frames (inclusive).\n"),
    arg(Some("-a"), Some("--render-anim"), 5, "arg_handle_render_animation",
        "\n\tRender frames from start to end (inclusive)."),
    arg(Some("-S"), Some("--scene"), 5, "arg_handle_scene_set",
        "<name>\n\tSet the active scene <name> for rendering."),
    arg(Some("-s"), Some("--frame-start"), 5, "arg_handle_frame_start_set",
        "<frame>\n\tSet start to frame <frame>, supports +/- for relative frames too."),
    arg(Some("-e"), Some("--frame-end"), 5, "arg_handle_frame_end_set",
        "<frame>\n\tSet end to frame <frame>, supports +/- for relative frames too."),
    arg(Some("-j"), Some("--frame-jump"), 5, "arg_handle_frame_skip_set",
        "<frames>\n\tSet number of frames to step forward after each rendered frame."),
    arg(Some("-P"), Some("--python"), 5, "arg_handle_python_file_run",
        "<filepath>\n\tRun the given Python script file."),
    arg(None, Some("--python-text"), 5, "arg_handle_python_text_run",
        "<name>\n\tRun the given Python script text block."),
    arg(None, Some("--python-expr"), 5, "arg_handle_python_expr_run",
        "<expression>\n\tRun the given expression as a Python script.\n\n\tThe expression may be a complete multi-line script;\n\tyou are limited only by the platform's maximum argument length."),
    arg(None, Some("--python-console"), 5, "arg_handle_python_console_run",
        "\n\tRun Blender with an interactive console."),
    arg(None, Some("--python-exit-code"), 5, "arg_handle_python_exit_code_set",
        "<code>\n\tSet the exit-code in [0..255] to exit if a Python exception is raised\n\t(only for scripts executed from the command line), zero disables."),
    arg(None, Some("--addons"), 5, "arg_handle_addons_set",
        "<addon(s)>\n\tComma separated list (no spaces) of add-ons to enable in addition to any default add-ons."),
    arg(Some("-o"), Some("--render-output"), 5, "arg_handle_output_set",
        "<path>\n\tSet the render path and file name.\n\tUse '//' at the start of the path to render relative to the blend-file.\n\n\tYou can use path templating features such as '{blend_name}' in the path.\n\tSee Blender's documentation on path templates for more details.\n\n\tThe '#' characters are replaced by the frame number, and used to define zero padding.\n\n\t* 'animation_##_test.png' becomes 'animation_01_test.png'\n\t* 'test-######.png' becomes 'test-000001.png'\n\n\tWhen the filename does not contain '#', the suffix '####' is added to the filename.\n\n\tThe frame number will be added at the end of the filename, eg:\n\t# blender -b animation.blend -o //render_ -F PNG -x 1 -a\n\t'//render_' becomes '//render_####', writing frames as '//render_0001.png'"),
    arg(Some("-E"), Some("--engine"), 5, "arg_handle_engine_set",
        "<engine>\n\tSpecify the render engine.\n\tUse '-E help' to list available engines."),
    arg(Some("-F"), Some("--render-format"), 5, "arg_handle_image_type_set",
        "<format>\n\tSet the render format.\n\tValid options are:\n\t'TGA' 'RAWTGA' 'JPEG' 'IRIS' 'PNG' 'BMP' 'HDR' 'TIFF'.\n\n\tFormats that can be compiled into Blender, not available on all systems:\n\t'OPEN_EXR' 'OPEN_EXR_MULTILAYER' 'FFMPEG' 'CINEON' 'DPX' 'JP2' 'WEBP'."),
    arg(Some("-x"), Some("--use-extension"), 5, "arg_handle_extension_set",
        "<bool>\n\tSet option to add the file extension to the end of the file."),
    arg(None, Some("--open-last"), 5, "arg_handle_load_last_file",
        "\n\tOpen the most recently opened blend file, instead of the default startup file."),
];

/// `main_args_setup`: the arguments registered for this build
/// (`all` registers everything, for documentation extraction).
pub fn main_args_setup(defs: &BuildDefs, all: bool) -> Vec<&'static ArgDef> {
    ARG_DEFS.iter().filter(|d| d.condition.satisfied(defs, all)).collect()
}

/// Find a registered argument by either form within a pass
/// (pass -1 matches the `--` terminator in every pass).
pub fn find_arg<'a>(defs: &[&'a ArgDef], pass: i32, name: &str) -> Option<&'a ArgDef> {
    defs.iter()
        .find(|d| (d.pass == pass || d.pass == -1) && (d.short == Some(name) || d.long == Some(name)))
        .copied()
}

/// Dispatch one handler by name. Python/log-file handlers receive
/// optimistic stand-in results (script succeeded, file opened);
/// callers needing failure paths call those handlers directly.
pub fn dispatch_handler(
    state: &mut CreatorState,
    handler: &str,
    argv: &[String],
    data: &'static str,
) -> i32 {
    match handler {
        "arg_handle_arguments_end" => arg_handle_arguments_end(state, argv),
        "arg_handle_print_version" => arg_handle_print_version(state, argv),
        "arg_handle_print_help" => arg_handle_print_help(state, argv),
        "arg_handle_python_set" => arg_handle_python_set(state, data == "true"),
        "arg_handle_internet_allow_set" => arg_handle_internet_allow_set(state, data == "true"),
        "arg_handle_crash_handler_console" => arg_handle_crash_handler_console(state, argv),
        "arg_handle_crash_handler_disable" => arg_handle_crash_handler_disable(state, argv),
        "arg_handle_abort_handler_disable" => arg_handle_abort_handler_disable(state, argv),
        "arg_handle_debug_exit_on_error" => arg_handle_debug_exit_on_error(state, argv),
        "arg_handle_quiet_set" => arg_handle_quiet_set(state, argv),
        "arg_handle_background_mode_set" => arg_handle_background_mode_set(state, argv),
        "arg_handle_command_set" => arg_handle_command_set(state, argv),
        "arg_handle_disable_depsgraph_on_file_load" => {
            arg_handle_disable_depsgraph_on_file_load(state, argv)
        }
        "arg_handle_disable_liboverride_auto_resync" => {
            arg_handle_disable_liboverride_auto_resync(state, argv)
        }
        "arg_handle_log_level_set" => arg_handle_log_level_set(state, argv),
        "arg_handle_log_show_source_set" => arg_handle_log_show_source_set(state, argv),
        "arg_handle_log_show_backtrace_set" => arg_handle_log_show_backtrace_set(state, argv),
        "arg_handle_log_show_memory_set" => arg_handle_log_show_memory_set(state, argv),
        "arg_handle_log_file_set" => arg_handle_log_file_set(state, argv, None),
        "arg_handle_log_set" => arg_handle_log_set(state, argv),
        "arg_handle_list_clog_cats" => arg_handle_list_clog_cats(state, argv),
        "arg_handle_debug_mode_set" => arg_handle_debug_mode_set(state, argv),
        "arg_handle_debug_mode_generic_set" => arg_handle_debug_mode_generic_set(state, data),
        "arg_handle_debug_mode_io" => arg_handle_debug_mode_io(state, argv),
        "arg_handle_debug_mode_all" => arg_handle_debug_mode_all(state, argv),
        "arg_handle_debug_mode_libmv" => arg_handle_debug_mode_libmv(state, argv),
        "arg_handle_debug_mode_cycles" => arg_handle_debug_mode_cycles(state, argv),
        "arg_handle_debug_mode_ffmpeg" => arg_handle_debug_mode_ffmpeg(state, argv),
        "arg_handle_debug_mode_memory_set" => arg_handle_debug_mode_memory_set(state, argv),
        "arg_handle_debug_value_set" => arg_handle_debug_value_set(state, argv),
        "arg_handle_debug_gpu_set" => arg_handle_debug_gpu_set(state, argv),
        "arg_handle_debug_gpu_compile_shaders_set" => {
            arg_handle_debug_gpu_compile_shaders_set(state, argv)
        }
        "arg_handle_debug_gpu_scope_capture_set" => {
            arg_handle_debug_gpu_scope_capture_set(state, argv)
        }
        "arg_handle_debug_gpu_shader_source" => arg_handle_debug_gpu_shader_source(state, argv),
        "arg_handle_debug_gpu_shader_no_preprocessor" => {
            arg_handle_debug_gpu_shader_no_preprocessor(state, argv)
        }
        "arg_handle_debug_gpu_shader_no_dce" => arg_handle_debug_gpu_shader_no_dce(state, argv),
        "arg_handle_debug_gpu_no_texture_pool_set" => {
            arg_handle_debug_gpu_no_texture_pool_set(state, argv)
        }
        "arg_handle_debug_gpu_renderdoc_set" => arg_handle_debug_gpu_renderdoc_set(state, argv),
        "arg_handle_debug_gpu_shader_debug_info_set" => {
            arg_handle_debug_gpu_shader_debug_info_set(state, argv)
        }
        "arg_handle_gpu_backend_set" => arg_handle_gpu_backend_set(state, argv),
        "arg_handle_gpu_device_set" => arg_handle_gpu_device_set(state, argv),
        "arg_handle_gpu_vsync_set" => arg_handle_gpu_vsync_set(state, argv),
        "arg_handle_gpu_compilation_subprocesses_set" => {
            arg_handle_gpu_compilation_subprocesses_set(state, argv)
        }
        "arg_handle_debug_fpe_set" => arg_handle_debug_fpe_set(state, argv),
        "arg_handle_app_template" => arg_handle_app_template(state, argv),
        "arg_handle_factory_startup_set" => arg_handle_factory_startup_set(state, argv),
        "arg_handle_enable_event_simulate" => arg_handle_enable_event_simulate(state, argv),
        "arg_handle_env_system_set" => arg_handle_env_system_set(state, argv),
        "arg_handle_playback_mode" => arg_handle_playback_mode(state, argv),
        "arg_handle_window_geometry" => arg_handle_window_geometry(state, argv),
        "arg_handle_native_pixels_set" => arg_handle_native_pixels_set(state, argv),
        "arg_handle_window_border" => arg_handle_window_border(state, argv),
        "arg_handle_window_fullscreen" => arg_handle_window_fullscreen(state, argv),
        "arg_handle_window_maximized" => arg_handle_window_maximized(state, argv),
        "arg_handle_no_window_frame" => arg_handle_no_window_frame(state, argv),
        "arg_handle_no_window_focus" => arg_handle_no_window_focus(state, argv),
        "arg_handle_start_with_console" => arg_handle_start_with_console(state, argv),
        "arg_handle_register_extension" => arg_handle_register_extension(state, argv),
        "arg_handle_register_extension_all" => arg_handle_register_extension_all(state, argv),
        "arg_handle_unregister_extension" => arg_handle_unregister_extension(state, argv),
        "arg_handle_unregister_extension_all" => arg_handle_unregister_extension_all(state, argv),
        "arg_handle_qos_set" => arg_handle_qos_set(state, argv),
        "arg_handle_audio_disable" => arg_handle_audio_disable(state, argv),
        "arg_handle_audio_set" => arg_handle_audio_set(state, argv),
        "arg_handle_output_set" => arg_handle_output_set(state, argv),
        "arg_handle_engine_set" => arg_handle_engine_set(state, argv),
        "arg_handle_image_type_set" => arg_handle_image_type_set(state, argv),
        "arg_handle_threads_set" => arg_handle_threads_set(state, argv),
        "arg_handle_verbosity_set" => arg_handle_verbosity_set(state, argv),
        "arg_handle_extension_set" => arg_handle_extension_set(state, argv),
        "arg_handle_render_frame" => arg_handle_render_frame(state, argv),
        "arg_handle_render_animation" => arg_handle_render_animation(state, argv),
        "arg_handle_scene_set" => arg_handle_scene_set(state, argv),
        "arg_handle_frame_start_set" => arg_handle_frame_start_set(state, argv),
        "arg_handle_frame_end_set" => arg_handle_frame_end_set(state, argv),
        "arg_handle_frame_skip_set" => arg_handle_frame_skip_set(state, argv),
        "arg_handle_python_file_run" => arg_handle_python_file_run(state, argv, true),
        "arg_handle_python_text_run" => arg_handle_python_text_run(state, argv, true, true),
        "arg_handle_python_expr_run" => arg_handle_python_expr_run(state, argv, true),
        "arg_handle_python_console_run" => arg_handle_python_console_run(state, argv),
        "arg_handle_python_exit_code_set" => arg_handle_python_exit_code_set(state, argv),
        "arg_handle_python_use_system_env_set" => {
            arg_handle_python_use_system_env_set(state, argv)
        }
        "arg_handle_python_use_user_env_set" => arg_handle_python_use_user_env_set(state, argv),
        "arg_handle_addons_set" => arg_handle_addons_set(state, argv),
        "arg_handle_profile_gpu_set" => arg_handle_profile_gpu_set(state, argv),
        "arg_handle_load_last_file" => {
            arg_handle_load_last_file(state, LoadFileFacts { load_succeeds: true, ..Default::default() })
        }
        _ => 0,
    }
}

/// Parse one pass over `argv` (program name excluded): recognised
/// arguments dispatch in order, consuming their values; in the final
/// pass anything else is treated as a file to load. Returns when the
/// pass ends, `--` stops processing, a handler exits, or a file load
/// fails. This models `BLI_args_parse` for one pass.
pub fn parse_arg_pass(state: &mut CreatorState, pass: i32, argv: &[String]) {
    let defs = main_args_setup(&state.defs, false);
    let mut i = 0;
    while i < argv.len() {
        if state.actions.iter().any(|a| matches!(a, ArgAction::Exit(_))) {
            return;
        }
        match find_arg(&defs, pass, &argv[i]) {
            Some(def) => {
                let consumed = dispatch_handler(state, def.handler, &argv[i..], def.data);
                if consumed < 0 {
                    return;
                }
                i += 1 + consumed as usize;
            }
            None => {
                if pass == ARG_PASS_FINAL {
                    let facts = LoadFileFacts {
                        exists: true,
                        has_blend_extension: argv[i].ends_with(".blend"),
                        load_succeeds: true,
                        is_directory: false,
                    };
                    if main_args_handle_load_file(state, &argv[i..], facts) < 0 {
                        return;
                    }
                }
                i += 1;
            }
        }
    }
}

// ---------------------------------------------------------------------
// Help text (print_help / main_args_help_as_string)
// ---------------------------------------------------------------------

/// One help section: a heading (empty for none) and the argument
/// names whose docs are printed, in order. Conditional sections are
/// filtered against the build defines in [`print_help`].
pub struct HelpSection {
    pub heading: &'static str,
    pub args: &'static [&'static str],
    pub condition: ArgCondition,
}

const fn section(heading: &'static str, args: &'static [&'static str]) -> HelpSection {
    HelpSection { heading, args, condition: ArgCondition::Always }
}

/// Help layout in the original's order. The Cycles block, argument
/// parsing/order notes and environment variables are literal text
/// appended by [`print_help`], as upstream.
pub const HELP_SECTIONS: &[HelpSection] = &[
    section("Render Options:", &[
        "--background", "--render-anim", "--scene", "--render-frame",
        "--frame-start", "--frame-end", "--frame-jump", "--render-output",
        "--engine", "--threads",
    ]),
    section("Format Options:", &["--render-format", "--use-extension"]),
    section("Animation Playback Options:", &["-a"]),
    section("Window Options:", &[
        "--window-border", "--window-maximized", "--window-fullscreen",
        "--window-geometry", "--start-console", "--no-native-pixels",
        "--no-window-frame", "--no-window-focus",
    ]),
    section("Python Options:", &[
        "--enable-autoexec", "--disable-autoexec", "--python", "--python-text",
        "--python-expr", "--python-console", "--python-exit-code",
        "--python-use-system-env", "--python-use-user-env", "--addons",
    ]),
    section("Network Options:", &["--online-mode", "--offline-mode"]),
    section("Logging Options:", &[
        "--log", "--log-level", "--log-show-memory", "--log-show-source",
        "--log-show-backtrace", "--log-file", "--log-list-categories",
    ]),
    section("Debug Options:", &[
        "--debug", "--debug-value", "--debug-events", "--debug-handlers",
        "--debug-memory", "--debug-jobs", "--debug-python",
        "--debug-depsgraph", "--debug-depsgraph-eval", "--debug-depsgraph-build",
        "--debug-depsgraph-tag", "--debug-depsgraph-no-threads",
        "--debug-depsgraph-time", "--debug-depsgraph-pretty",
        "--debug-depsgraph-uid", "--debug-ghost", "--debug-wintab",
        "--debug-gpu", "--debug-gpu-force-workarounds",
        "--debug-gpu-compile-shaders", "--debug-gpu-shader-debug-info",
        "--debug-gpu-scope-capture", "--debug-gpu-shader-source",
        "--debug-gpu-shader-no-preprocessor", "--debug-gpu-shader-no-dce",
        "--debug-gpu-no-texture-pool", "--debug-gpu-backend-no-fallback",
        "--debug-gpu-no-hw-raytracing", "--debug-wm", "--debug-all",
        "--debug-io", "--debug-fpe", "--debug-exit-on-error",
        "--console-crash-handler", "--disable-crash-handler",
        "--disable-abort-handler", "--verbose", "--quiet",
    ]),
    HelpSection {
        heading: "",
        args: &["--debug-libmv"],
        condition: ArgCondition::WithLibmv,
    },
    HelpSection {
        heading: "",
        args: &["--debug-gpu-renderdoc"],
        condition: ArgCondition::WithRenderdoc,
    },
    HelpSection {
        heading: "",
        args: &["--debug-xr", "--debug-xr-time"],
        condition: ArgCondition::WithXrOpenxr,
    },
    HelpSection {
        heading: "",
        args: &["--debug-freestyle"],
        condition: ArgCondition::WithFreestyle,
    },
    section("GPU Options:", &[
        "--gpu-backend", "--gpu-device", "--gpu-device-no-fallback",
        "--gpu-vsync", "--profile-gpu",
    ]),
    HelpSection {
        heading: "",
        args: &["--gpu-compilation-subprocesses"],
        condition: ArgCondition::WithOpenGlBackend,
    },
    section("Misc Options:", &[
        "--open-last", "--app-template", "--factory-startup",
        "--enable-event-simulate", "--env-system-datafiles",
        "--env-system-scripts", "--env-system-extensions",
        "--env-system-python", "-noaudio", "-setaudio", "--command",
        "--help", "/?", "--register", "--register-allusers",
        "--unregister", "--unregister-allusers", "--qos", "--version", "--",
    ]),
];

fn arg_doc_line(defs: &[&ArgDef], name: &str) -> Option<String> {
    // `-a` exists in two passes; help refers to the playback one in
    // its section and `--render-anim` covers the final-pass one.
    let def = defs.iter().find(|d| d.short == Some(name) || d.long == Some(name))?;
    let forms = match (def.short, def.long) {
        (Some(short), Some(long)) => format!("{short} / {long}"),
        (Some(short), None) => short.to_string(),
        (None, Some(long)) => long.to_string(),
        (None, None) => return None,
    };
    Some(format!("{forms}{}\n", def.doc))
}

/// `print_help`: assemble the full help text for this build (`all`
/// includes arguments for other configurations, for documentation).
pub fn print_help(state: &CreatorState, all: bool) -> String {
    let defs = BuildDefs::init(all, state.defs);
    let registered = main_args_setup(&defs, all);
    let mut out = format!(
        "{}\nUsage: blender [args ...] [file] [args ...]\n\n",
        state.version_string
    );
    for (index, help_section) in HELP_SECTIONS.iter().enumerate() {
        if !help_section.condition.satisfied(&defs, all) {
            continue;
        }
        if index == 1 && defs.with_cycles {
            out.push_str(
                "Cycles Render Options:\n\
                 \tCycles add-on options must be specified following a double dash.\n\n\
                 --cycles-device <device>\n\
                 \tSet the device used for rendering.\n\
                 \tValid options are: 'CPU' 'CUDA' 'OPTIX' 'HIP' 'ONEAPI' 'METAL'.\n\n\
                 \tAppend +CPU to a GPU device to render on both CPU and GPU.\n\n\
                 \tExample:\n\
                 \t# blender -b file.blend -f 20 -- --cycles-device OPTIX\n\
                 --cycles-print-stats\n\
                 \tLog statistics about render memory and time usage.\n\n",
            );
        }
        if !help_section.heading.is_empty() {
            out.push_str(help_section.heading);
            out.push('\n');
        }
        for name in help_section.args {
            if let Some(line) = arg_doc_line(&registered, name) {
                out.push_str(&line);
                out.push('\n');
            }
        }
        out.push('\n');
    }
    out.push_str(
        "Argument Parsing:\n\
         \tArguments must be separated by white space, eg:\n\
         \t# blender -ba test.blend\n\
         \t...will exit since '-ba' is an unknown argument.\n\n\
         Argument Order:\n\
         \tArguments are executed in the order they are given. eg:\n\
         \t# blender --background test.blend --render-frame 1 --render-output \"/tmp\"\n\
         \t...will not render to '/tmp' because '--render-frame 1' renders before the output path is set.\n\
         \t# blender --background --render-output /tmp test.blend --render-frame 1\n\
         \t...will not render to '/tmp' because loading the blend-file overwrites the render output that was set.\n\
         \t# blender --background test.blend --render-output /tmp --render-frame 1\n\
         \t...works as expected.\n\n\
         Environment Variables:\n\
         \x20 $BLENDER_USER_RESOURCES  Replace default directory of all user files.\n\
         \x20                          Other 'BLENDER_USER_*' variables override when set.\n\
         \x20 $BLENDER_USER_CONFIG     Directory for user configuration files.\n\
         \x20 $BLENDER_USER_SCRIPTS    Directory for user scripts.\n\
         \x20 $BLENDER_USER_EXTENSIONS Directory for user extensions.\n\
         \x20 $BLENDER_USER_DATAFILES  Directory for user data files (icons, translations, ..).\n\n\
         \x20 $BLENDER_SYSTEM_RESOURCES  Replace default directory of all bundled resource files.\n\
         \x20 $BLENDER_SYSTEM_SCRIPTS    Directories to add extra scripts.\n\
         \x20 $BLENDER_SYSTEM_EXTENSIONS Directory for system extensions repository.\n\
         \x20 $BLENDER_SYSTEM_DATAFILES  Directory to replace bundled datafiles.\n\
         \x20 $BLENDER_SYSTEM_PYTHON     Directory to replace bundled Python libraries.\n\
         \x20 $BLENDER_CUSTOM_SPLASH     Full path to an image that replaces the splash screen.\n\
         \x20 $BLENDER_CUSTOM_SPLASH_BANNER Full path to an image to overlay on the splash screen.\n\
         \x20 $BLENDER_OCIO              Path to override the OpenColorIO configuration file.\n\
         \x20                            If not set, the 'OCIO' environment variable is used.\n",
    );
    if (!defs.win32 && !defs.apple && defs.with_input_ndof) || all {
        out.push_str(
            "  $SPNAV_SOCKET              The socket path to connect to the 3D-mouse daemon (Unix only).\n",
        );
    }
    if defs.win32 || all {
        out.push_str("  $TEMP                      Store temporary files here (MS-Windows).\n");
    }
    if !defs.win32 || all {
        out.push_str("  $TMPDIR                    Store temporary files here (UNIX Systems).\n");
    }
    out.push_str(
        "                             The path must reference an existing directory or it will be ignored.\n",
    );
    out
}

/// `main_args_help_as_string`: help text for Python's
/// `bpy.app.help_text(all=...)`.
pub fn main_args_help_as_string(state: &CreatorState, all: bool) -> String {
    print_help(state, all)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> CreatorState {
        let mut s = CreatorState::default();
        s.defs.with_python = true;
        s.defs.with_vulkan_backend = true;
        s.defs.with_opengl_backend = true;
        s
    }
    fn argv(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|p| p.to_string()).collect()
    }

    #[test]
    fn relative_int_parsing_matches_frame_semantics() {
        // Scene frames 1..250: +0 is start, -1 is end.
        assert_eq!(parse_int_relative("+0", 1, 250), Ok(1));
        assert_eq!(parse_int_relative("+10", 1, 250), Ok(11));
        assert_eq!(parse_int_relative("-1", 1, 250), Ok(250));
        assert_eq!(parse_int_relative("-10", 1, 250), Ok(241));
        assert_eq!(parse_int_relative("42", 1, 250), Ok(42));
        assert_eq!(parse_int_relative("abc", 1, 250), Err(ERR_NOT_A_NUMBER));
        assert_eq!(parse_int_relative("12x", 1, 250), Err(ERR_NOT_A_NUMBER));
        assert_eq!(parse_int_relative("+", 1, 250), Err(ERR_NOT_A_NUMBER));
        assert_eq!(
            parse_int_relative("99999999999999999999", 1, 250),
            Err(ERR_EXCEEDS_RANGE)
        );
        assert_eq!(parse_int_relative_clamp("+99999", 1, 250, MINAFRAME, MAXFRAME), Ok(100_000.min(MAXFRAME)));
    }

    #[test]
    fn range_list_parsing() {
        assert_eq!(
            parse_int_range_relative_clamp_n("1,3..5,-1", 1, 250, MINAFRAME, MAXFRAME),
            Ok(vec![[1, 1], [3, 5], [250, 250]])
        );
        assert_eq!(
            parse_int_range_relative_clamp_n("1,,2", 1, 250, MINAFRAME, MAXFRAME),
            Err(ERR_INCORRECT_COMMA)
        );
        assert_eq!(
            parse_int_range_relative_clamp_n(",1", 1, 250, MINAFRAME, MAXFRAME),
            Err(ERR_INCORRECT_COMMA)
        );
        // Trailing separator is not a range.
        assert_eq!(parse_int_range_sep_search("1.."), None);
        assert_eq!(parse_int_strict_range("0", 0, 255), Ok(0));
        assert_eq!(parse_int_strict_range("256", 0, 255), Err(ERR_EXCEEDS_RANGE));
        assert_eq!(parse_int_clamp("-5", 1, MAXFRAME), Ok(1));
    }

    #[test]
    fn argument_table_covers_all_passes_and_conditions() {
        let defs = BuildDefs::default();
        let registered = main_args_setup(&defs, false);
        let all = main_args_setup(&defs, true);
        assert!(all.len() > registered.len());
        for pass in 1..=5 {
            assert!(registered.iter().any(|d| d.pass == pass), "pass {pass}");
        }
        // Conditional arguments appear only with their feature or `all`.
        assert!(find_arg(&registered, 2, "--debug-cycles").is_none());
        assert!(find_arg(&all, 2, "--debug-cycles").is_some());
        // `-a` means playback in pass 2 and render-anim in pass 5.
        assert_eq!(find_arg(&registered, 2, "-a").unwrap().handler, "arg_handle_playback_mode");
        assert_eq!(find_arg(&registered, 5, "-a").unwrap().handler, "arg_handle_render_animation");
        assert_eq!(find_arg(&registered, 5, "--").unwrap().pass, -1);
    }

    #[test]
    fn background_and_command_flow() {
        let mut s = state();
        assert_eq!(arg_handle_background_mode_set(&mut s, &argv(&["-b"])), 0);
        assert!(s.background);
        assert!(s.actions.contains(&ArgAction::ForceAudioDevice(Some("None".into()))));
        // Playback is ignored once background.
        assert_eq!(arg_handle_playback_mode(&mut s, &argv(&["-a", "x.mp4"])), -2);

        let mut s = state();
        let consumed = arg_handle_command_set(&mut s, &argv(&["-c", "help"]));
        assert_eq!(consumed, 1);
        assert!(s.background && s.quiet && s.deferred.is_some());
        assert_eq!(main_arg_deferred_handle(&mut s), 0);
        assert!(s.actions.contains(&ArgAction::PrintCliCommandHelp));
        assert!(s.deferred.is_none());
    }

    #[test]
    fn render_frame_expands_ranges_and_warns_on_negative() {
        let mut s = state();
        assert_eq!(arg_handle_render_frame(&mut s, &argv(&["-f", "1,3..4,9..7"])), 1);
        assert!(s.actions.contains(&ArgAction::RenderFrames {
            frames: vec![1, 3, 4],
            frame_step: 1
        }));
        assert!(s.actions.iter().any(|a| matches!(a, ArgAction::PrintStderr(m) if m.contains("negative range"))));
        // No scene: error, nothing consumed beyond the flag itself.
        s.scene = None;
        assert_eq!(arg_handle_render_frame(&mut s, &argv(&["-f", "1"])), 0);
    }

    #[test]
    fn validation_handlers() {
        let mut s = state();
        assert_eq!(arg_handle_threads_set(&mut s, &argv(&["-t", "0"])), 1);
        assert_eq!(arg_handle_threads_set(&mut s, &argv(&["-t", "2048"])), 1);
        assert!(!s.actions.contains(&ArgAction::SetThreadsOverride(2048)));
        assert_eq!(arg_handle_log_level_set(&mut s, &argv(&["--log-level", "DEBUG"])), 1);
        assert_eq!(s.log_level, 4);
        assert_eq!(arg_handle_log_level_set(&mut s, &argv(&["--log-level", "-1"])), 1);
        assert_eq!(s.log_level, 5);
        assert_eq!(arg_handle_gpu_vsync_set(&mut s, &argv(&["--gpu-vsync", "auto"])), 1);
        assert!(s.actions.contains(&ArgAction::SetGpuVsync(-1)));
        assert_eq!(arg_handle_gpu_backend_set(&mut s, &argv(&["--gpu-backend", "metal"])), 1);
        assert!(!s.actions.contains(&ArgAction::SetGpuBackend("metal".into())));
        assert_eq!(
            parse_gpu_device_spec("10de/2684/0"),
            Ok(GpuDeviceSpec::Id { vendor_id: 0x10de, device_id: 0x2684, index: 0 })
        );
        assert_eq!(parse_gpu_device_spec("2"), Ok(GpuDeviceSpec::Index(2)));
        assert!(parse_gpu_device_spec("10de/2684").is_err());
        assert_eq!(env_system_var_name("--env-system-datafiles"), "BLENDER_SYSTEM_DATAFILES");
    }

    #[test]
    fn python_exit_code_applies_on_script_failure() {
        let mut s = state();
        assert_eq!(arg_handle_python_exit_code_set(&mut s, &argv(&["--python-exit-code", "3"])), 1);
        assert_eq!(arg_handle_python_expr_run(&mut s, &argv(&["--python-expr", "boom()"]), false), 1);
        assert!(s.actions.contains(&ArgAction::Exit(3)));
        // Zero disables the forced exit.
        let mut s = state();
        arg_handle_python_file_run(&mut s, &argv(&["-P", "x.py"]), false);
        assert!(!s.actions.iter().any(|a| matches!(a, ArgAction::Exit(_))));
    }

    #[test]
    fn load_file_fallback_decisions() {
        // Background failure: break flag, stop processing.
        let mut s = state();
        s.background = true;
        let facts = LoadFileFacts { exists: true, has_blend_extension: true, ..Default::default() };
        assert_eq!(main_args_handle_load_file(&mut s, &argv(&["bad.blend"]), facts), -1);
        assert!(s.is_break);
        // GUI, missing blend path: new-file fallback.
        let mut s = state();
        let facts = LoadFileFacts { has_blend_extension: true, ..Default::default() };
        assert_eq!(main_args_handle_load_file(&mut s, &argv(&["new.blend"]), facts), 0);
        assert_eq!(s.main_filepath, "new.blend");
        // GUI, existing but unloadable blend: refuse (data-loss guard).
        let mut s = state();
        let facts = LoadFileFacts { exists: true, has_blend_extension: true, ..Default::default() };
        assert_eq!(main_args_handle_load_file(&mut s, &argv(&["bad.blend"]), facts), -1);
        // GUI, non-blend file: continue, marked invalid.
        let mut s = state();
        assert_eq!(
            main_args_handle_load_file(&mut s, &argv(&["notes.txt"]), LoadFileFacts::default()),
            0
        );
        assert!(s.main_is_read_invalid);
        // No recent files.
        let mut s = state();
        assert_eq!(arg_handle_load_last_file(&mut s, LoadFileFacts::default()), -1);
    }

    #[test]
    fn help_text_includes_sections_and_conditionals() {
        let mut s = state();
        let help = print_help(&s, false);
        assert!(help.starts_with("Blender 5.0.0\nUsage: blender [args ...] [file] [args ...]"));
        assert!(help.contains("Render Options:"));
        assert!(help.contains("-b / --background"));
        assert!(help.contains("Environment Variables:"));
        assert!(!help.contains("Cycles Render Options:"));
        s.defs.with_cycles = true;
        assert!(print_help(&s, false).contains("--cycles-device <device>"));
        // `all` documents other platforms' variables too.
        let all_help = main_args_help_as_string(&state(), true);
        assert!(all_help.contains("$TEMP"));
        assert!(all_help.contains("$TMPDIR"));
        assert!(all_help.contains("--debug-cycles"));
    }

    #[test]
    fn pass_parsing_dispatches_in_order() {
        let mut s = state();
        parse_arg_pass(&mut s, ARG_PASS_SETTINGS, &argv(&["-b", "-q"]));
        assert!(s.background && s.quiet);
        parse_arg_pass(
            &mut s,
            ARG_PASS_FINAL,
            &argv(&["scene.blend", "-o", "//out_", "-f", "2"]),
        );
        assert_eq!(s.scene.as_ref().unwrap().render_output, "//out_");
        assert!(s.actions.contains(&ArgAction::RenderFrames { frames: vec![2], frame_step: 1 }));
    }
}
