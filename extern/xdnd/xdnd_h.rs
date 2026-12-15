//! XDND drag-and-drop protocol interface (version 5): message layout accessors, cursor/class types, callback interface.
//! Write-only conversion; unverified (no build per standing orders).

pub const ORIGINAL_PATH: &str = "extern/xdnd/xdnd.h";
pub const ORIGINAL_LINES: u32 = 225;
pub const STATUS: &str = "written";


#![allow(non_camel_case_types, non_snake_case)]

pub const XDND_VERSION: i64 = 5;
pub const XDND_THREE: usize = 3;

pub type Atom = u64;
pub type Window = u64;
pub type Time = u64;
pub type Pixmap = u64;
pub type Cursor = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(C)]
pub struct XRectangle { pub x: i16, pub y: i16, pub width: u16, pub height: u16 }

/// The five 32-bit payload words of an X ClientMessage (data.l[5]),
/// with the header's field-access macros as methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ClientMessageData(pub [i64; 5]);

impl ClientMessageData {
    // XdndEnter
    pub fn enter_source_win(&self) -> i64 { self.0[0] }
    pub fn enter_three_types(&self) -> bool { self.0[1] & 1 == 0 }
    pub fn set_enter_three_types(&mut self, more_than_three: bool) {
        self.0[1] = (self.0[1] & !1) | i64::from(more_than_three);
    }
    pub fn enter_version(&self) -> i64 { self.0[1] >> 24 }
    pub fn set_enter_version(&mut self, v: i64) {
        self.0[1] = (self.0[1] & !(0xFF << 24)) | (v << 24);
    }
    pub fn enter_type(&self, i: usize) -> i64 { self.0[2 + i] } // i in 0..3
    // XdndPosition
    pub fn position_source_win(&self) -> i64 { self.0[0] }
    pub fn position_root_x(&self) -> i64 { self.0[2] >> 16 }
    pub fn position_root_y(&self) -> i64 { self.0[2] & 0xFFFF }
    pub fn set_position_root(&mut self, x: i64, y: i64) {
        self.0[2] = (x << 16) | (y & 0xFFFF);
    }
    pub fn position_time(&self) -> i64 { self.0[3] }
    pub fn position_action(&self) -> i64 { self.0[4] }
    // XdndStatus
    pub fn status_target_win(&self) -> i64 { self.0[0] }
    pub fn status_will_accept(&self) -> bool { self.0[1] & 1 != 0 }
    pub fn set_status_will_accept(&mut self, b: bool) {
        self.0[1] = (self.0[1] & !1) | i64::from(b);
    }
    pub fn status_want_position(&self) -> bool { self.0[1] & 2 != 0 }
    pub fn set_status_want_position(&mut self, b: bool) {
        self.0[1] = (self.0[1] & !2) | if b { 2 } else { 0 };
    }
    pub fn status_rect(&self) -> XRectangle {
        XRectangle {
            x: (self.0[2] >> 16) as i16, y: (self.0[2] & 0xFFFF) as i16,
            width: (self.0[3] >> 16) as u16, height: (self.0[3] & 0xFFFF) as u16,
        }
    }
    pub fn set_status_rect(&mut self, x: i64, y: i64, w: i64, h: i64) {
        self.0[2] = (x << 16) | (y & 0xFFFF);
        self.0[3] = (w << 16) | (h & 0xFFFF);
    }
    pub fn status_action(&self) -> i64 { self.0[4] }
    // XdndLeave / XdndDrop / XdndFinished
    pub fn leave_source_win(&self) -> i64 { self.0[0] }
    pub fn drop_source_win(&self) -> i64 { self.0[0] }
    pub fn drop_time(&self) -> i64 { self.0[2] }
    pub fn finished_target_win(&self) -> i64 { self.0[0] }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DndCursor {
    pub width: i32, pub height: i32, pub x: i32, pub y: i32,
    pub image_data: Vec<u8>, pub mask_data: Vec<u8>,
    pub action_name: String,
    pub image_pixmap: Pixmap, pub mask_pixmap: Pixmap,
    pub cursor: Cursor, pub action: Atom,
}

/// Widget callbacks (the function pointers of struct _DndClass).
/// Return conventions match the original: nonzero = failure/cancel
/// where the C comments say so.
pub trait DndWidget {
    fn widget_insert_drop(&mut self, data: &[u8], remaining: i32,
                          into: Window, from: Window, typ: Atom) -> i32;
    fn widget_delete_selection(&mut self, window: Window, from: Window) -> i32;
    fn widget_exists(&mut self, window: Window) -> bool;
    fn widget_apply_leave(&mut self, widgets_window: Window);
    /// Returns (ready, want_position, supported_action, desired_type, rect).
    fn widget_apply_position(&mut self, widgets_window: Window, from: Window,
                             action: Atom, x: i32, y: i32, t: Time,
                             typelist: &[Atom])
        -> (bool, bool, Atom, Atom, XRectangle);
    fn widget_get_data(&mut self, window: Window, typ: Atom) -> Vec<u8>;
    fn action_choose_dialog(&mut self, descriptions: &[String],
                            actions: &[Atom]) -> Option<Atom>;
}

pub const XDND_DROP_STAGE_IDLE: i32 = 0;
pub const XDND_DRAG_STAGE_DRAGGING: i32 = 1;
pub const XDND_DRAG_STAGE_ENTERED: i32 = 2;
pub const XDND_DROP_STAGE_CONVERTING: i32 = 3;
pub const XDND_DROP_STAGE_ENTERED: i32 = 4;
pub const XDND_OPTION_NO_HYSTERESIS: i32 = 1 << 0;

/// Protocol state (struct _DndClass minus display/callback pointers).
#[derive(Debug, Clone, Default)]
pub struct DndClass {
    pub cursors: Vec<DndCursor>,
    pub xdnd_aware: Atom, pub xdnd_selection: Atom, pub xdnd_enter: Atom,
    pub xdnd_leave: Atom, pub xdnd_position: Atom, pub xdnd_drop: Atom,
    pub xdnd_finished: Atom, pub xdnd_status: Atom,
    pub xdnd_action_copy: Atom, pub xdnd_action_move: Atom,
    pub xdnd_action_link: Atom, pub xdnd_action_ask: Atom,
    pub xdnd_action_private: Atom, pub xdnd_type_list: Atom,
    pub xdnd_action_list: Atom, pub xdnd_action_description: Atom,
    pub xdnd_non_protocol_atom: Atom, pub version: Atom,
    pub root_window: Window,
    pub stage: i32, pub dragging_version: i32, pub internal_drag: bool,
    pub want_position: bool, pub ready_to_drop: bool, pub will_accept: bool,
    pub rectangle: XRectangle,
    pub dropper_window: Window, pub dragger_window: Window,
    pub dragger_typelist: Vec<Atom>, pub desired_type: Atom,
    pub supported_action: Atom, pub time: Time, pub x: i32, pub y: i32,
    pub drag_threshold: f32, pub time_out: i32, pub options: i32,
    pub dropper_toplevel: Window,
}

/// Declared entry points, as an interface (implemented in xdnd.c conversion).
pub trait XdndOps {
    fn xdnd_init(&mut self);
    fn xdnd_shut(&mut self);
    fn xdnd_set_dnd_aware(&mut self, window: Window, typelist: &[Atom]);
    fn xdnd_is_dnd_aware(&mut self, window: Window, typelist: &[Atom]) -> (bool, i32);
    fn xdnd_set_type_list(&mut self, window: Window, typelist: &[Atom]);
    fn xdnd_set_actions(&mut self, window: Window, actions: &[Atom], descriptions: &[String]);
    fn xdnd_get_actions(&mut self, window: Window) -> Option<(Vec<Atom>, Vec<String>)>;
    fn xdnd_drag(&mut self, from: Window, action: Atom, typelist: &[Atom]) -> Atom;
    fn xdnd_handle_drop_events(&mut self, message_type: Atom, data: ClientMessageData) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn message_layout() {
        let mut d = ClientMessageData::default();
        d.0[0] = 42;
        d.set_enter_version(5);
        d.set_enter_three_types(true);
        assert_eq!(d.enter_source_win(), 42);
        assert_eq!(d.enter_version(), 5);
        assert!(!d.enter_three_types());
        d.set_position_root(100, 200);
        assert_eq!((d.position_root_x(), d.position_root_y()), (100, 200));
        d.set_status_will_accept(true);
        d.set_status_want_position(true);
        d.set_status_rect(1, 2, 30, 40);
        assert!(d.status_will_accept() && d.status_want_position());
        assert_eq!(d.status_rect(), XRectangle { x: 1, y: 2, width: 30, height: 40 });
    }
}
