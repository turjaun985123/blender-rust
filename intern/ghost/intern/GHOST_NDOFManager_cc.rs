//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_NDOFManager.cc`.
//!
//! NDOF (3D mouse) core: device identification by USB vendor/product,
//! HID button maps, button/key event generation, and the motion-event
//! state machine with dead zone. Events are recorded over a stand-in
//! window id instead of being pushed into a live system queue.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_NDOFManager.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 775;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// `NDOF_DeviceT` discriminants in upstream order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum NdofDevice {
    #[default]
    UnknownDevice = 0,
    SpaceNavigator = 1,
    SpaceExplorer = 2,
    SpacePilotPro = 3,
    SpaceMousePro = 4,
    SpaceMouseWireless = 5,
    SpaceMouseProWireless = 6,
    SpaceMouseEnterprise = 7,
    KeyboardPro = 8,
    NumpadPro = 9,
    SpacePilot = 10,
    Spaceball5000 = 11,
    SpaceTraveler = 12,
}

/// Printable progress names, aligned with `GHOST_TProgress`.
pub const PROGRESS_NAMES: [&str; 5] = [
    "not started",
    "starting",
    "in progress",
    "finishing",
    "finished",
];

/// Device names as upstream indexes them. Note the upstream table
/// order (SpacePilot/Spaceball/SpaceTraveler before Keyboard/Numpad)
/// does not match the enum order, so those five log names are
/// shifted; reproduced as-is and flagged here.
pub const DEVICE_NAMES: [&str; 13] = [
    "UnknownDevice",
    "SpaceNavigator",
    "SpaceExplorer",
    "SpacePilotPro",
    "SpaceMousePro",
    "SpaceMouseWireless",
    "SpaceMouseProWireless",
    "SpaceMouseEnterprise",
    "SpacePilot",
    "Spaceball5000",
    "SpaceTraveler",
    "Keyboard Pro",
    "Numpad Pro",
];

/// `GHOST_NDOF_ButtonT` codes used by this file.
pub mod button {
    pub const NONE: i32 = -1;
    pub const INVALID: i32 = 0;
    pub const MENU: i32 = 1;
    pub const FIT: i32 = 2;
    pub const TOP: i32 = 3;
    pub const LEFT: i32 = 4;
    pub const RIGHT: i32 = 5;
    pub const FRONT: i32 = 6;
    pub const BOTTOM: i32 = 7;
    pub const BACK: i32 = 8;
    pub const ROLL_CW: i32 = 9;
    pub const ROLL_CCW: i32 = 10;
    pub const ISO1: i32 = 11;
    pub const ISO2: i32 = 12;
    pub const B1: i32 = 13;
    pub const B2: i32 = 14;
    pub const B3: i32 = 15;
    pub const B4: i32 = 16;
    pub const B5: i32 = 17;
    pub const B6: i32 = 18;
    pub const B7: i32 = 19;
    pub const B8: i32 = 20;
    pub const B9: i32 = 21;
    pub const B10: i32 = 22;
    pub const ESC: i32 = 23;
    pub const ALT: i32 = 24;
    pub const SHIFT: i32 = 25;
    pub const CTRL: i32 = 26;
    pub const ROTATE: i32 = 27;
    pub const PANZOOM: i32 = 28;
    pub const DOMINANT: i32 = 29;
    pub const PLUS: i32 = 30;
    pub const MINUS: i32 = 31;
    pub const SPIN_CW: i32 = 32;
    pub const SPIN_CCW: i32 = 33;
    pub const TILT_CW: i32 = 34;
    pub const TILT_CCW: i32 = 35;
    pub const ENTER: i32 = 36;
    pub const DELETE: i32 = 37;
    pub const KBP_F1: i32 = 41;
    pub const KBP_F12: i32 = 52;
    pub const B11: i32 = 77;
    pub const B12: i32 = 78;
    pub const V1: i32 = 103;
    pub const V2: i32 = 104;
    pub const V3: i32 = 105;
    pub const SAVE_V1: i32 = 139;
    pub const SAVE_V2: i32 = 140;
    pub const SAVE_V3: i32 = 141;
    pub const TAB: i32 = 175;
    pub const SPACE: i32 = 176;
    pub const NP_F1: i32 = 229;
    pub const NP_F4: i32 = 232;
    pub const USER: i32 = 0x10000;
}

