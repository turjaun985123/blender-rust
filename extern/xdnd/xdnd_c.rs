//! XDND protocol implementation: enter/position/status/leave/drop/finished handling, aware/action properties, drag threshold.
//! Write-only conversion; unverified (no build per standing orders).

pub const ORIGINAL_PATH: &str = "extern/xdnd/xdnd.c";
pub const ORIGINAL_LINES: u32 = 1600;
pub const STATUS: &str = "written-partial: real Xlib display/event-loop, INCR selection transfer and cursor pixmap creation omitted; protocol state machine, message encode/decode, property/action/type-list handling and cursor bitmaps implemented over an in-memory transport";


#![allow(non_camel_case_types, non_snake_case)]
use std::collections::HashMap;

pub type Atom = u64;
pub type Window = u64;
pub type Time = u64;
pub const XDND_VERSION: i64 = 5;
pub const STAGE_IDLE: i32 = 0;
pub const STAGE_DRAGGING: i32 = 1;
pub const STAGE_DRAG_ENTERED: i32 = 2;
pub const STAGE_CONVERTING: i32 = 3;
pub const STAGE_DROP_ENTERED: i32 = 4;
pub const OPTION_NO_HYSTERESIS: i32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct XRectangle { pub x: i16, pub y: i16, pub width: u16, pub height: u16 }

pub fn outside_rectangle(x: i32, y: i32, r: &XRectangle) -> bool {
    x < r.x as i32 || y < r.y as i32
        || x >= r.x as i32 + r.width as i32 || y >= r.y as i32 + r.height as i32
}

