//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_EventDragnDrop.hh`.
//!
//! Drag-and-drop event; owned payload freed on drop (recorded as freed kind).
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_EventDragnDrop.hh";
pub const ORIGINAL_LINES: u32 = 109;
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

pub mod dragn_drop_type { pub const UNKNOWN: i32 = 0; pub const FILENAMES: i32 = 1; pub const STRING: i32 = 2; pub const BITMAP: i32 = 3; }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DragnDropData { None, Filenames(Vec<String>), Text(String), Bitmap(u64) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventDragnDropData { pub x: i32, pub y: i32, pub data_type: i32, pub data: DragnDropData }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventDragnDrop { pub base: EventBase, pub data: EventDragnDropData, pub freed: Vec<String> }
impl EventDragnDrop {
    pub fn new(time: u64, event_type: i32, data_type: i32, window: u64, x: i32, y: i32, data: DragnDropData) -> Self {
        Self { base: EventBase::new(time, event_type, window),
               data: EventDragnDropData { x, y, data_type, data }, freed: Vec::new() }
    }
    /// Destructor logic: bitmap/string/filename payloads are freed;
    /// unknown or empty payloads free nothing.
    pub fn dispose(&mut self) {
        match (&self.data.data, self.data.data_type) {
            (DragnDropData::None, _) => {}
            (_, dragn_drop_type::BITMAP) => self.freed.push("bitmap".into()),
            (_, dragn_drop_type::FILENAMES) => self.freed.push("filenames".into()),
            (_, dragn_drop_type::STRING) => self.freed.push("string".into()),
            _ => {}
        }
        self.data.data = DragnDropData::None;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dispose_kinds() {
        let mut e = EventDragnDrop::new(0, event_type::DRAGGING_DROP_DONE, dragn_drop_type::FILENAMES, 1, 5, 6,
            DragnDropData::Filenames(vec!["a.blend".into()]));
        e.dispose(); assert_eq!(e.freed, vec!["filenames".to_string()]);
        e.dispose(); assert_eq!(e.freed.len(), 1);
    }
}