/// Printable button names (subset keyed by code, for logging).
pub fn button_name(code: i32) -> Option<&'static str> {
    use button::*;
    Some(match code {
        INVALID => "NDOF_BUTTON_INVALID",
        MENU => "NDOF_BUTTON_MENU",
        FIT => "NDOF_BUTTON_FIT",
        TOP => "NDOF_BUTTON_TOP",
        LEFT => "NDOF_BUTTON_LEFT",
        RIGHT => "NDOF_BUTTON_RIGHT",
        FRONT => "NDOF_BUTTON_FRONT",
        BOTTOM => "NDOF_BUTTON_BOTTOM",
        BACK => "NDOF_BUTTON_BACK",
        ROLL_CW => "NDOF_BUTTON_ROLL_CW",
        ROLL_CCW => "NDOF_BUTTON_ROLL_CCW",
        SPIN_CW => "NDOF_BUTTON_SPIN_CW",
        SPIN_CCW => "NDOF_BUTTON_SPIN_CCW",
        TILT_CW => "NDOF_BUTTON_TILT_CW",
        TILT_CCW => "NDOF_BUTTON_TILT_CCW",
        ISO1 => "NDOF_BUTTON_ISO1",
        ISO2 => "NDOF_BUTTON_ISO2",
        B1 => "NDOF_BUTTON_1",
        B2 => "NDOF_BUTTON_2",
        B3 => "NDOF_BUTTON_3",
        B4 => "NDOF_BUTTON_4",
        B5 => "NDOF_BUTTON_5",
        B6 => "NDOF_BUTTON_6",
        B7 => "NDOF_BUTTON_7",
        B8 => "NDOF_BUTTON_8",
        B9 => "NDOF_BUTTON_9",
        B10 => "NDOF_BUTTON_10",
        B11 => "NDOF_BUTTON_11",
        B12 => "NDOF_BUTTON_12",
        ESC => "NDOF_BUTTON_ESC",
        ALT => "NDOF_BUTTON_ALT",
        SHIFT => "NDOF_BUTTON_SHIFT",
        CTRL => "NDOF_BUTTON_CTRL",
        ENTER => "NDOF_BUTTON_ENTER",
        DELETE => "NDOF_BUTTON_DELETE",
        TAB => "NDOF_BUTTON_TAB",
        SPACE => "NDOF_BUTTON_SPACE",
        ROTATE => "NDOF_BUTTON_ROTATE",
        PANZOOM => "NDOF_BUTTON_PANZOOM",
        DOMINANT => "NDOF_BUTTON_DOMINANT",
        PLUS => "NDOF_BUTTON_PLUS",
        MINUS => "NDOF_BUTTON_MINUS",
        V1 => "NDOF_BUTTON_V1",
        V2 => "NDOF_BUTTON_V2",
        V3 => "NDOF_BUTTON_V3",
        SAVE_V1 => "NDOF_BUTTON_SAVE_V1",
        SAVE_V2 => "NDOF_BUTTON_SAVE_V2",
        SAVE_V3 => "NDOF_BUTTON_SAVE_V3",
        _ => return None,
    })
}

/// Shared 3Dconnexion HID map (SpacePilotPro uses all of it;
/// SpaceMouse Pro / SpaceNavigator use masked subsets).
pub const HID_MAP_SHARED_3DX: [i32; 31] = [
    button::MENU, button::FIT, button::TOP, button::LEFT, button::RIGHT,
    button::FRONT, button::BOTTOM, button::BACK, button::ROLL_CW,
    button::ROLL_CCW, button::ISO1, button::ISO2, button::B1, button::B2,
    button::B3, button::B4, button::B5, button::B6, button::B7, button::B8,
    button::B9, button::B10, button::ESC, button::ALT, button::SHIFT,
    button::CTRL, button::ROTATE, button::PANZOOM, button::DOMINANT,
    button::PLUS, button::MINUS,
];