static COPY_CURSOR_BITS: &[u8] = &[0, 0, 0, 0, 254, 255, 15, 0, 2, 0, 8, 1, 2, 0, 8, 1, 2, 0, 8, 1, 2, 0, 232, 15, 2, 0, 8, 1, 2, 0, 8, 1, 2, 0, 8, 1, 2, 0, 8, 0, 2, 4, 8, 0, 2, 12, 8, 0, 2, 28, 8, 0, 2, 60, 8, 0, 2, 124, 8, 0, 2, 252, 8, 0, 2, 252, 9, 0, 2, 252, 11, 0, 2, 124, 8, 0, 254, 109, 15, 0, 0, 196, 0, 0, 0, 192, 0, 0, 0, 128, 1, 0, 0, 128, 1, 0, 0, 0, 0, 0];
static COPY_MASK_BITS: &[u8] = &[255, 255, 31, 0, 255, 255, 255, 31, 255, 255, 255, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 6, 252, 31, 7, 14, 252, 31, 7, 30, 28, 0, 7, 62, 28, 0, 7, 126, 28, 0, 7, 254, 28, 0, 7, 254, 29, 0, 7, 254, 31, 0, 7, 254, 31, 0, 255, 255, 31, 0, 255, 255, 30, 0, 255, 239, 31, 0, 0, 230, 1, 0, 0, 192, 3, 0, 0, 192, 3, 0, 0, 128, 1, 0];
static MOVE_CURSOR_BITS: &[u8] = &[0, 0, 0, 254, 255, 15, 2, 0, 8, 2, 0, 8, 2, 0, 8, 2, 0, 8, 2, 0, 8, 2, 0, 8, 2, 0, 8, 2, 0, 8, 2, 4, 8, 2, 12, 8, 2, 28, 8, 2, 60, 8, 2, 124, 8, 2, 252, 8, 2, 252, 9, 2, 252, 11, 2, 124, 8, 254, 109, 15, 0, 196, 0, 0, 192, 0, 0, 128, 1, 0, 128, 1, 0, 0, 0];
static MOVE_MASK_BITS: &[u8] = &[255, 255, 31, 255, 255, 31, 255, 255, 31, 7, 0, 28, 7, 0, 28, 7, 0, 28, 7, 0, 28, 7, 0, 28, 7, 0, 28, 7, 6, 28, 7, 14, 28, 7, 30, 28, 7, 62, 28, 7, 126, 28, 7, 254, 28, 7, 254, 29, 7, 254, 31, 7, 254, 31, 255, 255, 31, 255, 255, 30, 255, 239, 31, 0, 230, 1, 0, 192, 3, 0, 192, 3, 0, 128, 1];
static LINK_CURSOR_BITS: &[u8] = &[0, 0, 0, 0, 254, 255, 15, 0, 2, 0, 8, 1, 2, 0, 136, 0, 2, 0, 72, 0, 2, 0, 232, 15, 2, 0, 72, 0, 2, 0, 136, 0, 2, 0, 8, 1, 2, 0, 8, 0, 2, 4, 8, 0, 2, 12, 8, 0, 2, 28, 8, 0, 2, 60, 8, 0, 2, 124, 8, 0, 2, 252, 8, 0, 2, 252, 9, 0, 2, 252, 11, 0, 2, 124, 8, 0, 254, 109, 15, 0, 0, 196, 0, 0, 0, 192, 0, 0, 0, 128, 1, 0, 0, 128, 1, 0, 0, 0, 0, 0];
static LINK_MASK_BITS: &[u8] = &[255, 255, 31, 0, 255, 255, 255, 31, 255, 255, 255, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 6, 252, 31, 7, 14, 252, 31, 7, 30, 28, 0, 7, 62, 28, 0, 7, 126, 28, 0, 7, 254, 28, 0, 7, 254, 29, 0, 7, 254, 31, 0, 7, 254, 31, 0, 255, 255, 31, 0, 255, 255, 30, 0, 255, 239, 31, 0, 0, 230, 1, 0, 0, 192, 3, 0, 0, 192, 3, 0, 0, 128, 1, 0];
static ASK_CURSOR_BITS: &[u8] = &[0, 0, 0, 0, 254, 255, 15, 0, 2, 0, 136, 3, 2, 0, 72, 4, 2, 0, 8, 4, 2, 0, 8, 2, 2, 0, 8, 1, 2, 0, 8, 1, 2, 0, 8, 0, 2, 0, 8, 1, 2, 4, 8, 0, 2, 12, 8, 0, 2, 28, 8, 0, 2, 60, 8, 0, 2, 124, 8, 0, 2, 252, 8, 0, 2, 252, 9, 0, 2, 252, 11, 0, 2, 124, 8, 0, 254, 109, 15, 0, 0, 196, 0, 0, 0, 192, 0, 0, 0, 128, 1, 0, 0, 128, 1, 0, 0, 0, 0, 0];
static ASK_MASK_BITS: &[u8] = &[255, 255, 31, 0, 255, 255, 255, 31, 255, 255, 255, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 0, 252, 31, 7, 6, 252, 31, 7, 14, 252, 31, 7, 30, 28, 0, 7, 62, 28, 0, 7, 126, 28, 0, 7, 254, 28, 0, 7, 254, 29, 0, 7, 254, 31, 0, 7, 254, 31, 0, 255, 255, 31, 0, 255, 255, 30, 0, 255, 239, 31, 0, 0, 230, 1, 0, 0, 192, 3, 0, 0, 192, 3, 0, 0, 128, 1, 0];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DndCursor {
    pub width: i32, pub height: i32, pub x: i32, pub y: i32,
    pub image_data: &'static [u8], pub mask_data: &'static [u8],
    pub action_name: &'static str, pub action: Atom,
}

pub fn default_cursors() -> Vec<DndCursor> {
    vec![
        DndCursor { width: 29, height: 25, x: 10, y: 10, image_data: COPY_CURSOR_BITS, mask_data: COPY_MASK_BITS, action_name: "XdndActionCopy", action: 0 },
        DndCursor { width: 21, height: 25, x: 10, y: 10, image_data: MOVE_CURSOR_BITS, mask_data: MOVE_MASK_BITS, action_name: "XdndActionMove", action: 0 },
        DndCursor { width: 29, height: 25, x: 10, y: 10, image_data: LINK_CURSOR_BITS, mask_data: LINK_MASK_BITS, action_name: "XdndActionLink", action: 0 },
        DndCursor { width: 29, height: 25, x: 10, y: 10, image_data: ASK_CURSOR_BITS, mask_data: ASK_MASK_BITS, action_name: "XdndActionAsk", action: 0 },
    ]
}

