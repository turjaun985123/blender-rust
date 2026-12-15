//! `bpy.app` info struct and module attributes.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_app.cc";
pub const ORIGINAL_LINES: u32 = 912;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing) (PyStructSequence/getset); global state (G), WM jobs, build-info strings";

pub const STRUCT_NAME: &str = "bpy.app";
/// Struct-sequence fields of `bpy.app`, in order. The last entries are
/// sub-structs (alembic/usd/ffmpeg/.../timers) built by sibling units.
pub const FIELDS: &[&str] = &[
    "version", "version_file", "version_string", "version_cycle",
    "background", "module", "factory_startup", "portable", "build_date",
    "build_time", "build_commit_timestamp", "build_commit_date",
    "build_commit_time", "build_hash", "build_branch", "build_platform",
    "build_type", "build_cflags", "build_cxxflags", "build_linkflags",
    "build_system", "alembic", "usd", "ffmpeg", "ocio", "oiio",
    "opensubdiv", "openvdb", "sdl", "build_options", "handlers",
    "translations", "icons", "timers",
];
/// Writable debug flags backed by `G.debug` bits (get/set pairs).
pub const DEBUG_FLAGS: &[&str] = &[
    "debug", "debug_freestyle", "debug_python", "debug_events",
    "debug_handlers", "debug_wm", "debug_depsgraph",
    "debug_depsgraph_build", "debug_depsgraph_eval", "debug_depsgraph_tag",
    "debug_depsgraph_time", "debug_depsgraph_pretty", "debug_simdata",
    "debug_io",
];
/// Other get/set attributes on the module.
pub const GETSET: &[&str] = &[
    "use_event_simulate", "use_userpref_skip_save_on_exit", "debug_value",
    "tempdir", "cachedir", "driver_namespace", "render_icon_size",
    "render_preview_size", "online_access", "online_access_override",
    "autoexec", "autoexec_override", "autoexec_fail",
    "autoexec_fail_quiet", "autoexec_fail_message", "python_args",
    "binary_path",
];
pub const METHODS: &[&str] = &["is_job_running", "help_text", "memory_usage_undo"];

#[derive(Debug, Clone, PartialEq)]
pub enum AppError { DebugValueNotInt, BinaryPathReadOnly, UnknownJobType(String) }
impl AppError {
    pub fn message(&self) -> String {
        match self {
            Self::DebugValueNotInt =>
                "bpy.app.debug_value can only be set to a whole number".into(),
            Self::BinaryPathReadOnly =>
                "bpy.app.binary_path is only writable when built as a Python module".into(),
            Self::UnknownJobType(j) => format!("unknown job type: {j}"),
        }
    }
}

/// Stand-in for the `bpy.app` info plus its writable global state.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AppInfo {
    pub version: (i32, i32, i32),
    pub version_file: (i32, i32, i32),
    pub version_string: String,
    pub version_cycle: String,
    pub background: bool,
    pub module: bool,
    pub factory_startup: bool,
    pub portable: bool,
    pub build_date: String,
    pub build_time: String,
    pub build_commit_timestamp: i64,
    pub build_hash: String,
    pub build_branch: String,
    pub build_platform: String,
    pub build_type: String,
    pub build_cflags: String,
    pub build_cxxflags: String,
    pub build_linkflags: String,
    pub build_system: String,
    pub debug_flags: Vec<String>,
    pub debug_value: i64,
    pub tempdir: String,
    pub cachedir: String,
    pub render_icon_size: i32,
    pub render_preview_size: i32,
    pub online_access: bool,
    pub online_access_override: Option<bool>,
    pub autoexec: bool,
    pub autoexec_override: Option<bool>,
    pub autoexec_fail: bool,
    pub autoexec_fail_quiet: bool,
    pub autoexec_fail_message: String,
    pub python_args: Vec<String>,
    pub binary_path: String,
    pub use_event_simulate: bool,
    pub use_userpref_skip_save_on_exit: bool,
    pub running_jobs: Vec<String>,
    pub undo_memory_bytes: usize,
}
impl AppInfo {
    pub fn debug_get(&self, flag: &str) -> bool {
        self.debug_flags.iter().any(|f| f == flag)
    }
    /// Debug setters toggle one `G.debug` bit; unknown names are ignored
    /// by the closure-based upstream accessors, modelled as no-op here
    /// only for names in `DEBUG_FLAGS`.
    pub fn debug_set(&mut self, flag: &str, value: bool) {
        if !DEBUG_FLAGS.contains(&flag) { return; }
        self.debug_flags.retain(|f| f != flag);
        if value { self.debug_flags.push(flag.to_string()); }
    }
    pub fn debug_value_set(&mut self, value: Option<i64>) -> Result<(), AppError> {
        match value {
            Some(v) => { self.debug_value = v; Ok(()) }
            None => Err(AppError::DebugValueNotInt),
        }
    }
    /// `binary_path` is writable only in Python-module builds.
    pub fn binary_path_set(&mut self, path: &str) -> Result<(), AppError> {
        if !self.module { return Err(AppError::BinaryPathReadOnly); }
        self.binary_path = path.to_string();
        Ok(())
    }
    /// `is_job_running(job_type)`; shader compilation is checked through
    /// its own path upstream but reports the same boolean shape.
    pub fn is_job_running(&self, job_type: &str) -> Result<bool, AppError> {
        if job_type.is_empty() {
            return Err(AppError::UnknownJobType(job_type.to_string()));
        }
        Ok(self.running_jobs.iter().any(|j| j == job_type))
    }
    /// `help_text(*, all=False)`.
    pub fn help_text(&self, all: bool, help: &dyn Fn(bool) -> String) -> String {
        help(all)
    }
    pub fn memory_usage_undo(&self) -> usize { self.undo_memory_bytes }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn fields_and_state() {
        assert_eq!(FIELDS.len(), 34);
        assert_eq!(DEBUG_FLAGS.len(), 14);
        let mut app = AppInfo::default();
        app.debug_set("debug_python", true);
        assert!(app.debug_get("debug_python"));
        app.debug_set("debug_python", false);
        assert!(!app.debug_get("debug_python"));
        assert_eq!(app.debug_value_set(None), Err(AppError::DebugValueNotInt));
        assert_eq!(app.binary_path_set("/x"), Err(AppError::BinaryPathReadOnly));
        app.module = true;
        assert!(app.binary_path_set("/x").is_ok());
        app.running_jobs.push("RENDER".into());
        assert!(app.is_job_running("RENDER").unwrap());
        assert!(!app.is_job_running("BAKE").unwrap());
    }
}
