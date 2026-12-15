//! Conversion of upstream Blender file `source/blender/python/BPY_extern_python.hh` (commit 7d892b4e).
//! Python bridge logic over stand-ins; the CPython C-API runtime itself
//! is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/BPY_extern_python.hh";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str =
    "written-partial: CPython C-API runtime (interpreter start/end/reset, PyConfig, backtrace printing to FILE*)";

/// Stand-in for `bContext`, identified by an opaque id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BContext {
    pub id: u64,
}

/// Lifecycle state behind `BPY_python_start/end/reset` and the
/// system/user environment toggles declared in this header.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PythonRuntime {
    pub started: bool,
    pub context: Option<BContext>,
    pub argc: usize,
    pub argv: Vec<String>,
    pub use_system_env: bool,
    pub use_user_env: bool,
    pub exited: bool,
}

impl PythonRuntime {
    /// `BPY_python_start(C, argc, argv)` — call `BPY_context_set` first
    /// upstream; here the context is passed explicitly.
    pub fn start(&mut self, context: BContext, argv: &[&str]) {
        self.context = Some(context);
        self.argv = argv.iter().map(|s| s.to_string()).collect();
        self.argc = self.argv.len();
        self.started = true;
        self.exited = false;
    }
    /// `BPY_python_end(do_python_exit)`.
    pub fn end(&mut self, do_python_exit: bool) {
        self.started = false;
        self.context = None;
        if do_python_exit {
            self.exited = true;
        }
    }
    /// `BPY_python_reset(C)`: restart with a fresh context, keeping the
    /// original argument vector and environment choices.
    pub fn reset(&mut self, context: BContext) {
        let argv = self.argv.clone();
        let (sys, user) = (self.use_system_env, self.use_user_env);
        self.end(false);
        self.use_system_env = sys;
        self.use_user_env = user;
        let refs: Vec<&str> = argv.iter().map(|s| s.as_str()).collect();
        self.start(context, &refs);
    }
    /// `BPY_python_use_system_env` (implies the user env too).
    pub fn use_system_env(&mut self) {
        self.use_system_env = true;
        self.use_user_env = true;
    }
    /// `BPY_python_use_user_env`.
    pub fn use_user_env(&mut self) {
        self.use_user_env = true;
    }
    /// `BPY_python_use_system_env_get`.
    pub fn use_system_env_get(&self) -> bool {
        self.use_system_env
    }
    /// `BPY_python_backtrace(FILE*)` rendered to a string sink; empty
    /// when the interpreter is not running.
    pub fn backtrace(&self, frames: &[&str]) -> String {
        if !self.started {
            return String::new();
        }
        let mut out = String::from("Python backtrace:\n");
        for frame in frames {
            out.push_str("  ");
            out.push_str(frame);
            out.push('\n');
        }
        out
    }
}

/// `BPY_python_app_help_text_fn`: function pointer upstream, set by
/// `bpy_app.cc`; `all` selects full help versus the short form.
pub type AppHelpTextFn = fn(all: bool) -> String;

pub fn app_help_text(help_fn: Option<AppHelpTextFn>, all: bool) -> Option<String> {
    help_fn.map(|f| f(all))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_and_env() {
        let mut rt = PythonRuntime::default();
        assert_eq!(rt.backtrace(&["f"]), "");
        rt.start(BContext { id: 7 }, &["blender", "-b"]);
        assert!(rt.started && rt.argc == 2);
        assert!(rt.backtrace(&["main"]).contains("main"));
        rt.use_system_env();
        assert!(rt.use_system_env_get() && rt.use_user_env);
        rt.reset(BContext { id: 8 });
        assert!(rt.started && rt.context == Some(BContext { id: 8 }) && rt.argc == 2);
        rt.end(true);
        assert!(!rt.started && rt.exited);
    }
    #[test]
    fn help_text_fn() {
        fn help(all: bool) -> String {
            if all { "full".into() } else { "short".into() }
        }
        assert_eq!(app_help_text(Some(help), true).as_deref(), Some("full"));
        assert_eq!(app_help_text(None, true), None);
    }
}