pub const HID_MAP_SPACE_EXPLORER: [i32; 15] = [
    button::B1, button::B2, button::TOP, button::LEFT, button::RIGHT,
    button::FRONT, button::ESC, button::ALT, button::SHIFT, button::CTRL,
    button::FIT, button::MENU, button::PLUS, button::MINUS, button::ROTATE,
];

/// Older SpacePilot (sans Pro); last entry is the CONFIG button.
pub const HID_MAP_SPACE_PILOT: [i32; 21] = [
    button::B1, button::B2, button::B3, button::B4, button::B5, button::B6,
    button::TOP, button::LEFT, button::RIGHT, button::FRONT, button::ESC,
    button::ALT, button::SHIFT, button::CTRL, button::FIT, button::MENU,
    button::PLUS, button::MINUS, button::DOMINANT, button::ROTATE,
    button::INVALID,
];

pub const HID_MAP_GENERIC: [i32; 9] = [
    button::B1, button::B2, button::B3, button::B4, button::B5, button::B6,
    button::B7, button::B8, button::B9,
];

pub const GENERIC_BUTTON_COUNT: i32 = HID_MAP_GENERIC.len() as i32;
pub const NDOF_TIME_DELTA_STARTING: f32 = 0.0125;

/// Mirrors `GHOST_TProgress`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Progress {
    #[default]
    NotStarted = 0,
    Starting = 1,
    InProgress = 2,
    Finishing = 3,
    Finished = 4,
}

/// `NDOF_Button_Type`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NdofButtonType {
    #[default]
    ShortButton,
    LongButton,
}

/// Devices using bitmask button reporting.
pub const BITMASK_DEVICES: [NdofDevice; 9] = [
    NdofDevice::SpaceNavigator,
    NdofDevice::SpaceExplorer,
    NdofDevice::SpacePilotPro,
    NdofDevice::SpaceMousePro,
    NdofDevice::SpaceMouseWireless,
    NdofDevice::SpaceMouseProWireless,
    NdofDevice::SpacePilot,
    NdofDevice::Spaceball5000,
    NdofDevice::SpaceTraveler,
];

/// Recorded GHOST event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NdofEvent {
    Button { time: u64, window: u64, button: i32, press: bool },
    Key { time: u64, window: u64, key: i32, press: bool },
    Motion {
        time: u64,
        window: u64,
        tx: f32,
        ty: f32,
        tz: f32,
        rx: f32,
        ry: f32,
        rz: f32,
        dt: f32,
        progress: Progress,
    },
}

/// Keyboard-mapped NDOF buttons (`GHOST_TKey` values; Esc/Enter/Delete/
/// Tab/Space are ASCII-range, modifiers from `0x100`).
pub fn keyboard_key_from_button(code: i32) -> Option<i32> {
    Some(match code {
        button::ESC => 0x1B,
        button::ENTER => 0x0D,
        button::DELETE => 0x116,
        button::TAB => 0x09,
        button::SPACE => ' ' as i32,
        button::ALT => 0x104,
        button::SHIFT => 0x100,
        button::CTRL => 0x102,
        _ => return None,
    })
}

