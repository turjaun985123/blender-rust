//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_ISystem.cc`.
//!
//! System singleton creation: backend selection with Wayland-to-X11
//! fallback, background/headless fallback, failure reporting, and the
//! backtrace / window-frame globals. Concrete backend constructors,
//! `init()`, environment reads and logging are stand-ins recorded as
//! actions; the selection logic itself is converted faithfully.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_ISystem.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 295;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend constructors/init, Wayland dynload, getenv and CLG logging are recorded stand-ins; selection/fallback logic converted";

/// Mirrors `GHOST_TSuccess`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Success {
    #[default]
    Failure = 0,
    Success = 1,
}
impl Success {
    pub fn is_success(self) -> bool {
        self == Success::Success
    }
}

/// Backend identifiers, spelled as upstream `system_backend_id_` values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    Wayland,
    X11,
    Sdl,
    Win32,
    Cocoa,
    Headless,
}
impl Backend {
    pub fn id(self) -> &'static str {
        match self {
            Backend::Wayland => "WAYLAND",
            Backend::X11 => "X11",
            Backend::Sdl => "SDL",
            Backend::Win32 => "WIN32",
            Backend::Cocoa => "COCOA",
            Backend::Headless => "HEADLESS",
        }
    }
}

/// `GHOST_BackendInfo`: attempted backend plus failure cause.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BackendInfo {
    pub id: Option<&'static str>,
    pub failure_msg: String,
}

/// Build configuration driving the `#if` ladder in `createSystem`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildConfig {
    pub headless: bool,
    pub x11: bool,
    pub wayland: bool,
    pub wayland_dynload: bool,
    pub sdl: bool,
    pub win32: bool,
    pub apple: bool,
}

/// Stand-in environment for constructor success/failure and env vars.
#[derive(Clone, Debug, Default)]
pub struct CreateEnv {
    /// Backends whose constructor throws `std::runtime_error`.
    pub failing: Vec<(Backend, String)>,
    pub has_wayland_libraries: bool,
    pub wayland_display: Option<String>,
    pub x11_display: Option<String>,
    /// Whether `system_->init()` succeeds.
    pub init_succeeds: bool,
}
impl CreateEnv {
    fn try_create(&self, backend: Backend) -> Result<(), String> {
        match self.failing.iter().find(|(b, _)| *b == backend) {
            Some((_, msg)) => Err(msg.clone()),
            None => Ok(()),
        }
    }
}

/// Recorded OS/log actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SystemAction {
    Log(String),
    Created(Backend),
    Deleted(Backend),
    WaylandDynloadExit,
    Init(Backend),
    Disposed(Backend),
}

/// Model of the `GHOST_ISystem` statics.
#[derive(Clone, Debug)]
pub struct ISystem {
    system: Option<Backend>,
    backend_id: Option<&'static str>,
    backtrace_fn: Option<u64>,
    use_window_frame: bool,
    pub actions: Vec<SystemAction>,
}
impl Default for ISystem {
    fn default() -> Self {
        Self {
            system: None,
            backend_id: None,
            backtrace_fn: None,
            use_window_frame: true,
            actions: Vec::new(),
        }
    }
}
impl ISystem {
    pub fn new() -> Self {
        Self::default()
    }

    fn attempt(
        &mut self,
        attempted: &mut Vec<BackendInfo>,
        backend: Backend,
        verbose: bool,
        env: &CreateEnv,
    ) {
        attempted.push(BackendInfo { id: Some(backend.id()), failure_msg: String::new() });
        self.actions.push(SystemAction::Log(format!("Create {} system", backend.id())));
        match env.try_create(backend) {
            Ok(()) => {
                self.system = Some(backend);
                self.actions.push(SystemAction::Created(backend));
            }
            Err(msg) => {
                if verbose {
                    attempted.last_mut().expect("just pushed").failure_msg = msg;
                }
                self.actions.push(SystemAction::Deleted(backend));
                self.system = None;
            }
        }
    }

