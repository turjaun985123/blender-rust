//! Rust port of upstream Blender file `source/creator/creator_intern.h`
//! (self-contained stand-ins; no module wiring).
//!
//! The header is the shared contract between the three creator
//! translation units (`creator.cc`, `creator_args.cc`,
//! `creator_signals.cc`): it forward-declares the argument/context
//! types, declares the entry points each unit provides to the others,
//! defines the mutable [`ApplicationState`] the argument handlers write
//! into, numbers the argument-parsing passes, and re-declares the
//! build-info globals from `buildinfo.c` when they exist.
//!
//! Everything here is a definition or a declaration, so the port is a
//! faithful data model: the pass numbers, the application-state record
//! with its start-up defaults (the initialiser itself lives in
//! `creator.cc`), the version-format helper, and a table naming every
//! declared entry point with the unit that defines it and the build
//! configuration in which it exists.

pub const ORIGINAL_PATH: &str = "source/creator/creator_intern.h";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written";

// ---------------------------------------------------------------------
// Argument passes
// ---------------------------------------------------------------------

/// Passes for use by `main_args_setup`, in order of execution.
///
/// The numeric values are part of the contract: the argument parser
/// runs callbacks grouped by pass, and `--` is registered under pass
/// `-1` (see [`ARG_PASS_END`]) so it is recognised in every pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum ArgPass {
    /// Run before sub-system initialisation (environment variables,
    /// logging, GPU backend/device selection).
    Environment = 1,
    /// General settings parsing, also the animation player.
    Settings = 2,
    /// Windowing & graphical settings (ignored in background mode).
    SettingsGui = 3,
    /// Forced settings; currently used for audio devices, so a later
    /// `-setaudio` can undo background mode's forced `None` device.
    SettingsForce = 4,
    /// Actions & fall back to loading a blend file. Callbacks in this
    /// pass must exit through the window-manager exit path instead of
    /// `exit()` so the environment is shut down properly (temporary
    /// directory deleted, etc.).
    Final = 5,
}

/// Pass number under which `--` (end of option processing) is
/// registered; not a real pass, it matches in all of them.
pub const ARG_PASS_END: i32 = -1;

impl ArgPass {
    /// All real passes in execution order.
    pub const ALL: [ArgPass; 5] = [
        ArgPass::Environment,
        ArgPass::Settings,
        ArgPass::SettingsGui,
        ArgPass::SettingsForce,
        ArgPass::Final,
    ];

    pub fn number(self) -> i32 {
        self as i32
    }

    pub fn from_number(number: i32) -> Option<ArgPass> {
        ArgPass::ALL.into_iter().find(|pass| pass.number() == number)
    }

    /// Whether this pass is skipped entirely in background mode
    /// (only the GUI settings pass is).
    pub fn skipped_in_background(self) -> bool {
        matches!(self, ArgPass::SettingsGui)
    }

    /// Whether callbacks in this pass may perform actions (render,
    /// run scripts, load files) rather than only record settings.
    pub fn is_action_pass(self) -> bool {
        matches!(self, ArgPass::Final)
    }
}

// ---------------------------------------------------------------------
// Application state
// ---------------------------------------------------------------------

/// Signal-handler switches written by argument handlers
/// (`--console-crash-handler`, `--disable-crash-handler`,
/// `--disable-abort-handler`) and read when the handlers are installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignalState {
    pub use_crash_handler: bool,
    pub use_console_crash_handler: bool,
    pub use_abort_handler: bool,
}

/// Exit codes to use when an error is reported; currently only the
/// Python script error code (`--python-exit-code`, 0 disables).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExitCodeOnError {
    pub python: u8,
}

/// A deferred argument callback: an argument that was recognised early
/// but must run after sub-systems (Python in particular) are up, in
/// place of the main loop. The concrete callback type lives in
/// `creator_args.cc`; here it is identified by name with its captured
/// argument vector, mirroring the forward declaration in the header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeferredArgCallback {
    /// Name of the handler to invoke (e.g. `arg_handle_command_set`).
    pub handler: &'static str,
    /// Captured arguments, handler name first, as passed originally.
    pub argv: Vec<String>,
    /// Return code the handler records for the process exit status.
    pub exit_code: i32,
}