/// `GHOST_NDOFManager` core state.
#[derive(Clone, Debug)]
pub struct NdofManager {
    pub device_type: NdofDevice,
    pub hid_map_button_num: i32,
    pub hid_map_button_mask: i32,
    pub hid_map: &'static [i32],
    pub translation: [i32; 3],
    pub rotation: [i32; 3],
    pub button_depressed: i32,
    pub pressed_buttons_cache: [i32; 6],
    pub pressed_long_buttons_cache: [i32; 6],
    pub motion_time: u64,
    pub motion_time_prev: u64,
    pub motion_state: Progress,
    pub motion_event_pending: bool,
    pub motion_dead_zone: f32,
    /// Stand-in active window; `None` drops events like upstream.
    pub active_window: Option<u64>,
    pub events: Vec<NdofEvent>,
    pub logs: Vec<String>,
}
impl Default for NdofManager {
    fn default() -> Self {
        Self::new()
    }
}
impl NdofManager {
    pub fn new() -> Self {
        Self {
            device_type: NdofDevice::UnknownDevice,
            hid_map_button_num: GENERIC_BUTTON_COUNT,
            hid_map_button_mask: 0,
            hid_map: &HID_MAP_GENERIC,
            translation: [0; 3],
            rotation: [0; 3],
            button_depressed: 0,
            pressed_buttons_cache: [0; 6],
            pressed_long_buttons_cache: [0; 6],
            motion_time: 0,
            motion_time_prev: 0,
            motion_state: Progress::NotStarted,
            motion_event_pending: false,
            motion_dead_zone: 0.0,
            active_window: None,
            events: Vec::new(),
            logs: Vec::new(),
        }
    }

    /// `setDevice`: identify by USB ids. Call until it returns true;
    /// each call forgets the previously found device. Unknown devices
    /// keep generic behaviour (motion works, buttons 1-9).
    pub fn set_device(&mut self, vendor_id: u16, product_id: u16) -> bool {
        self.device_type = NdofDevice::UnknownDevice;
        self.hid_map = &HID_MAP_GENERIC;
        self.hid_map_button_num = GENERIC_BUTTON_COUNT;
        self.hid_map_button_mask = 0;
        match vendor_id {
            0x046D => match product_id {
                0xC626 | 0xC628 => {
                    self.device_type = NdofDevice::SpaceNavigator;
                    self.hid_map_button_num = 2;
                    self.hid_map = &HID_MAP_SHARED_3DX;
                }
                0xC627 => {
                    self.device_type = NdofDevice::SpaceExplorer;
                    self.hid_map_button_num = 15;
                    self.hid_map = &HID_MAP_SPACE_EXPLORER;
                }
                0xC629 => {
                    self.device_type = NdofDevice::SpacePilotPro;
                    self.hid_map_button_num = 31;
                    self.hid_map = &HID_MAP_SHARED_3DX;
                }
                0xC62B => {
                    self.device_type = NdofDevice::SpaceMousePro;
                    self.hid_map_button_num = 27;
                    self.hid_map_button_mask = 0x07C0_F137;
                    self.hid_map = &HID_MAP_SHARED_3DX;
                }
                0xC625 => {
                    self.device_type = NdofDevice::SpacePilot;
                    self.hid_map_button_num = 21;
                    self.hid_map = &HID_MAP_SPACE_PILOT;
                }
                0xC621 => {
                    self.device_type = NdofDevice::Spaceball5000;
                    self.hid_map_button_num = 12;
                }
                0xC623 => {
                    self.device_type = NdofDevice::SpaceTraveler;
                    self.hid_map_button_num = 8;
                }
                _ => self.logs.push(format!("Unknown Logitech product {product_id:04x}")),
            },
            0x256F => match product_id {
                0xC62E | 0xC62F | 0xC658 => {
                    self.device_type = NdofDevice::SpaceMouseWireless;
                    self.hid_map_button_num = 2;
                    self.hid_map = &HID_MAP_SHARED_3DX;
                }
                0xC631 | 0xC632 | 0xC638 | 0xC652 => {
                    self.device_type = NdofDevice::SpaceMouseProWireless;
                    self.hid_map_button_num = 27;
                    self.hid_map_button_mask = 0x07C0_F137;
                    self.hid_map = &HID_MAP_SHARED_3DX;
                }
                0xC633 => self.device_type = NdofDevice::SpaceMouseEnterprise,
                0xC664 | 0xC668 => self.device_type = NdofDevice::KeyboardPro,
                0xC665 => self.device_type = NdofDevice::NumpadPro,
                _ => self.logs.push(format!("Unknown 3Dconnexion product {product_id:04x}")),
            },
            _ => self.logs.push(format!("Unknown device {vendor_id:04x}:{product_id:04x}")),
        }
        if self.device_type != NdofDevice::UnknownDevice {
            self.logs.push(format!("Using {}", DEVICE_NAMES[self.device_type as usize]));
        }
        if self.hid_map_button_mask == 0 {
            self.hid_map_button_mask = !(u32::MAX << self.hid_map_button_num) as i32;
        }
        self.device_type != NdofDevice::UnknownDevice
    }

