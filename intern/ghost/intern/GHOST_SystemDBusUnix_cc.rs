//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemDBusUnix.cc`.
//!
//! Portal settings watcher implementation: session-bus availability
//! check (no auto-launch), private connection, match-rule
//! subscription, initial reads, signal filtering with deferred
//! callback flush, poll loop with stop pipe, detached-thread
//! shutdown. libdbus/poll/pipe calls are recorded actions over
//! stand-in messages; value decoding and lifecycle logic converted.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemDBusUnix.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 592;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: libdbus connection/dispatch, poll and stop-pipe are recorded stand-ins; subscription, value decoding, flush and shutdown logic converted";

pub const PORTAL_SERVICE: &str = "org.freedesktop.portal.Desktop";
pub const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
pub const PORTAL_SETTINGS_IFACE: &str = "org.freedesktop.portal.Settings";
pub const PORTAL_SETTINGS_CHANGED: &str = "SettingChanged";
/// Initial-read timeout; libdbus default (25 s) is too long, but the
/// portal may need D-Bus activation on first call.
pub const SETTING_READ_TIMEOUT_MS: i32 = 5000;

/// `GHOST_DBusValue`.
#[derive(Clone, Debug, PartialEq)]
pub enum DBusValue {
    Bool(bool),
    Int32(i32),
    Uint32(u32),
    Double(f64),
    String(String),
}

/// Stand-in D-Bus message argument (variant-wrapped or basic).
#[derive(Clone, Debug, PartialEq)]
pub enum DBusArg {
    Variant(Box<DBusArg>),
    Bool(bool),
    Int32(i32),
    Uint32(u32),
    Double(f64),
    String(String),
    /// Any other D-Bus type: unsupported, decoding fails.
    Other(char),
}

/// `value_from_iter` + `value_from_variant`: unwrap variants, then
/// accept bool/int32/uint32/double/string only.
pub fn value_from_variant(arg: &DBusArg) -> Option<DBusValue> {
    match arg {
        DBusArg::Variant(inner) => value_from_variant(inner),
        DBusArg::Bool(v) => Some(DBusValue::Bool(*v)),
        DBusArg::Int32(v) => Some(DBusValue::Int32(*v)),
        DBusArg::Uint32(v) => Some(DBusValue::Uint32(*v)),
        DBusArg::Double(v) => Some(DBusValue::Double(*v)),
        DBusArg::String(v) => Some(DBusValue::String(v.clone())),
        DBusArg::Other(_) => None,
    }
}

/// `session_bus_is_available`: explicit address wins (`/dev/null`
/// disables), else the well-known `$XDG_RUNTIME_DIR/bus` socket must
/// exist. Avoids libdbus auto-launching a daemon (and hanging).
pub fn session_bus_is_available(
    session_bus_address: Option<&str>,
    runtime_dir: Option<&str>,
    runtime_bus_is_socket: bool,
) -> bool {
    if let Some(address) = session_bus_address {
        if !address.is_empty() {
            return address != "/dev/null";
        }
    }
    match runtime_dir {
        Some(dir) if !dir.is_empty() => runtime_bus_is_socket,
        _ => false,
    }
}

/// Match rule for one setting subscription.
pub fn match_rule(name_space: &str, key: &str) -> String {
    format!(
        "type='signal',interface='{PORTAL_SETTINGS_IFACE}',member='{PORTAL_SETTINGS_CHANGED}',arg0='{name_space}',arg1='{key}'"
    )
}

/// One registered setting (callback recorded as delivered values).
#[derive(Clone, Debug, Default)]
pub struct Setting {
    pub name_space: String,
    pub key: String,
    pub delivered: Vec<DBusValue>,
}

/// Recorded bus/thread actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DBusAction {
    DynloadInit,
    StopPipeOpen,
    ThreadSpawn,
    BusConnectPrivate,
    AddMatch(String),
    AddFilter,
    FlushConnection,
    ReadSetting { name_space: String, key: String, timeout_ms: i32 },
    Poll { timeout_ms: i32 },
    CloseConnection,
    UnrefConnection,
    StopPipeCloseWrite,
    ThreadDetach,
}