/// Shared data for argument handlers to store state in (`app_state`).
///
/// The single global instance is defined and initialised in
/// `creator.cc`; [`ApplicationState::startup_defaults`] reproduces
/// that initialiser so other units (and tests) can rely on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplicationState {
    pub signal: SignalState,
    pub exit_code_on_error: ExitCodeOnError,
    /// The deferred argument state, stored for later handling.
    pub main_arg_deferred: Option<DeferredArgCallback>,
}

impl ApplicationState {
    /// The start-up values from `creator.cc`: crash and abort handlers
    /// on, console crash reporting off, Python errors do not force an
    /// exit code, nothing deferred.
    pub fn startup_defaults() -> ApplicationState {
        ApplicationState {
            signal: SignalState {
                use_crash_handler: true,
                use_console_crash_handler: false,
                use_abort_handler: true,
            },
            exit_code_on_error: ExitCodeOnError { python: 0 },
            main_arg_deferred: None,
        }
    }

    pub fn deferred_is_set(&self) -> bool {
        self.main_arg_deferred.is_some()
    }

    /// Record a deferred callback. The original asserts none is set
    /// yet; here the previous value is returned so callers can check.
    pub fn set_deferred(
        &mut self,
        callback: DeferredArgCallback,
    ) -> Option<DeferredArgCallback> {
        self.main_arg_deferred.replace(callback)
    }

    pub fn clear_deferred(&mut self) -> Option<DeferredArgCallback> {
        self.main_arg_deferred.take()
    }
}

impl Default for ApplicationState {
    fn default() -> Self {
        ApplicationState::startup_defaults()
    }
}

// ---------------------------------------------------------------------
// Version format
// ---------------------------------------------------------------------

/// `BLEND_VERSION_FMT` / `BLEND_VERSION_ARG`: Blender encodes its
/// version as `major * 100 + minor` in one integer plus a separate
/// patch number, and formats it as `Blender <major>.<minor>.<patch>`.
/// Only defined when not building the Python module.
pub fn blend_version_string(blender_version: i32, blender_version_patch: i32) -> String {
    format!(
        "Blender {}.{}.{}",
        blender_version / 100,
        blender_version % 100,
        blender_version_patch
    )
}

/// Split the encoded version integer into `(major, minor)`.
pub fn blend_version_major_minor(blender_version: i32) -> (i32, i32) {
    (blender_version / 100, blender_version % 100)
}

// ---------------------------------------------------------------------
// Declared entry points
// ---------------------------------------------------------------------

/// Which creator translation unit defines a declared entry point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefiningUnit {
    CreatorArgs,
    CreatorSignals,
    Creator,
    BuildInfo,
}

/// One declaration from the header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Declaration {
    pub name: &'static str,
    pub defined_in: DefiningUnit,
    /// False when the declaration only exists in the stand-alone
    /// executable build (everything except `app_state` and the
    /// build-info globals is inside `#ifndef WITH_PYTHON_MODULE`).
    pub in_python_module_build: bool,
    pub summary: &'static str,
}

/// Every function/global the header declares, in header order.
pub const DECLARATIONS: &[Declaration] = &[
    Declaration {
        name: "main_args_setup",
        defined_in: DefiningUnit::CreatorArgs,
        in_python_module_build: false,
        summary: "Register all command-line arguments; `all` also registers \
                  arguments for configurations that do not apply to this \
                  system (used for documentation).",
    },
    Declaration {
        name: "main_args_handle_load_file",
        defined_in: DefiningUnit::CreatorArgs,
        in_python_module_build: false,
        summary: "Handler for loading blend files; arguments that cannot be \
                  parsed are assumed to be blend files.",
    },
    Declaration {
        name: "main_arg_deferred_handle",
        defined_in: DefiningUnit::CreatorArgs,
        in_python_module_build: false,
        summary: "Run the deferred argument callback, return its exit code.",
    },
    Declaration {
        name: "main_arg_deferred_free",
        defined_in: DefiningUnit::CreatorArgs,
        in_python_module_build: false,
        summary: "Free the deferred argument state.",
    },
    Declaration {
        name: "main_signal_setup",
        defined_in: DefiningUnit::CreatorSignals,
        in_python_module_build: false,
        summary: "Install crash/abort handlers per the application state.",
    },
    Declaration {
        name: "main_signal_setup_background",
        defined_in: DefiningUnit::CreatorSignals,
        in_python_module_build: false,
        summary: "Install the Ctrl-C handler used in background mode.",
    },
    Declaration {
        name: "main_signal_setup_fpe",
        defined_in: DefiningUnit::CreatorSignals,
        in_python_module_build: false,
        summary: "Enable floating-point exception trapping (debug).",
    },
    Declaration {
        name: "app_state",
        defined_in: DefiningUnit::Creator,
        in_python_module_build: true,
        summary: "The shared ApplicationState global.",
    },
];

