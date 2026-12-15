//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_NDOFManagerUnix.cc`.
//!
//! Linux NDOF via spacenavd/libspnav: socket probe, `lsusb` device
//! identification, event polling with axis conversion, and the
//! finish-glitch workaround. Socket/process/library calls are recorded
//! actions over stand-in inputs; parsing and timing logic is converted.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_NDOFManagerUnix.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 161;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: libspnav calls, socket access check and lsusb popen are recorded stand-ins; event conversion and finish-glitch timing converted";

pub const SPNAV_SOCK_PATH_DEFAULT: &str = "/var/run/spnav.sock";
/// Idle threshold of the finish-glitch workaround.
pub const MOTION_TEST_IDLE_MS: u64 = 100;
pub const MAX_LINE_LENGTH: usize = 100;

/// `spnav_sock_path_get`: `SPNAV_SOCKET` env override (libspnav 1.2
/// convention), else the default socket path.
pub fn spnav_sock_path_get(env_value: Option<&str>) -> &str {
    env_value.unwrap_or(SPNAV_SOCK_PATH_DEFAULT)
}

/// Parse one `lsusb` line: `Bus %*d Device %*d: ID %hx:%hx`.
pub fn parse_lsusb_line(line: &str) -> Option<(u16, u16)> {
    let rest = line.strip_prefix("Bus ")?;
    let (bus, rest) = rest.split_once(' ')?;
    bus.parse::<u32>().ok()?;
    let rest = rest.strip_prefix("Device ")?;
    let (device, rest) = rest.split_once(':')?;
    device.trim().parse::<u32>().ok()?;
    let ids = rest.trim().strip_prefix("ID ")?.trim();
    let (vendor, product) = ids.split_once(':')?;
    Some((
        u16::from_str_radix(vendor.trim(), 16).ok()?,
        u16::from_str_radix(product.trim(), 16).ok()?,
    ))
}

/// First recognised device in `lsusb` output; upstream stops at the
/// first `setDevice` success. `recognise` stands in for that call.
pub fn find_device_in_lsusb(
    output: &str,
    mut recognise: impl FnMut(u16, u16) -> bool,
) -> Option<(u16, u16)> {
    for line in output.lines() {
        let line = &line[..line.len().min(MAX_LINE_LENGTH)];
        if let Some((vendor, product)) = parse_lsusb_line(line) {
            if recognise(vendor, product) {
                return Some((vendor, product));
            }
        }
    }
    None
}

/// Polled spacenav event in device coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpnavEvent {
    Motion { x: i32, y: i32, z: i32, rx: i32, ry: i32, rz: i32 },
    Button { number: i32, press: bool },
}

/// Recorded library/process actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnixNdofAction {
    AccessSocket(String),
    SpnavOpen,
    SpnavClientName(&'static str),
    LsusbScan,
    SetDevice(u16, u16),
    SpnavClose,
    UpdateTranslation([i32; 3], u64),
    UpdateRotation([i32; 3], u64),
    UpdateButtonRaw(i32, bool, u64),
}

/// `GHOST_NDOFManagerUnix` model.
#[derive(Clone, Debug, Default)]
pub struct NdofManagerUnix {
    available: bool,
    /// Finish-glitch workaround state (file statics upstream, so it
    /// survives across managers; kept per-instance here).
    motion_test_prev: bool,
    motion_test_prev_time: u64,
    pub actions: Vec<UnixNdofAction>,
    pub logs: Vec<String>,
}
impl NdofManagerUnix {
    /// Constructor probe: socket must exist and `spnav_open` succeed
    /// before the `lsusb` identification scan runs.
    pub fn new(
        env_socket: Option<&str>,
        socket_exists: bool,
        spnav_open_succeeds: bool,
        lsusb_output: &str,
        mut recognise: impl FnMut(u16, u16) -> bool,
    ) -> Self {
        let mut manager = Self::default();
        let path = spnav_sock_path_get(env_socket).to_string();
        manager.actions.push(UnixNdofAction::AccessSocket(path.clone()));
        if !socket_exists {
            manager.logs.push(format!("'spacenavd' not found at \"{path}\""));
            return manager;
        }
        manager.actions.push(UnixNdofAction::SpnavOpen);
        if spnav_open_succeeds {
            manager.logs.push(format!("'spacenavd' found at\"{path}\""));
            manager.available = true;
            manager.actions.push(UnixNdofAction::SpnavClientName("blender"));
            manager.actions.push(UnixNdofAction::LsusbScan);
            if let Some((vendor, product)) = find_device_in_lsusb(lsusb_output, &mut recognise) {
                manager.actions.push(UnixNdofAction::SetDevice(vendor, product));
            }
        }
        manager
    }

