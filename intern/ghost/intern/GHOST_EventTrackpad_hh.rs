//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_EventTrackpad.hh`.
//!
//! Trackpad event: subtype, position, deltas, direction-inverted flag.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_EventTrackpad.hh";
pub const ORIGINAL_LINES: u32 = 49;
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

pub mod trackpad_subtype { pub const UNKNOWN: i32 = 0; pub const SCROLL: i32 = 1; pub const ROTATE: i32 = 2; pub const SWIPE: i32 = 3; pub const MAGNIFY: i32 = 4; pub const SMART_MAGNIFY: i32 = 5; }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventTrackpadData { pub subtype: i32, pub x: i32, pub y: i32, pub delta_x: i32, pub delta_y: i32, pub is_direction_inverted: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventTrackpad { pub base: EventBase, pub data: EventTrackpadData }
impl EventTrackpad {
    pub fn new(msec: u64, window: u64, subtype: i32, x: i32, y: i32, delta_x: i32, delta_y: i32, is_direction_inverted: bool) -> Self {
        Self { base: EventBase::new(msec, event_type::TRACKPAD, window),
               data: EventTrackpadData { subtype, x, y, delta_x, delta_y, is_direction_inverted } }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fields() {
        let e = EventTrackpad::new(1, 2, trackpad_subtype::MAGNIFY, 3, 4, -5, 6, true);
        assert_eq!(e.base.event_type, 5); assert_eq!(e.data.delta_x, -5); assert!(e.data.is_direction_inverted);
    }
}