/// Look up a declaration by name.
pub fn declaration(name: &str) -> Option<&'static Declaration> {
    DECLARATIONS.iter().find(|d| d.name == name)
}

/// The build-info globals re-declared by the header when `BUILD_DATE`
/// is defined (they are defined in `buildinfo.c`). The two commit
/// date/time buffers are `char[16]`; the rest are unbounded strings,
/// and the timestamp is an `unsigned long`.
pub const BUILD_INFO_GLOBALS: &[(&str, &str)] = &[
    ("build_date", "char[]"),
    ("build_time", "char[]"),
    ("build_hash", "char[]"),
    ("build_commit_timestamp", "unsigned long"),
    ("build_commit_date", "char[16]"),
    ("build_commit_time", "char[16]"),
    ("build_branch", "char[]"),
    ("build_platform", "char[]"),
    ("build_type", "char[]"),
    ("build_cflags", "char[]"),
    ("build_cxxflags", "char[]"),
    ("build_linkflags", "char[]"),
    ("build_system", "char[]"),
];

/// Forward-declared opaque types shared between the units.
pub const FORWARD_DECLARED_TYPES: &[&str] = &["BA_ArgCallback_Deferred", "bArgs", "bContext"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pass_numbers_match_the_header() {
        assert_eq!(ArgPass::Environment.number(), 1);
        assert_eq!(ArgPass::Settings.number(), 2);
        assert_eq!(ArgPass::SettingsGui.number(), 3);
        assert_eq!(ArgPass::SettingsForce.number(), 4);
        assert_eq!(ArgPass::Final.number(), 5);
        assert_eq!(ArgPass::from_number(3), Some(ArgPass::SettingsGui));
        assert_eq!(ArgPass::from_number(ARG_PASS_END), None);
        assert!(ArgPass::SettingsGui.skipped_in_background());
        assert!(ArgPass::Final.is_action_pass());
    }

    #[test]
    fn startup_defaults_match_creator_cc() {
        let state = ApplicationState::startup_defaults();
        assert!(state.signal.use_crash_handler);
        assert!(!state.signal.use_console_crash_handler);
        assert!(state.signal.use_abort_handler);
        assert_eq!(state.exit_code_on_error.python, 0);
        assert!(!state.deferred_is_set());
    }

    #[test]
    fn deferred_callback_round_trip() {
        let mut state = ApplicationState::default();
        let cb = DeferredArgCallback {
            handler: "arg_handle_command_set",
            argv: vec!["-c".into(), "help".into()],
            exit_code: 0,
        };
        assert_eq!(state.set_deferred(cb.clone()), None);
        assert!(state.deferred_is_set());
        assert_eq!(state.clear_deferred(), Some(cb));
        assert!(!state.deferred_is_set());
    }

    #[test]
    fn version_format_splits_encoded_integer() {
        assert_eq!(blend_version_string(402, 1), "Blender 4.2.1");
        assert_eq!(blend_version_major_minor(500), (5, 0));
    }

    #[test]
    fn declarations_cover_all_units() {
        assert_eq!(declaration("main_args_setup").unwrap().defined_in, DefiningUnit::CreatorArgs);
        assert_eq!(
            declaration("main_signal_setup_fpe").unwrap().defined_in,
            DefiningUnit::CreatorSignals
        );
        assert!(declaration("app_state").unwrap().in_python_module_build);
        assert!(!declaration("main_args_setup").unwrap().in_python_module_build);
        assert_eq!(BUILD_INFO_GLOBALS.len(), 13);
    }
}
