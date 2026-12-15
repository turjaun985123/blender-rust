//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemDBusUnix.hh`.
//!
//! XDG Desktop Portal settings watcher declaration: any number of
//! registered settings share one session-bus connection and background
//! thread; callbacks fire for the initial value and every change, and
//! never after destruction begins. Nothing runs on the calling thread.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemDBusUnix.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 92;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// `GHOST_DBusValue`: the supported portal setting value types.
#[derive(Clone, Debug, PartialEq)]
pub enum DBusValue {
    Bool(bool),
    Int32(i32),
    Uint32(u32),
    Double(f64),
    String(String),
}

/// Setting-change callback, invoked from the background thread.
pub type SettingChangedFn = Box<dyn Fn(&DBusValue) + Send>;

/// One registered setting.
pub struct Setting {
    pub name_space: String,
    pub key: String,
    pub on_change: SettingChangedFn,
}

/// Shared watcher state (`Data`, shared with the background thread).
#[derive(Default)]
pub struct WatcherData {
    pub settings: Vec<Setting>,
    pub stop: bool,
    pub initial_done: bool,
}

/// `GHOST_SystemDBusUnix` declaration model. The thread itself is in
/// the `.cc` twin; start/wait semantics are modelled over shared
/// state so callers see the same contract.
pub struct SystemDBusUnix {
    pub data: Arc<(Mutex<WatcherData>, Condvar)>,
    started: bool,
}
impl Default for SystemDBusUnix {
    fn default() -> Self {
        Self::new()
    }
}
impl SystemDBusUnix {
    pub fn new() -> Self {
        Self {
            data: Arc::new((Mutex::new(WatcherData::default()), Condvar::new())),
            started: false,
        }
    }

    /// Register a setting to watch; must be called before `start`
    /// (asserted upstream, ignored after start here).
    pub fn setting_add(
        &mut self,
        name_space: &str,
        key: &str,
        on_change: SettingChangedFn,
    ) {
        debug_assert!(!self.started, "Settings must be added before starting the watcher");
        if self.started {
            return;
        }
        let (lock, _) = &*self.data;
        lock.lock().expect("watcher mutex").settings.push(Setting {
            name_space: name_space.to_string(),
            key: key.to_string(),
            on_change,
        });
    }

    pub fn setting_count(&self) -> usize {
        self.data.0.lock().expect("watcher mutex").settings.len()
    }

    /// Start watching. False when DBus is unusable (no settings, no
    /// session bus, library missing): no thread, no callbacks ever.
    /// `bus_available` stands in for those platform checks.
    pub fn start(&mut self, bus_available: bool) -> bool {
        if self.setting_count() == 0 || !bus_available {
            return false;
        }
        self.started = true;
        true
    }

    pub fn is_started(&self) -> bool {
        self.started
    }

    /// Block until initial values are delivered or `timeout_ms`
    /// elapses. False immediately when no thread was started.
    pub fn wait_initial(&self, timeout_ms: i32) -> bool {
        if !self.started {
            return false;
        }
        let (lock, cond) = &*self.data;
        let guard = lock.lock().expect("watcher mutex");
        let timeout = Duration::from_millis(timeout_ms.max(0) as u64);
        let (guard, _) = cond
            .wait_timeout_while(guard, timeout, |data| !data.initial_done)
            .expect("watcher condvar");
        guard.initial_done
    }

    /// Mark initial delivery complete and wake waiters (thread side).
    pub fn mark_initial_done(&self) {
        let (lock, cond) = &*self.data;
        lock.lock().expect("watcher mutex").initial_done = true;
        cond.notify_all();
    }

    /// Destructor side: stop callbacks from running or starting.
    pub fn stop(&mut self) {
        self.data.0.lock().expect("watcher mutex").stop = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn watcher_contract() {
        let mut watcher = SystemDBusUnix::new();
        assert!(!watcher.start(true));
        assert!(!watcher.wait_initial(0));
        watcher.setting_add(
            "org.freedesktop.appearance",
            "color-scheme",
            Box::new(|_| {}),
        );
        assert_eq!(watcher.setting_count(), 1);
        assert!(!watcher.start(false));
        assert!(watcher.start(true));
        assert!(!watcher.wait_initial(1));
        watcher.mark_initial_done();
        assert!(watcher.wait_initial(0));
    }
}