/// Watcher shared state (`Data`) plus thread bookkeeping.
#[derive(Clone, Debug, Default)]
pub struct SystemDBusUnix {
    pub settings: Vec<Setting>,
    pub stop: bool,
    pub initial_done: bool,
    pending: Vec<(usize, DBusValue)>,
    thread_started: bool,
    stop_pipe_open: bool,
    pub actions: Vec<DBusAction>,
    pub logs: Vec<String>,
}
impl SystemDBusUnix {
    pub fn new() -> Self {
        Self::default()
    }

    /// `setting_add`: before `start` only (asserted upstream).
    pub fn setting_add(&mut self, name_space: &str, key: &str) {
        debug_assert!(!self.thread_started);
        if self.thread_started {
            return;
        }
        self.settings.push(Setting {
            name_space: name_space.to_string(),
            key: key.to_string(),
            delivered: Vec::new(),
        });
    }

    /// `start`: no settings / no bus / dynload failure / pipe failure
    /// all mean no thread and no callbacks.
    pub fn start(
        &mut self,
        session_bus_address: Option<&str>,
        runtime_dir: Option<&str>,
        runtime_bus_is_socket: bool,
        dynload_ok: bool,
        stop_pipe_ok: bool,
    ) -> bool {
        if self.settings.is_empty() {
            return false;
        }
        if !session_bus_is_available(session_bus_address, runtime_dir, runtime_bus_is_socket) {
            return false;
        }
        self.actions.push(DBusAction::DynloadInit);
        if !dynload_ok {
            return false;
        }
        // Pipe created here so the destructor can always rely on it.
        self.actions.push(DBusAction::StopPipeOpen);
        if !stop_pipe_ok {
            return false;
        }
        self.stop_pipe_open = true;
        self.thread_started = true;
        self.actions.push(DBusAction::ThreadSpawn);
        true
    }

    /// Destructor: set stop, close pipe write end (POLLHUP wakes the
    /// poll), detach rather than join — a quiet bus must not hold up
    /// exit; shared data outlives the watcher.
    pub fn shutdown(&mut self) {
        if !self.thread_started {
            return;
        }
        self.stop = true;
        if self.stop_pipe_open {
            self.actions.push(DBusAction::StopPipeCloseWrite);
            self.stop_pipe_open = false;
        }
        self.actions.push(DBusAction::ThreadDetach);
        self.thread_started = false;
    }

    /// `wait_initial` result once the thread state is known: false
    /// without a thread, else whether initial delivery completed.
    pub fn wait_initial(&self, _timeout_ms: i32) -> bool {
        self.thread_started && self.initial_done
    }

    fn initial_done_set(&mut self) {
        self.initial_done = true;
    }

    /// `settings_subscribe`: one match rule per setting, then filter.
    /// Any match failure aborts the watch.
    pub fn subscribe(&mut self, failing_match: Option<usize>, filter_ok: bool) -> bool {
        for (i, setting) in self.settings.iter().enumerate() {
            self.actions
                .push(DBusAction::AddMatch(match_rule(&setting.name_space, &setting.key)));
            if failing_match == Some(i) {
                self.logs.push(format!(
                    "unable to subscribe to {}/{}",
                    setting.name_space, setting.key
                ));
                return false;
            }
        }
        self.actions.push(DBusAction::AddFilter);
        if !filter_ok {
            self.logs.push("unable to add the signal filter".to_string());
            return false;
        }
        self.actions.push(DBusAction::FlushConnection);
        true
    }

    /// `filter_func`: queue `SettingChanged (s, s, v)` values for the
    /// first matching setting; malformed signals are swallowed as
    /// handled, non-matching signals pass through unhandled.
    /// Returns whether the message was handled.
    pub fn filter_signal(
        &mut self,
        interface: &str,
        member: &str,
        args: &[DBusArg],
    ) -> bool {
        if interface != PORTAL_SETTINGS_IFACE || member != PORTAL_SETTINGS_CHANGED {
            return false;
        }
        let (Some(DBusArg::String(name_space)), Some(DBusArg::String(key)), Some(value_arg)) =
            (args.first(), args.get(1), args.get(2))
        else {
            return true;
        };
        for (i, setting) in self.settings.iter().enumerate() {
            if setting.name_space != *name_space || setting.key != *key {
                continue;
            }
            match value_from_variant(value_arg) {
                Some(value) => self.pending.push((i, value)),
                None => self.logs.push(format!(
                    "unexpected value type in change signal for {name_space}/{key}"
                )),
            }
            break;
        }
        true
    }