    pub fn update_translation(&mut self, t: [i32; 3], time: u64) {
        self.translation = t;
        self.motion_time = time;
        self.motion_event_pending = true;
    }
    pub fn update_rotation(&mut self, r: [i32; 3], time: u64) {
        self.rotation = r;
        self.motion_time = time;
        self.motion_event_pending = true;
    }

    fn send_button_event(&mut self, code: i32, press: bool, time: u64, window: u64) {
        debug_assert!(code > button::NONE && code < button::USER);
        self.events.push(NdofEvent::Button { time, window, button: code, press });
    }
    fn send_key_event(&mut self, key: i32, press: bool, time: u64, window: u64) {
        self.events.push(NdofEvent::Key { time, window, key, press });
    }

    /// `updateButton`: already-mapped button. Invalid and (without the
    /// nonstandard-keys build flag) Keyboard/Numpad F-keys are dropped;
    /// keyboard-mapped buttons become key events.
    pub fn update_button(&mut self, code: i32, press: bool, time: u64) {
        if code == button::INVALID {
            return;
        }
        if (button::KBP_F1..=button::KBP_F12).contains(&code)
            || (button::NP_F1..=button::NP_F4).contains(&code)
        {
            return;
        }
        if let Some(window) = self.active_window {
            match keyboard_key_from_button(code) {
                Some(key) => self.send_key_event(key, press, time, window),
                None => self.send_button_event(code, press, time, window),
            }
        }
    }

    /// `updateButtonRAW`: HID numbering for bitmask devices, direct
    /// button codes otherwise.
    pub fn update_button_raw(&mut self, button_number: i32, press: bool, time: u64) {
        let code = if BITMASK_DEVICES.contains(&self.device_type) {
            if button_number >= self.hid_map_button_num || button_number < 0 {
                return;
            }
            match self.hid_map.get(button_number as usize) {
                Some(&code) => code,
                None => return,
            }
        } else {
            button_number
        };
        self.update_button(code, press, time);
    }

    /// `updateButtonsBitmask`: ignored for non-bitmask devices (they
    /// may also send number arrays; the bitmask packet is the dupe).
    pub fn update_buttons_bitmask(&mut self, button_bits: i32, time: u64) {
        if !BITMASK_DEVICES.contains(&self.device_type) {
            return;
        }
        let button_bits = button_bits & self.hid_map_button_mask;
        let diff = self.button_depressed ^ button_bits;
        for button_number in 0..self.hid_map_button_num {
            let mask = 1i32 << button_number;
            if diff & mask != 0 {
                let press = button_bits & mask != 0;
                if press {
                    self.button_depressed |= mask;
                } else {
                    self.button_depressed &= !mask;
                }
                if let Some(&code) = self.hid_map.get(button_number as usize) {
                    self.update_button(code, press, time);
                }
            }
        }
    }

    /// `updateButtonsArray`: diff against the short/long cache,
    /// emitting releases first, then presses. Note the caches start
    /// zeroed, so a first call "releases" INVALID six times upstream
    /// (dropped in `update_button`).
    pub fn update_buttons_array(
        &mut self,
        buttons: [i32; 6],
        time: u64,
        kind: NdofButtonType,
    ) {
        let cache = match kind {
            NdofButtonType::LongButton => self.pressed_long_buttons_cache,
            NdofButtonType::ShortButton => self.pressed_buttons_cache,
        };
        for cached in cache {
            if !buttons.contains(&cached) {
                self.update_button(cached, false, time);
            }
        }
        for code in buttons {
            if !cache.contains(&code) {
                self.update_button(code, true, time);
            }
        }
        match kind {
            NdofButtonType::LongButton => self.pressed_long_buttons_cache = buttons,
            NdofButtonType::ShortButton => self.pressed_buttons_cache = buttons,
        }
    }