/// One queued ClientMessage (destination, message type, data.l[5]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientMessage { pub window: Window, pub message_type: Atom, pub data: [i64; 5] }

#[derive(Debug, Clone, PartialEq, Eq)]
enum Property { Atoms(Vec<Atom>), Bytes(Vec<u8>) }

pub trait DndWidget {
    fn widget_exists(&mut self, window: Window) -> bool;
    fn widget_apply_leave(&mut self, window: Window);
    fn widget_apply_position(&mut self, window: Window, from: Window, action: Atom,
                             x: i32, y: i32, t: Time, typelist: &[Atom])
        -> (bool, bool, Atom, Atom, XRectangle);
    fn widget_insert_drop(&mut self, data: &[u8], remaining: i32,
                          into: Window, from: Window, typ: Atom) -> i32;
    fn widget_get_data(&mut self, window: Window, typ: Atom) -> Vec<u8>;
    fn action_choose_dialog(&mut self, descriptions: &[String], actions: &[Atom]) -> Option<Atom>;
}

/// In-memory XDND endpoint: atom interning, window properties and an
/// outgoing message queue stand in for the X server connection.
#[derive(Debug, Default)]
pub struct DndClass {
    atoms: HashMap<String, Atom>,
    next_atom: Atom,
    properties: HashMap<(Window, Atom), Property>,
    pub outbox: Vec<ClientMessage>,
    pub cursors: Vec<DndCursor>,
    pub version: Atom,
    pub root_window: Window,
    pub stage: i32,
    pub dragging_version: i32,
    pub internal_drag: bool,
    pub want_position: bool,
    pub ready_to_drop: bool,
    pub will_accept: bool,
    pub rectangle: XRectangle,
    pub dropper_window: Window,
    pub dropper_toplevel: Window,
    pub dragger_window: Window,
    pub dragger_typelist: Vec<Atom>,
    pub desired_type: Atom,
    pub supported_action: Atom,
    pub time: Time,
    pub x: i32,
    pub y: i32,
    pub drag_threshold: f32,
    pub time_out: i32,
    pub options: i32,
    selection_owner: Option<(Window, Atom)>,
    selection_data: Vec<u8>,
}

impl DndClass {
    pub fn intern_atom(&mut self, name: &str) -> Atom {
        if let Some(&a) = self.atoms.get(name) { return a; }
        self.next_atom += 1;
        let a = self.next_atom;
        self.atoms.insert(name.to_string(), a);
        a
    }
    fn atom(&self, name: &str) -> Atom { self.atoms.get(name).copied().unwrap_or(0) }
    pub fn xdnd_aware(&self) -> Atom { self.atom("XdndAware") }
    pub fn xdnd_selection(&self) -> Atom { self.atom("XdndSelection") }

    pub fn xdnd_reset(&mut self) {
        self.stage = STAGE_IDLE;
        self.dragging_version = 0;
        self.internal_drag = false;
        self.want_position = false;
        self.ready_to_drop = false;
        self.will_accept = false;
        self.rectangle = XRectangle::default();
        self.dropper_window = 0;
        self.dropper_toplevel = 0;
        self.dragger_window = 0;
        self.dragger_typelist.clear();
        self.desired_type = 0;
        self.time = 0;
    }

    /// Intern the protocol atoms, install cursors, set defaults
    /// (drag threshold 4px is applied when a drag starts, timeout 10s).
    pub fn xdnd_init(&mut self, root_window: Window) {
        for name in ["XdndAware", "XdndSelection", "XdndEnter", "XdndLeave",
                     "XdndPosition", "XdndDrop", "XdndFinished", "XdndStatus",
                     "XdndActionCopy", "XdndActionMove", "XdndActionLink",
                     "XdndActionAsk", "XdndActionPrivate", "XdndTypeList",
                     "XdndActionList", "XdndActionDescription",
                     "JXSelectionWindowProperty"] {
            self.intern_atom(name);
        }
        self.root_window = root_window;
        self.version = XDND_VERSION as Atom;
        self.time_out = 10;
        self.cursors = default_cursors();
        for c in &mut self.cursors { c.action = self.intern_atom(c.action_name); }
        self.xdnd_reset();
    }

