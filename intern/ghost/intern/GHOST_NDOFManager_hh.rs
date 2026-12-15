//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_NDOFManager.hh`.
//!
//! Declaration of the NDOF (3D mouse) manager: device kinds, button
//! array type, and the manager state. Behaviour is in the `.cc` twin;
//! the state type is re-declared here so this file stands alone.
//! Upstream refuses inclusion without `WITH_INPUT_NDOF`.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_NDOFManager.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 142;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// `NDOF_DeviceT`, discriminants in upstream order.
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

/// Dummy time delta for starting events: 1/80 s.
pub const NDOF_TIME_DELTA_STARTING: f32 = 0.0125;

/// `NDOF_Button_Array`: six simultaneously reported buttons.
/// Values are `GHOST_NDOF_ButtonT` codes (kept numeric here).
pub type NdofButtonArray = [i32; 6];

/// `NDOF_Button_Type`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NdofButtonType {
    #[default]
    ShortButton,
    LongButton,
}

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

/// Devices whose buttons arrive as a bitmask needing the HID map.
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

/// `GHOST_NDOFManager` state (system reference replaced by an id).
/// Axis convention: +X right, +Y up, +Z out of screen; rotations
/// positive counter-clockwise seen from the origin along +axis.
/// Platform layers shuffle/flip raw data into this form, unscaled.
#[derive(Clone, Debug)]
pub struct NdofManager {
    pub system_id: u64,
    pub device_type: NdofDevice,
    pub hid_map_button_num: i32,
    pub hid_map_button_mask: i32,
    /// Selected HID button map (button codes by HID index).
    pub hid_map: &'static [i32],
    pub translation: [i32; 3],
    pub rotation: [i32; 3],
    /// Bit field of currently depressed buttons.
    pub button_depressed: i32,
    pub pressed_buttons_cache: NdofButtonArray,
    pub pressed_long_buttons_cache: NdofButtonArray,
    /// Milliseconds.
    pub motion_time: u64,
    pub motion_time_prev: u64,
    pub motion_state: Progress,
    pub motion_event_pending: bool,
    /// Discard motion whose every component is below this.
    pub motion_dead_zone: f32,
}
impl NdofManager {
    pub fn new(system_id: u64) -> Self {
        Self {
            system_id,
            device_type: NdofDevice::UnknownDevice,
            hid_map_button_num: 9,
            hid_map_button_mask: 0,
            hid_map: &[],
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
        }
    }
    /// Dead zone is clamped at zero; values above 0.5 are allowed
    /// (upstream merely logs a warning).
    pub fn set_dead_zone(&mut self, dead_zone: f32) {
        self.motion_dead_zone = dead_zone.max(0.0);
    }
    pub fn uses_bitmask(&self) -> bool {
        BITMASK_DEVICES.contains(&self.device_type)
    }
}

/// Platform availability hook (`available()` is pure virtual upstream):
/// whether multi-axis input exists via OS/driver, not whether a
/// device is plugged in.
pub trait NdofPlatform {
    fn available(&self) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let mut m = NdofManager::new(7);
        assert_eq!(m.device_type, NdofDevice::UnknownDevice);
        assert!(!m.uses_bitmask());
        m.device_type = NdofDevice::SpaceMousePro;
        assert!(m.uses_bitmask());
        m.set_dead_zone(-1.0);
        assert_eq!(m.motion_dead_zone, 0.0);
        assert_eq!(NDOF_TIME_DELTA_STARTING, 0.0125);
    }
}