    /// `createSystem(verbose, background)`.
    pub fn create_system(
        &mut self,
        verbose: bool,
        _background: bool,
        build: BuildConfig,
        env: &CreateEnv,
    ) -> Success {
        let mut attempted: Vec<BackendInfo> = Vec::new();
        let success = if self.system.is_none() {
            if build.headless {
                // Pass: no backend attempted.
            } else if build.x11 && build.wayland {
                if env.has_wayland_libraries {
                    self.attempt(&mut attempted, Backend::Wayland, verbose, env);
                    if self.system.is_none() {
                        self.actions.push(SystemAction::Log(
                            "Wayland system not created, falling back to X11".to_string(),
                        ));
                        if build.wayland_dynload {
                            self.actions.push(SystemAction::WaylandDynloadExit);
                        }
                    }
                }
                if self.system.is_none() {
                    self.attempt(&mut attempted, Backend::X11, verbose, env);
                }
            } else if build.x11 {
                self.attempt(&mut attempted, Backend::X11, verbose, env);
            } else if build.wayland {
                if env.has_wayland_libraries {
                    self.attempt(&mut attempted, Backend::Wayland, verbose, env);
                    if self.system.is_none() && build.wayland_dynload {
                        self.actions.push(SystemAction::WaylandDynloadExit);
                    }
                }
            } else if build.sdl {
                self.attempt(&mut attempted, Backend::Sdl, verbose, env);
            } else if build.win32 {
                // Win32/Cocoa constructors cannot fail upstream.
                attempted.push(BackendInfo {
                    id: Some(Backend::Win32.id()),
                    failure_msg: String::new(),
                });
                self.system = Some(Backend::Win32);
                self.actions.push(SystemAction::Created(Backend::Win32));
            } else if build.apple {
                attempted.push(BackendInfo {
                    id: Some(Backend::Cocoa.id()),
                    failure_msg: String::new(),
                });
                self.system = Some(Backend::Cocoa);
                self.actions.push(SystemAction::Created(Backend::Cocoa));
            }

            if self.system.is_some() {
                self.backend_id = attempted.last().and_then(|b| b.id);
            } else if verbose {
                self.actions.push(SystemAction::Log(failure_report(&attempted)));
                // Wayland-only build with an X11 display present: hint.
                if build.wayland && !build.x11 && !build.headless {
                    let wl = env.wayland_display.as_deref().unwrap_or("");
                    let x11 = env.x11_display.as_deref().unwrap_or("");
                    if wl.is_empty() && !x11.is_empty() {
                        self.actions.push(SystemAction::Log(
                            "Built without X11 support, enable \"WITH_GHOST_X11\" build-option to use X11.\n"
                                .to_string(),
                        ));
                    }
                }
            }
            if self.system.is_some() {
                Success::Success
            } else {
                Success::Failure
            }
        } else {
            Success::Failure
        };
        // Upstream: `if (success) success = system_->init();`
        // Note the latent hazard: success with no system (headless pass
        // cannot reach it) would dereference null; guarded here.
        if success.is_success() {
            if let Some(backend) = self.system {
                self.actions.push(SystemAction::Init(backend));
                return if env.init_succeeds {
                    Success::Success
                } else {
                    Success::Failure
                };
            }
        }
        success
    }

    /// `createSystemBackground()`: graphical system first (unless
    /// headless build), then headless fallback.
    pub fn create_system_background(&mut self, build: BuildConfig, env: &CreateEnv) -> Success {
        let success = if self.system.is_none() {
            if !build.headless {
                self.actions.push(SystemAction::Log("Create background system".to_string()));
                let graphical = self.create_system(false, true, build, env);
                if graphical.is_success() {
                    return graphical;
                }
            }
            self.actions.push(SystemAction::Log("Create headless system".to_string()));
            self.system = Some(Backend::Headless);
            self.actions.push(SystemAction::Created(Backend::Headless));
            Success::Success
        } else {
            Success::Failure
        };
        if success.is_success() {
            if let Some(backend) = self.system {
                self.actions.push(SystemAction::Init(backend));
                return if env.init_succeeds {
                    Success::Success
                } else {
                    Success::Failure
                };
            }
        }
        success
    }