    /// Destructor: `spnav_close` only when available.
    pub fn shutdown(&mut self) {
        if self.available {
            self.actions.push(UnixNdofAction::SpnavClose);
            self.available = false;
        }
    }

    pub fn available(&self) -> bool {
        self.available
    }

    /// `processEvents`: drain polled events, converting axes to
    /// Blender view coordinates, then run the finish-glitch
    /// workaround: if motion stopped at least 100 ms ago, inject a
    /// zero-motion sample so the manager reaches the finished state
    /// instead of producing a huge `dt` on the next real event.
    pub fn process_events(&mut self, events: &[SpnavEvent], now_ms: u64) -> bool {
        let mut any_processed = false;
        if !self.available {
            return false;
        }
        let mut motion_test = false;
        for event in events {
            match *event {
                SpnavEvent::Motion { x, y, z, rx, ry, rz } => {
                    self.actions
                        .push(UnixNdofAction::UpdateTranslation([x, y, -z], now_ms));
                    self.actions
                        .push(UnixNdofAction::UpdateRotation([-rx, -ry, rz], now_ms));
                    motion_test = true;
                    self.motion_test_prev_time = now_ms;
                }
                SpnavEvent::Button { number, press } => {
                    self.actions
                        .push(UnixNdofAction::UpdateButtonRaw(number, press, now_ms));
                }
            }
            any_processed = true;
        }
        if self.motion_test_prev && !motion_test {
            debug_assert!(self.motion_test_prev_time <= now_ms);
            if now_ms.saturating_sub(self.motion_test_prev_time) < MOTION_TEST_IDLE_MS {
                // Re-check on the next call.
                motion_test = true;
            } else {
                self.actions.push(UnixNdofAction::UpdateTranslation([0, 0, 0], now_ms));
                self.actions.push(UnixNdofAction::UpdateRotation([0, 0, 0], now_ms));
                any_processed = true;
            }
        }
        self.motion_test_prev = motion_test;
        any_processed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lsusb_parsing() {
        assert_eq!(
            parse_lsusb_line("Bus 001 Device 004: ID 046d:c62b Logitech, Inc."),
            Some((0x046d, 0xc62b))
        );
        assert_eq!(parse_lsusb_line("garbage"), None);
        let out = "Bus 001 Device 002: ID 046d:c077 Mouse\n\
                   Bus 001 Device 004: ID 256f:c633 3Dconnexion";
        assert_eq!(
            find_device_in_lsusb(out, |v, _| v == 0x256f),
            Some((0x256f, 0xc633))
        );
    }
    #[test]
    fn probe_and_glitch_workaround() {
        let mut m = NdofManagerUnix::new(None, true, true, "", |_, _| false);
        assert!(m.available());
        let motion = [SpnavEvent::Motion { x: 1, y: 2, z: 3, rx: 4, ry: 5, rz: 6 }];
        assert!(m.process_events(&motion, 1000));
        // Too soon: no zero sample yet.
        assert!(!m.process_events(&[], 1050));
        // Idle past the threshold: zero sample injected.
        assert!(m.process_events(&[], 1200));
        assert!(matches!(
            m.actions.last(),
            Some(UnixNdofAction::UpdateRotation([0, 0, 0], 1200))
        ));
        let missing = NdofManagerUnix::new(Some("/tmp/sock"), false, false, "", |_, _| false);
        assert!(!missing.available());
    }
}