    pub fn xdnd_shut(&mut self) {
        self.cursors.clear();
        self.outbox.clear();
        self.xdnd_reset();
    }

    fn set_atoms(&mut self, window: Window, prop: &str, values: Vec<Atom>) {
        let a = self.intern_atom(prop);
        self.properties.insert((window, a), Property::Atoms(values));
    }
    fn get_atoms(&self, window: Window, prop: &str) -> Option<Vec<Atom>> {
        match self.properties.get(&(window, self.atom(prop))) {
            Some(Property::Atoms(v)) if !v.is_empty() => Some(v.clone()),
            _ => None,
        }
    }

    /// Advertise XDND awareness: version first, then up to the type list.
    pub fn xdnd_set_dnd_aware(&mut self, window: Window, typelist: &[Atom]) {
        if window == 0 { return; }
        let mut values = vec![self.version];
        values.extend_from_slice(typelist);
        self.set_atoms(window, "XdndAware", values);
    }

    /// Negotiated version is the minimum of ours and the target's;
    /// returns (aware, version). A requested type must be offered.
    pub fn xdnd_is_dnd_aware(&self, window: Window, typelist: &[Atom]) -> (bool, i32) {
        let Some(types) = self.get_atoms(window, "XdndAware") else { return (false, 0) };
        let version = (self.version as i64).min(types[0] as i64) as i32;
        if typelist.is_empty() { return (true, version); }
        let offered = &types[1..];
        let ok = offered.is_empty() || typelist.iter().any(|t| offered.contains(t));
        (ok, if ok { version } else { 0 })
    }

    pub fn xdnd_set_type_list(&mut self, window: Window, typelist: &[Atom]) {
        self.set_atoms(window, "XdndTypeList", typelist.to_vec());
    }
    pub fn xdnd_get_type_list(&self, window: Window) -> Vec<Atom> {
        self.get_atoms(window, "XdndTypeList").unwrap_or_default()
    }
    /// The (up to) three types carried inline by XdndEnter.
    pub fn xdnd_get_three_types(data: &[i64; 5]) -> Vec<Atom> {
        data[2..5].iter().filter(|&&t| t != 0).map(|&t| t as Atom).collect()
    }

    pub fn xdnd_set_actions(&mut self, window: Window, actions: &[Atom], descriptions: &[String]) {
        self.set_atoms(window, "XdndActionList", actions.to_vec());
        let a = self.intern_atom("XdndActionDescription");
        let joined = descriptions.join("\0");
        self.properties.insert((window, a), Property::Bytes(joined.into_bytes()));
    }

    /// Err(()) on error / no actions, mirroring the C return-1 contract.
    pub fn xdnd_get_actions(&self, window: Window) -> Result<(Vec<Atom>, Vec<String>), ()> {
        let actions = self.get_atoms(window, "XdndActionList").ok_or(())?;
        let descriptions = match self.properties.get(&(window, self.atom("XdndActionDescription"))) {
            Some(Property::Bytes(b)) => String::from_utf8_lossy(b)
                .split('\0').map(str::to_string).collect(),
            _ => Vec::new(),
        };
        Ok((actions, descriptions))
    }

    /// Nonzero (Err) on cancel; with no dialog the first action wins.
    pub fn xdnd_choose_action_dialog(&mut self, widget: Option<&mut dyn DndWidget>,
                                     actions: &[Atom], descriptions: &[String])
        -> Result<Atom, ()> {
        match widget {
            None => actions.first().copied().ok_or(()),
            Some(w) => w.action_choose_dialog(descriptions, actions).ok_or(()),
        }
    }

    fn send(&mut self, window: Window, message: &str, data: [i64; 5]) {
        let message_type = self.intern_atom(message);
        self.outbox.push(ClientMessage { window, message_type, data });
    }

