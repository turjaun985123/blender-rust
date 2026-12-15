//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_EventNDOF.hh`.
//!
//! NDOF motion/button events with fixed event types.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_EventNDOF.hh";
pub const ORIGINAL_LINES: u32 = 39;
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventNdofMotionData { pub tx: f32, pub ty: f32, pub tz: f32, pub rx: f32, pub ry: f32, pub rz: f32, pub dt: f32, pub progress: i32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventNdofMotion { pub base: EventBase, pub data: EventNdofMotionData }
impl EventNdofMotion {
    pub fn new(time: u64, window: u64, data: EventNdofMotionData) -> Self {
        Self { base: EventBase::new(time, event_type::NDOF_MOTION, window), data }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventNdofButtonData { pub action: i32, pub button: i16 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventNdofButton { pub base: EventBase, pub data: EventNdofButtonData }
impl EventNdofButton {
    pub fn new(time: u64, window: u64, data: EventNdofButtonData) -> Self {
        Self { base: EventBase::new(time, event_type::NDOF_BUTTON, window), data }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_types() {
        let m = EventNdofMotion::new(1, 2, EventNdofMotionData { tx: 1.0, ty: 2.0, tz: 3.0, rx: 0.0, ry: 0.0, rz: 0.0, dt: 0.5, progress: 2 });
        assert_eq!(m.base.event_type, 6);
        let b = EventNdofButton::new(1, 2, EventNdofButtonData { action: 0, button: 13 });
        assert_eq!(b.base.event_type, 7);
    }
}
