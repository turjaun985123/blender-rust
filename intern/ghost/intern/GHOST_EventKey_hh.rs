//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_EventKey.hh`.
//!
//! Key event with 4-byte UTF-8 buffer and repeat flag; both constructors.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_EventKey.hh";
pub const ORIGINAL_LINES: u32 = 68;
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
pub struct EventKeyData { pub key: i32, pub utf8_buf: [u8; 4], pub is_repeat: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventKey { pub base: EventBase, pub data: EventKeyData }
impl EventKey {
    pub fn new(msec: u64, event_type: i32, window: u64, key: i32, is_repeat: bool) -> Self {
        Self { base: EventBase::new(msec, event_type, window),
               data: EventKeyData { key, utf8_buf: [0; 4], is_repeat } }
    }
    pub fn with_utf8(msec: u64, event_type: i32, window: u64, key: i32, is_repeat: bool, utf8_buf: Option<[u8; 4]>) -> Self {
        Self { base: EventBase::new(msec, event_type, window),
               data: EventKeyData { key, utf8_buf: utf8_buf.unwrap_or([0; 4]), is_repeat } }
    }
    pub fn utf8_text(&self) -> String {
        let end = self.data.utf8_buf.iter().position(|b| *b == 0).unwrap_or(4);
        String::from_utf8_lossy(&self.data.utf8_buf[..end]).into_owned()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constructors() {
        assert_eq!(EventKey::new(0, event_type::KEY_DOWN, 1, 65, false).utf8_text(), "");
        let e = EventKey::with_utf8(0, event_type::KEY_DOWN, 1, 65, true, Some([b'a', 0, 0, 0]));
        assert_eq!(e.utf8_text(), "a"); assert!(e.data.is_repeat);
        assert_eq!(EventKey::with_utf8(0, 8, 1, 65, false, None).data.utf8_buf, [0; 4]);
    }
}