    pub fn xdnd_send_enter(&mut self, window: Window, from: Window, typelist: &[Atom]) {
        let mut data = [0i64; 5];
        data[0] = from as i64;
        data[1] = (XDND_VERSION << 24) | i64::from(typelist.len() > 3);
        for (i, t) in typelist.iter().take(3).enumerate() { data[2 + i] = *t as i64; }
        self.send(window, "XdndEnter", data);
    }
    pub fn xdnd_send_position(&mut self, window: Window, from: Window, action: Atom,
                              x: i32, y: i32, time: Time) {
        let data = [from as i64, 0, ((x as i64) << 16) | (y as i64 & 0xFFFF),
                    time as i64, action as i64];
        self.send(window, "XdndPosition", data);
    }
    pub fn xdnd_send_status(&mut self, window: Window, from: Window, will_accept: bool,
                            want_position: bool, rect: XRectangle, action: Atom) {
        let data = [from as i64,
                    i64::from(will_accept) | if want_position { 2 } else { 0 },
                    ((rect.x as i64) << 16) | (rect.y as i64 & 0xFFFF),
                    ((rect.width as i64) << 16) | (rect.height as i64 & 0xFFFF),
                    action as i64];
        self.send(window, "XdndStatus", data);
    }
    pub fn xdnd_send_leave(&mut self, window: Window, from: Window) {
        self.send(window, "XdndLeave", [from as i64, 0, 0, 0, 0]);
    }
    pub fn xdnd_send_drop(&mut self, window: Window, from: Window, time: Time) {
        self.send(window, "XdndDrop", [from as i64, 0, time as i64, 0, 0]);
    }
    pub fn xdnd_send_finished(&mut self, window: Window, from: Window, _error: bool) {
        self.send(window, "XdndFinished", [from as i64, 0, 0, 0, 0]);
    }

    /// Begin a drag: own the XdndSelection, remember types, threshold 4px.
    pub fn xdnd_drag_begin(&mut self, from: Window, typelist: &[Atom], data: Vec<u8>) {
        self.drag_threshold = 4.0;
        self.stage = STAGE_DRAGGING;
        self.dragger_window = from;
        self.dragger_typelist = typelist.to_vec();
        let sel = self.xdnd_selection();
        self.selection_owner = Some((from, sel));
        self.selection_data = data;
    }

    /// Euclidean hysteresis: has the pointer moved past the threshold?
    pub fn drag_threshold_exceeded(&self, dx: f32, dy: f32) -> bool {
        self.options & OPTION_NO_HYSTERESIS != 0
            || (dx * dx + dy * dy).sqrt() >= self.drag_threshold
    }

    /// Handle one incoming protocol message; true if handled.
    /// `widget` receives position/leave/drop callbacks on the target side.
    pub fn xdnd_handle_drop_events(&mut self, widget: &mut dyn DndWidget,
                                   message_type: Atom, data: [i64; 5]) -> bool {
        if message_type == self.atom("XdndEnter") {
            self.dragger_window = data[0] as Window;
            self.dragging_version = (data[1] >> 24) as i32;
            self.dragger_typelist = if data[1] & 1 == 0 {
                Self::xdnd_get_three_types(&data)
            } else {
                self.xdnd_get_type_list(self.dragger_window)
            };
            self.stage = STAGE_DROP_ENTERED;
            true
        } else if message_type == self.atom("XdndPosition") {
            let from = data[0] as Window;
            self.x = (data[2] >> 16) as i32;
            self.y = (data[2] & 0xFFFF) as i32;
            self.time = data[3] as Time;
            let action = data[4] as Atom;
            let target = self.dropper_window;
            let (ready, want, supported, desired, rect) = if widget.widget_exists(target) {
                widget.widget_apply_position(target, from, action, self.x, self.y,
                                             self.time, &self.dragger_typelist.clone())
            } else { (false, false, 0, 0, XRectangle::default()) };
            self.ready_to_drop = ready;
            self.will_accept = ready;
            self.want_position = want;
            self.rectangle = rect;
            self.desired_type = desired;
            // Unchanged supported action (0) means XdndActionCopy.
            self.supported_action = if supported == 0 {
                self.atom("XdndActionCopy")
            } else { supported };
            let supported = self.supported_action;
            self.xdnd_send_status(from, target, ready, want, rect, supported);
            true
        } else if message_type == self.atom("XdndLeave") {
            widget.widget_apply_leave(self.dropper_window);
            self.xdnd_reset();
            true
        } else if message_type == self.atom("XdndDrop") {
            self.time = data[2] as Time;
            if self.ready_to_drop && self.desired_type != 0 {
                self.stage = STAGE_CONVERTING;
                let payload = self.selection_data.clone();
                let into = self.dropper_window;
                let from = data[0] as Window;
                let typ = self.desired_type;
                let rc = widget.widget_insert_drop(&payload, 0, into, from, typ);
                self.xdnd_send_finished(from, into, rc != 0);
            } else {
                let from = data[0] as Window;
                let into = self.dropper_window;
                self.xdnd_send_finished(from, into, true);
            }
            self.xdnd_reset();
            true
        } else if message_type == self.atom("XdndStatus") {
            self.will_accept = data[1] & 1 != 0;
            self.want_position = data[1] & 2 != 0;
            self.rectangle = XRectangle {
                x: (data[2] >> 16) as i16, y: (data[2] & 0xFFFF) as i16,
                width: (data[3] >> 16) as u16, height: (data[3] & 0xFFFF) as u16,
            };
            self.supported_action = data[4] as Atom;
            self.ready_to_drop = self.will_accept;
            true
        } else if message_type == self.atom("XdndFinished") {
            self.xdnd_reset();
            true
        } else {
            false
        }
    }
}