    /// `settings_changed_flush`: callbacks run outside the filter (no
    /// D-Bus lock held) and are skipped once stopping.
    pub fn flush_pending(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        if !self.stop {
            for (index, value) in std::mem::take(&mut self.pending) {
                self.settings[index].delivered.push(value);
            }
        } else {
            self.pending.clear();
        }
    }

    /// Thread body (`thread_run` + `thread_watch`): connect privately
    /// (shared connection would steal other libraries' messages),
    /// subscribe before reading (no missed changes), read each
    /// setting, flush, mark initial done, then dispatch until stop
    /// or disconnect. `initial_values` stands in for portal replies;
    /// `dispatch_rounds` models poll/dispatch iterations.
    pub fn thread_run(
        &mut self,
        connect_ok: bool,
        initial_values: &[Option<DBusArg>],
        dispatch_rounds: usize,
        bus_hung_up: bool,
    ) {
        self.actions.push(DBusAction::BusConnectPrivate);
        if !connect_ok {
            self.initial_done_set();
            return;
        }
        if self.subscribe(None, true) {
            for (i, setting) in self.settings.iter().enumerate() {
                if self.stop {
                    break;
                }
                self.actions.push(DBusAction::ReadSetting {
                    name_space: setting.name_space.clone(),
                    key: setting.key.clone(),
                    timeout_ms: SETTING_READ_TIMEOUT_MS,
                });
                if let Some(Some(arg)) = initial_values.get(i) {
                    match value_from_variant(arg) {
                        Some(value) => self.pending.push((i, value)),
                        None => self.logs.push(format!(
                            "unexpected value type reading {}/{}",
                            setting.name_space, setting.key
                        )),
                    }
                }
            }
            self.flush_pending();
            self.initial_done_set();
            // Dispatch loop: drain queued messages before blocking in
            // poll on (bus fd, stop pipe); EINTR retries, hangup ends.
            for _ in 0..dispatch_rounds {
                if self.stop || bus_hung_up {
                    break;
                }
                self.flush_pending();
                self.actions.push(DBusAction::Poll { timeout_ms: -1 });
            }
        }
        // Private connection: close before dropping the last reference.
        self.actions.push(DBusAction::CloseConnection);
        self.actions.push(DBusAction::UnrefConnection);
        self.initial_done_set();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bus_availability() {
        assert!(session_bus_is_available(Some("unix:path=/run/bus"), None, false));
        assert!(!session_bus_is_available(Some("/dev/null"), Some("/run"), true));
        assert!(session_bus_is_available(None, Some("/run/user/1000"), true));
        assert!(!session_bus_is_available(Some(""), None, true));
        assert!(!session_bus_is_available(None, Some(""), true));
    }
    #[test]
    fn value_decoding() {
        let nested = DBusArg::Variant(Box::new(DBusArg::Variant(Box::new(
            DBusArg::Uint32(2),
        ))));
        assert_eq!(value_from_variant(&nested), Some(DBusValue::Uint32(2)));
        assert_eq!(value_from_variant(&DBusArg::Other('a')), None);
    }
    #[test]
    fn watcher_flow() {
        let mut w = SystemDBusUnix::new();
        w.setting_add("org.freedesktop.appearance", "color-scheme");
        assert!(w.start(Some("unix:path=/run/bus"), None, false, true, true));
        w.thread_run(
            true,
            &[Some(DBusArg::Variant(Box::new(DBusArg::Uint32(1))))],
            1,
            false,
        );
        assert!(w.wait_initial(0));
        assert_eq!(w.settings[0].delivered, vec![DBusValue::Uint32(1)]);
        assert!(w.filter_signal(
            PORTAL_SETTINGS_IFACE,
            PORTAL_SETTINGS_CHANGED,
            &[
                DBusArg::String("org.freedesktop.appearance".to_string()),
                DBusArg::String("color-scheme".to_string()),
                DBusArg::Variant(Box::new(DBusArg::Uint32(2))),
            ],
        ));
        w.flush_pending();
        assert_eq!(w.settings[0].delivered.len(), 2);
        assert!(!w.filter_signal("other", "signal", &[]));
        w.shutdown();
        assert!(w.actions.contains(&DBusAction::ThreadDetach));
    }
}