    /// `disposeSystem()`.
    pub fn dispose_system(&mut self) -> Success {
        self.actions.push(SystemAction::Log("Dispose system".to_string()));
        match self.system.take() {
            Some(backend) => {
                self.actions.push(SystemAction::Disposed(backend));
                Success::Success
            }
            None => Success::Failure,
        }
    }

    pub fn get_system(&self) -> Option<Backend> {
        self.system
    }
    pub fn get_system_backend(&self) -> Option<&'static str> {
        self.backend_id
    }
    pub fn get_backtrace_fn(&self) -> Option<u64> {
        self.backtrace_fn
    }
    pub fn set_backtrace_fn(&mut self, f: Option<u64>) {
        self.backtrace_fn = f;
    }
    pub fn get_use_window_frame(&self) -> bool {
        self.use_window_frame
    }
    pub fn set_use_window_frame(&mut self, use_window_frame: bool) {
        self.use_window_frame = use_window_frame;
    }
}

/// The verbose failure report, formatted as upstream builds it.
pub fn failure_report(attempted: &[BackendInfo]) -> String {
    let mut msg = String::from("Failed to initialize display for back-end(s): [");
    let mut show_messages = false;
    for (i, item) in attempted.iter().enumerate() {
        if i != 0 {
            msg.push_str(", ");
        }
        msg.push_str(&format!("'{}'", item.id.unwrap_or("")));
        if !item.failure_msg.is_empty() {
            show_messages = true;
        }
    }
    msg.push_str("]\n");
    if show_messages {
        for item in attempted {
            msg.push_str(&format!(
                "  '{}': {}\n",
                item.id.unwrap_or(""),
                if item.failure_msg.is_empty() { "<unknown>" } else { &item.failure_msg }
            ));
        }
    }
    msg
}

#[cfg(test)]
mod tests {
    use super::*;
    fn env() -> CreateEnv {
        CreateEnv { has_wayland_libraries: true, init_succeeds: true, ..Default::default() }
    }
    #[test]
    fn wayland_falls_back_to_x11() {
        let build = BuildConfig { x11: true, wayland: true, ..Default::default() };
        let mut e = env();
        e.failing.push((Backend::Wayland, "no compositor".to_string()));
        let mut sys = ISystem::new();
        assert_eq!(sys.create_system(true, false, build, &e), Success::Success);
        assert_eq!(sys.get_system(), Some(Backend::X11));
        assert_eq!(sys.get_system_backend(), Some("X11"));
        assert_eq!(sys.create_system(true, false, build, &e), Success::Failure);
        assert_eq!(sys.dispose_system(), Success::Success);
        assert_eq!(sys.dispose_system(), Success::Failure);
    }
    #[test]
    fn background_falls_back_to_headless() {
        let build = BuildConfig { x11: true, ..Default::default() };
        let mut e = env();
        e.failing.push((Backend::X11, "no display".to_string()));
        let mut sys = ISystem::new();
        assert_eq!(sys.create_system_background(build, &e), Success::Success);
        assert_eq!(sys.get_system(), Some(Backend::Headless));
    }
    #[test]
    fn report_format() {
        let attempted = vec![
            BackendInfo { id: Some("WAYLAND"), failure_msg: "boom".to_string() },
            BackendInfo { id: Some("X11"), failure_msg: String::new() },
        ];
        assert_eq!(
            failure_report(&attempted),
            "Failed to initialize display for back-end(s): ['WAYLAND', 'X11']\n  'WAYLAND': boom\n  'X11': <unknown>\n"
        );
    }
}