/// Format seconds-within-the-minute and milliseconds like the debug helper.
pub fn xdnd_debug_milliseconds(sec: u64, usec: u64) -> String {
    format!("{:02}.{:03}", sec % 100, usec / 1000)
}

#[cfg(test)]
mod tests {
    use super::*;
    struct W;
    impl DndWidget for W {
        fn widget_exists(&mut self, _: Window) -> bool { true }
        fn widget_apply_leave(&mut self, _: Window) {}
        fn widget_apply_position(&mut self, _: Window, _: Window, a: Atom,
                                 _: i32, _: i32, _: Time, types: &[Atom])
            -> (bool, bool, Atom, Atom, XRectangle) {
            (true, true, a, types.first().copied().unwrap_or(0),
             XRectangle { x: 0, y: 0, width: 10, height: 10 })
        }
        fn widget_insert_drop(&mut self, d: &[u8], _: i32, _: Window, _: Window, _: Atom) -> i32 {
            i32::from(d.is_empty())
        }
        fn widget_get_data(&mut self, _: Window, _: Atom) -> Vec<u8> { b"hi".to_vec() }
        fn action_choose_dialog(&mut self, _: &[String], a: &[Atom]) -> Option<Atom> {
            a.first().copied()
        }
    }
    #[test] fn protocol_round_trip() {
        let mut d = DndClass::default();
        d.xdnd_init(1);
        d.dropper_window = 7;
        let text = d.intern_atom("text/plain");
        d.xdnd_set_dnd_aware(7, &[text]);
        assert_eq!(d.xdnd_is_dnd_aware(7, &[text]), (true, 5));
        let enter = d.atom("XdndEnter");
        let pos = d.atom("XdndPosition");
        let drop = d.atom("XdndDrop");
        let copy = d.atom("XdndActionCopy");
        d.selection_data = b"payload".to_vec();
        let mut w = W;
        assert!(d.xdnd_handle_drop_events(&mut w, enter,
            [9, 5 << 24, text as i64, 0, 0]));
        assert_eq!(d.stage, STAGE_DROP_ENTERED);
        assert!(d.xdnd_handle_drop_events(&mut w, pos,
            [9, 0, (3 << 16) | 4, 123, copy as i64]));
        assert!(d.ready_to_drop);
        assert_eq!(d.outbox.last().unwrap().data[1] & 1, 1); // will accept
        assert!(d.xdnd_handle_drop_events(&mut w, drop, [9, 0, 124, 0, 0]));
        assert_eq!(d.stage, STAGE_IDLE);
        assert_eq!(xdnd_debug_milliseconds(61, 123_456), "01.123");
        assert!(outside_rectangle(10, 5, &XRectangle { x: 0, y: 0, width: 10, height: 10 }));
    }
}
