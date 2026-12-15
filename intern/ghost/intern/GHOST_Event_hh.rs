//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_Event.hh`.
//!
//! Base event: type, timestamp, generating window (0 = system event), payload presence.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_Event.hh";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TabletData { pub active: i32, pub pressure: f32, pub x_tilt: f32, pub y_tilt: f32 }
pub const TABLET_DATA_NONE: TabletData = TabletData { active: 0, pressure: 1.0, x_tilt: 0.0, y_tilt: 0.0 };
pub mod event_type {
    pub const UNKNOWN: i32 = 0; pub const CURSOR_MOVE: i32 = 1; pub const BUTTON_DOWN: i32 = 2;
    pub const BUTTON_UP: i32 = 3; pub const WHEEL: i32 = 4; pub const TRACKPAD: i32 = 5;
    pub const NDOF_MOTION: i32 = 6; pub const NDOF_BUTTON: i32 = 7; pub const KEY_DOWN: i32 = 8;
    pub const KEY_UP: i32 = 9; pub const QUIT_REQUEST: i32 = 10; pub const WINDOW_CLOSE: i32 = 11;
    pub const WINDOW_ACTIVATE: i32 = 12; pub const WINDOW_DEACTIVATE: i32 = 13;
    pub const WINDOW_UPDATE: i32 = 14; pub const WINDOW_UPDATE_DECOR: i32 = 15;
    pub const WINDOW_SIZE: i32 = 16; pub const WINDOW_MOVE: i32 = 17;
    pub const WINDOW_DPI_HINT_CHANGED: i32 = 18; pub const DRAGGING_ENTERED: i32 = 19;
    pub const DRAGGING_UPDATED: i32 = 20; pub const DRAGGING_EXITED: i32 = 21;
    pub const DRAGGING_DROP_DONE: i32 = 22; pub const OPEN_MAIN_FILE: i32 = 23;
    pub const NATIVE_RESOLUTION_CHANGE: i32 = 24; pub const IME_COMPOSITION_START: i32 = 25;
    pub const IME_COMPOSITION: i32 = 26; pub const IME_COMPOSITION_END: i32 = 27;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventBase { pub event_type: i32, pub time: u64, pub window: u64 }
impl EventBase {
    pub fn new(time: u64, event_type: i32, window: u64) -> Self { Self { event_type, time, window } }
    pub fn get_type(&self) -> i32 { self.event_type }
    pub fn get_time(&self) -> u64 { self.time }
    pub fn get_window(&self) -> u64 { self.window }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event { pub base: EventBase, pub has_data: bool }
impl Event {
    pub fn new(msec: u64, event_type: i32, window: u64) -> Self { Self { base: EventBase::new(msec, event_type, window), has_data: false } }
    pub fn get_type(&self) -> i32 { self.base.get_type() }
    pub fn get_time(&self) -> u64 { self.base.get_time() }
    pub fn get_window(&self) -> u64 { self.base.get_window() }
    pub fn get_data(&self) -> bool { self.has_data }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base_fields() {
        let e = Event::new(123, event_type::QUIT_REQUEST, 0);
        assert_eq!((e.get_time(), e.get_type(), e.get_window(), e.get_data()), (123, 10, 0, false));
    }
}