    /// `setDeadZone`: negative clamps to zero; > 0.5 only warns.
    pub fn set_dead_zone(&mut self, dead_zone: f32) {
        let dead_zone = dead_zone.max(0.0);
        self.motion_dead_zone = dead_zone;
        self.logs.push(format!(
            "Dead zone set to {dead_zone:.2}{}",
            if dead_zone > 0.5 { " (unexpectedly high)" } else { "" }
        ));
    }

    /// `sendMotionEvent`: scale raw axes by 1/350, apply dead zone and
    /// the NotStarted/InProgress/Finished progress machine.
    pub fn send_motion_event(&mut self) -> bool {
        if !self.motion_event_pending {
            if self.motion_state != Progress::NotStarted && self.active_window.is_none() {
                self.motion_state = Progress::NotStarted;
            }
            return false;
        }
        self.motion_event_pending = false;
        let Some(window) = self.active_window else {
            self.motion_state = Progress::NotStarted;
            return false;
        };
        let scale = 1.0f32 / 350.0;
        let t = self.translation.map(|v| scale * v as f32);
        let r = self.rotation.map(|v| scale * v as f32);
        let mut dt = 0.001 * (self.motion_time.wrapping_sub(self.motion_time_prev)) as f32;
        self.motion_time_prev = self.motion_time;
        let near_home = if self.motion_dead_zone == 0.0 {
            t.iter().chain(r.iter()).all(|v| *v == 0.0)
        } else {
            t.iter().chain(r.iter()).all(|v| v.abs() < self.motion_dead_zone)
        };
        let progress = match self.motion_state {
            Progress::NotStarted | Progress::Finished => {
                if !near_home {
                    self.motion_state = Progress::InProgress;
                    dt = NDOF_TIME_DELTA_STARTING;
                    Progress::Starting
                } else {
                    return false;
                }
            }
            Progress::InProgress => {
                if !near_home {
                    Progress::InProgress
                } else {
                    self.motion_state = Progress::Finished;
                    Progress::Finishing
                }
            }
            other => other,
        };
        self.events.push(NdofEvent::Motion {
            time: self.motion_time,
            window,
            tx: t[0],
            ty: t[1],
            tz: t[2],
            rx: r[0],
            ry: r[1],
            rz: r[2],
            dt,
            progress,
        });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn device_table() {
        let mut m = NdofManager::new();
        assert!(m.set_device(0x046D, 0xC62B));
        assert_eq!(m.device_type, NdofDevice::SpaceMousePro);
        assert_eq!(m.hid_map_button_mask, 0x07C0_F137);
        assert!(m.set_device(0x256F, 0xC633));
        assert_eq!(m.device_type, NdofDevice::SpaceMouseEnterprise);
        assert!(!m.set_device(0x1234, 0x5678));
        assert_eq!(m.device_type, NdofDevice::UnknownDevice);
        assert_eq!(m.hid_map_button_num, GENERIC_BUTTON_COUNT);
    }
    #[test]
    fn buttons_and_motion() {
        let mut m = NdofManager::new();
        m.active_window = Some(1);
        m.set_device(0x046D, 0xC626);
        m.update_buttons_bitmask(0b01, 100);
        m.update_buttons_bitmask(0b00, 110);
        assert_eq!(m.events.len(), 2);
        m.update_button(button::ESC, true, 120);
        assert!(matches!(m.events[2], NdofEvent::Key { key: 0x1B, .. }));
        m.update_translation([350, 0, 0], 1000);
        assert!(m.send_motion_event());
        assert!(matches!(
            m.events[3],
            NdofEvent::Motion { tx: 1.0, progress: Progress::Starting, dt, .. }
                if dt == NDOF_TIME_DELTA_STARTING
        ));
        m.update_translation([0, 0, 0], 1016);
        assert!(m.send_motion_event());
        assert!(matches!(
            m.events[4],
            NdofEvent::Motion { progress: Progress::Finishing, .. }
        ));
        assert!(!m.send_motion_event());
    }
}
