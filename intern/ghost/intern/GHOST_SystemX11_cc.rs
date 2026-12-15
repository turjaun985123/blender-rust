//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemX11.cc`.
//!
//! X11 back-end: display/atoms, XIM, XInput tablets, clipboard & selection
//! (TARGETS negotiation, INCR), keysym/keycode mapping, event dispatch,
//! dirty-window expose generation and the message-box dialog. Xlib handles
//! are stand-ins; every X call is recorded as an action. Dispatch, tablet
//! classification, clipboard negotiation and timestamp logic are real.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemX11.cc";
pub const ORIGINAL_LINES: u32 = 2849;
pub const STATUS: &str = "written-partial: Display/Window/Atom/XIM/XDevice handles are stand-ins and Xlib calls recorded as actions; processEvent condensed to event-type dispatch; INCR clipboard transfer and DialogData X drawing modelled as state machines";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Success { #[default] Failure = 0, Success = 1 }
impl Success { pub fn is_success(self) -> bool { self == Success::Success } }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum WindowState { #[default] Normal = 0, Maximized = 1, Minimized = 2, FullScreen = 3 }

pub const RES_NAME: &str = "Blender";
pub const RES_CLASS: &str = "Blender";

/// `bit_is_on`: test a bit in a key/button bitmask array.
pub fn bit_is_on(ptr: &[u8], bit: i32) -> bool {
    if bit < 0 { return false; }
    let byte = (bit / 8) as usize;
    byte < ptr.len() && ptr[byte] & (1u8 << (bit % 8)) != 0
}

/* ---------------- atoms ---------------- */

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Atoms {
    pub wm_state: u64, pub wm_change_state: u64, pub wm_delete_window: u64,
    pub wm_protocols: u64, pub net_wm_state: u64, pub net_wm_state_fullscreen: u64,
    pub net_wm_state_maximized_horz: u64, pub net_wm_state_maximized_vert: u64,
    pub clipboard: u64, pub primary: u64, pub targets: u64, pub utf8_string: u64,
    pub text_plain_utf8: u64, pub incr: u64, pub xdnd_enter: u64,
    pub xdnd_position: u64, pub xdnd_drop: u64, pub xdnd_selection: u64,
}
impl Atoms {
    pub fn intern_all(&mut self) {
        let fields = [&mut self.wm_state, &mut self.wm_change_state,
            &mut self.wm_delete_window, &mut self.wm_protocols, &mut self.net_wm_state,
            &mut self.net_wm_state_fullscreen, &mut self.net_wm_state_maximized_horz,
            &mut self.net_wm_state_maximized_vert, &mut self.clipboard,
            &mut self.primary, &mut self.targets, &mut self.utf8_string,
            &mut self.text_plain_utf8, &mut self.incr, &mut self.xdnd_enter,
            &mut self.xdnd_position, &mut self.xdnd_drop, &mut self.xdnd_selection];
        for (i, f) in fields.into_iter().enumerate() { *f = (i + 1) as u64; }
    }
}

/* ---------------- keys ---------------- */

/// KeySym -> GHOST key (ASCII printables, 0x100+ specials, -1 unknown).
pub fn ghost_key_from_keysym(sym: u64) -> i32 {
    match sym {
        0xFF1B => 27, 0xFF09 | 0xFE20 => 9, 0xFF0D | 0xFF8D => 13,
        0xFF08 => 8, 0xFFFF => 127, 0xFF63 => 0x108, // Insert
        0xFF50 => 0x100, 0xFF57 => 0x101, 0xFF55 => 0x102, 0xFF56 => 0x103,
        0xFF51 => 0x104, 0xFF53 => 0x105, 0xFF52 => 0x106, 0xFF54 => 0x107,
        0xFFE1 | 0xFFE2 => 0x110, 0xFFE3 | 0xFFE4 => 0x112,
        0xFFE9 | 0xFFEA => 0x114, 0xFFEB | 0xFFEC => 0x116,
        0xFFE5 => 0x118, 0xFF7F => 0x119, 0xFF14 => 0x11A,
        0xFFBE..=0xFFC9 => 0x120 + (sym - 0xFFBE) as i32, // F1..F12
        0xFFB0..=0xFFB9 => 0x200 + (sym - 0xFFB0) as i32, // KP_0..KP_9
        0xFFAA => 0x20A, 0xFFAB => 0x20B, 0xFFAD => 0x20C,
        0xFFAE => 0x20D, 0xFFAF => 0x20E,
        0x20..=0x7E => sym as i32,
        _ => -1,
    }
}
/// Keycode fallback via the (stand-in) first keysym of the keycode.
pub fn ghost_key_from_keycode(first_keysym: u64) -> i32 { ghost_key_from_keysym(first_keysym) }
pub fn ghost_key_from_keysym_or_keycode(sym: u64, keycode_first_keysym: u64) -> i32 {
    let k = ghost_key_from_keysym(sym);
    if k >= 0 { k } else { ghost_key_from_keycode(keycode_first_keysym) }
}

/// Modifier/button masks from X state bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModifierKeys {
    pub left_shift: bool, pub right_shift: bool, pub left_ctrl: bool,
    pub right_ctrl: bool, pub left_alt: bool, pub right_alt: bool, pub os_key: bool,
}
pub fn modifiers_from_state(state: u32) -> ModifierKeys {
    ModifierKeys {
        left_shift: state & (1 << 0) != 0, right_shift: false,
        left_ctrl: state & (1 << 2) != 0, right_ctrl: false,
        left_alt: state & (1 << 3) != 0, right_alt: false,
        os_key: state & (1 << 6) != 0,
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Buttons {
    pub left: bool, pub middle: bool, pub right: bool,
    pub button4: bool, pub button5: bool, pub button6: bool, pub button7: bool,
}
pub fn buttons_from_state(state: u32) -> Buttons {
    Buttons {
        left: state & (1 << 8) != 0, middle: state & (1 << 9) != 0,
        right: state & (1 << 10) != 0, button4: state & (1 << 11) != 0,
        button5: state & (1 << 12) != 0, button6: state & (1 << 13) != 0,
        button7: state & (1 << 14) != 0,
    }
}
/// X button number -> GHOST button (4/5 wheel, 6/7 horizontal wheel).
pub fn ghost_button_from_x(button: u32) -> i32 {
    match button { 1 => 0, 2 => 1, 3 => 2, 4 => 3, 5 => 4, 6 => 5, 7 => 6, _ => -1 }
}

/* ---------------- tablet classification ---------------- */

fn is_filler_char(c: char) -> bool { c.is_whitespace() || matches!(c, '_' | '-' | ';' | ':') }
/// Whole-token match, filler-separated, case-insensitive.
pub fn match_token(haystack: &str, needle: &str) -> bool {
    haystack.split(is_filler_char)
        .any(|tok| !tok.is_empty() && tok.eq_ignore_ascii_case(needle))
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabletMode { #[default] None, Stylus, Eraser }
pub fn tablet_mode_from_name(name: Option<&str>, device_type: Option<&str>) -> TabletMode {
    const STYLUS: [&str; 4] = ["stylus", "wizardpen", "acecad", "pen"];
    const BLACKLIST: [&str; 3] = ["pad", "cursor", "touch"];
    if let Some(t) = device_type {
        if BLACKLIST.iter().any(|b| t.eq_ignore_ascii_case(b)) { return TabletMode::None; }
        if STYLUS.iter().any(|w| match_token(t, w)) { return TabletMode::Stylus; }
        if match_token(t, "eraser") { return TabletMode::Eraser; }
    }
    if let Some(n) = name {
        if STYLUS.iter().any(|w| match_token(n, w)) { return TabletMode::Stylus; }
        if match_token(n, "eraser") { return TabletMode::Eraser; }
    }
    TabletMode::None
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TabletX11 {
    pub mode: TabletMode, pub device_id: u64, pub device: u64,
    pub motion_event: i32, pub prox_in_event: i32, pub prox_out_event: i32,
    pub press_event: i32, pub pressure_levels: i32,
    pub xtilt_levels: i32, pub ytilt_levels: i32, pub in_proximity: bool,
}
impl TabletX11 {
    pub fn pressure_normalized(&self, raw: i32) -> f64 {
        if self.pressure_levels <= 0 { 0.0 }
        else { (f64::from(raw) / f64::from(self.pressure_levels)).clamp(0.0, 1.0) }
    }
}
/// Device descriptor fed to `refresh_xinput_devices` (stand-in for XDeviceInfo).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputDeviceInfo {
    pub id: u64, pub name: String, pub device_type: Option<String>,
    pub axes_max: Vec<i32>,
}

/// Proximity check from valuator state (stand-in for XQueryDeviceState).
pub fn check_tablet_proximity(valuator_mask: &[u8], proximity_bit: i32) -> bool {
    bit_is_on(valuator_mask, proximity_bit)
}

/* ---------------- events ---------------- */

pub mod x_event {
    pub const KEY_PRESS: i32 = 2; pub const KEY_RELEASE: i32 = 3;
    pub const BUTTON_PRESS: i32 = 4; pub const BUTTON_RELEASE: i32 = 5;
    pub const MOTION_NOTIFY: i32 = 6; pub const ENTER_NOTIFY: i32 = 7;
    pub const LEAVE_NOTIFY: i32 = 8; pub const FOCUS_IN: i32 = 9;
    pub const FOCUS_OUT: i32 = 10; pub const EXPOSE: i32 = 12;
    pub const DESTROY_NOTIFY: i32 = 17; pub const UNMAP_NOTIFY: i32 = 18;
    pub const MAP_NOTIFY: i32 = 19; pub const CONFIGURE_NOTIFY: i32 = 22;
    pub const PROPERTY_NOTIFY: i32 = 28; pub const SELECTION_CLEAR: i32 = 29;
    pub const SELECTION_REQUEST: i32 = 30; pub const SELECTION_NOTIFY: i32 = 31;
    pub const CLIENT_MESSAGE: i32 = 33; pub const MAPPING_NOTIFY: i32 = 34;
    pub const GENERIC_EVENT: i32 = 35;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    KeyDown, KeyUp, ButtonDown, ButtonUp, CursorMove, Wheel,
    WindowActivate, WindowDeactivate, WindowClose, WindowSize,
    WindowUpdate, DragDrop, Tablet, ClipboardRequest, MappingChanged,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub kind: EventKind, pub window: u64, pub time_ms: u64,
    pub x: i32, pub y: i32, pub button: i32, pub key: i32,
    pub wheel_delta: i32, pub pressure: f64, pub text: String,
}
impl Event {
    pub fn new(kind: EventKind, window: u64) -> Self {
        Self { kind, window, time_ms: 0, x: 0, y: 0, button: -1, key: -1,
               wheel_delta: 0, pressure: 0.0, text: String::new() }
    }
}
/// One X event, flattened (stand-in for `XEvent`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct XEvent {
    pub event_type: i32, pub window: u64, pub time: u32,
    pub x: i32, pub y: i32, pub x_root: i32, pub y_root: i32,
    pub state: u32, pub keycode: u32, pub button: u32, pub keysym: u64,
    pub width: i32, pub height: i32, pub atom: u64, pub send_event: bool,
}
pub fn route_x_event(xe: &XEvent) -> Option<EventKind> {
    use x_event::*;
    Some(match xe.event_type {
        KEY_PRESS => EventKind::KeyDown,
        KEY_RELEASE => EventKind::KeyUp,
        BUTTON_PRESS => if matches!(xe.button, 4..=7) { EventKind::Wheel }
                        else { EventKind::ButtonDown },
        BUTTON_RELEASE => if matches!(xe.button, 4..=7) { return None; }
                          else { EventKind::ButtonUp },
        MOTION_NOTIFY => EventKind::CursorMove,
        FOCUS_IN | ENTER_NOTIFY | MAP_NOTIFY => EventKind::WindowActivate,
        FOCUS_OUT | LEAVE_NOTIFY | UNMAP_NOTIFY => EventKind::WindowDeactivate,
        DESTROY_NOTIFY => EventKind::WindowClose,
        CONFIGURE_NOTIFY => EventKind::WindowSize,
        EXPOSE => EventKind::WindowUpdate,
        CLIENT_MESSAGE => EventKind::DragDrop,
        SELECTION_REQUEST => EventKind::ClipboardRequest,
        MAPPING_NOTIFY => EventKind::MappingChanged,
        GENERIC_EVENT => EventKind::Tablet,
        _ => return None,
    })
}
pub fn wheel_delta_from_button(button: u32) -> (i32, i32) {
    match button { 4 => (0, 1), 5 => (0, -1), 6 => (1, 0), 7 => (-1, 0), _ => (0, 0) }
}

/* ---------------- clipboard ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipboardTarget { Targets, Utf8String, TextPlainUtf8, String, Incr }
impl ClipboardTarget {
    pub fn from_atom(atom: u64, atoms: &Atoms) -> Option<Self> {
        if atom == atoms.targets { Some(Self::Targets) }
        else if atom == atoms.utf8_string { Some(Self::Utf8String) }
        else if atom == atoms.text_plain_utf8 { Some(Self::TextPlainUtf8) }
        else if atom == atoms.incr { Some(Self::Incr) }
        else { None }
    }
}
/// INCR incremental transfer state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IncrTransfer {
    pub data: Vec<u8>, pub offset: usize, pub chunk_size: usize, pub done: bool,
}
impl IncrTransfer {
    pub fn new(data: Vec<u8>, chunk_size: usize) -> Self {
        Self { data, offset: 0, chunk_size: chunk_size.max(1), done: false }
    }
    pub fn next_chunk(&mut self) -> &[u8] {
        if self.offset >= self.data.len() { self.done = true; return &[]; }
        let end = (self.offset + self.chunk_size).min(self.data.len());
        let chunk = &self.data[self.offset..end];
        self.offset = end;
        chunk
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClipboardState {
    pub clipboard: String, pub selection: String,
    pub owns_clipboard: bool, pub owns_selection: bool,
}
impl ClipboardState {
    pub fn put(&mut self, buffer: &str, selection: bool) {
        if selection { self.selection = buffer.to_string(); self.owns_selection = true; }
        else { self.clipboard = buffer.to_string(); self.owns_clipboard = true; }
    }
    pub fn get(&self, selection: bool) -> &str {
        if selection { &self.selection } else { &self.clipboard }
    }
    /// Answer a SelectionRequest for the owned selection.
    pub fn serve_request(&self, selection: bool, target: ClipboardTarget,
                         atoms: &Atoms) -> Option<Vec<u8>> {
        let owned = if selection { self.owns_selection } else { self.owns_clipboard };
        if !owned { return None; }
        match target {
            ClipboardTarget::Targets => {
                let mut out = Vec::new();
                for a in [atoms.targets, atoms.utf8_string, atoms.text_plain_utf8] {
                    out.extend_from_slice(&a.to_ne_bytes());
                }
                Some(out)
            }
            ClipboardTarget::Utf8String | ClipboardTarget::TextPlainUtf8
            | ClipboardTarget::String => Some(self.get(selection).as_bytes().to_vec()),
            ClipboardTarget::Incr => None,
        }
    }
    pub fn selection_clear(&mut self, selection: bool) {
        if selection { self.owns_selection = false; } else { self.owns_clipboard = false; }
    }
}

/* ---------------- dialog ---------------- */

pub fn split_text(text: &str, seps: &str) -> Vec<String> {
    text.split(|c| seps.contains(c)).filter(|s| !s.is_empty())
        .map(|s| s.to_string()).collect()
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialogData {
    pub title: String, pub lines: Vec<String>,
    pub continue_label: String, pub help_label: Option<String>,
    pub link: Option<String>, pub result: Option<bool>,
}
impl DialogData {
    pub fn new(title: &str, message: &str) -> Self {
        Self { title: title.to_string(),
               lines: message.lines().map(|l| l.to_string()).collect(),
               continue_label: "Continue".into(), help_label: None,
               link: None, result: None }
    }
    pub fn click(&mut self, continue_button: bool) { self.result = Some(continue_button); }
}

/* ---------------- timestamp ---------------- */

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimestampData { pub base_ms: u64, pub last_event_time: u32, pub offset_ms: i64 }
impl TimestampData {
    /// X server time (u32 ms) -> system ms (`ms_from_input_time`).
    pub fn ms_from_input_time(&mut self, time: u32) -> u64 {
        let diff = time.wrapping_sub(self.last_event_time) as i32 as i64;
        self.last_event_time = time;
        self.offset_ms += diff;
        (self.base_ms as i64 + self.offset_ms).max(0) as u64
    }
    pub fn last_event_time(&self) -> u32 { self.last_event_time }
}
/// Scanner predicate: first event carrying a timestamp seeds the base.
pub fn init_timestamp_scanner(event_time: u32) -> Option<u32> {
    if event_time != 0 { Some(event_time) } else { None }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedAction {
    OpenDisplay, CloseDisplay, InternAtoms, CreateWindow, DestroyWindow,
    CreateContext, DisposeContext, OpenInputMethod, CloseInputMethod,
    NextEvent, CheckIfEvent, WarpPointer, QueryPointer, GetImage,
    ConvertSelection, SetSelectionOwner, SendSelectionNotify,
    ListInputDevices, OpenDevice, CloseDevice, ShowMessageBox,
    OverrideErrorHandlers, RestoreErrorHandlers, Flush, Sync,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DisplayRect { pub left: i32, pub top: i32, pub width: u32, pub height: u32 }

#[derive(Clone, Debug)]
pub struct SystemX11 {
    pub display: u64, pub atoms: Atoms, pub xim: u64, pub xic: u64,
    pub tablets: Vec<TabletX11>, pub xinput_present: bool,
    pub displays: Vec<DisplayRect>, pub cursor: (i32, i32),
    pub modifiers: ModifierKeys, pub buttons: Buttons,
    pub clipboard: ClipboardState, pub windows: Vec<(u64, u64)>, // ghost id, X window
    pub dirty_windows: Vec<u64>, pub next_window_id: u64, pub next_context_id: u64,
    pub events: Vec<Event>, pub timestamp: TimestampData, pub now_ms: u64,
    pub use_xwayland_hack: bool, pub error_handlers_installed: bool,
    pub actions: Vec<RecordedAction>,
}
impl Default for SystemX11 { fn default() -> Self { Self::new() } }
impl SystemX11 {
    pub fn new() -> Self {
        Self { display: 0, atoms: Atoms::default(), xim: 0, xic: 0,
            tablets: Vec::new(), xinput_present: false,
            displays: vec![DisplayRect { left: 0, top: 0, width: 1920, height: 1080 }],
            cursor: (0, 0), modifiers: ModifierKeys::default(),
            buttons: Buttons::default(), clipboard: ClipboardState::default(),
            windows: Vec::new(), dirty_windows: Vec::new(),
            next_window_id: 1, next_context_id: 1, events: Vec::new(),
            timestamp: TimestampData::default(), now_ms: 0,
            use_xwayland_hack: false, error_handlers_installed: false,
            actions: Vec::new() }
    }
    pub fn init(&mut self) -> Success {
        self.display = 1;
        self.actions.push(RecordedAction::OpenDisplay);
        self.atoms.intern_all();
        self.actions.push(RecordedAction::InternAtoms);
        self.error_handlers_installed = true;
        self.actions.push(RecordedAction::OverrideErrorHandlers);
        let _ = self.open_x11_im();
        self.refresh_xinput_devices(&[]);
        Success::Success
    }
    pub fn exit(&mut self) {
        self.clear_xinput_devices();
        self.destroy_im();
        self.display = 0;
        self.actions.push(RecordedAction::CloseDisplay);
    }
    pub fn get_milli_seconds(&self) -> u64 { self.now_ms }
    pub fn ms_from_input_time(&mut self, time: u32) -> u64 {
        self.timestamp.ms_from_input_time(time)
    }
    pub fn last_event_time(&self) -> u32 { self.timestamp.last_event_time() }
    pub fn get_num_displays(&self) -> u8 { self.displays.len().min(255) as u8 }
    pub fn main_display_dimensions(&self) -> (u32, u32) {
        match self.displays.first() { Some(d) => (d.width, d.height), None => (0, 0) }
    }
    pub fn all_display_dimensions(&self) -> (u32, u32) {
        if self.displays.is_empty() { return (0, 0); }
        let (mut l, mut t, mut r, mut b) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for d in &self.displays {
            l = l.min(d.left); t = t.min(d.top);
            r = r.max(d.left + d.width as i32); b = b.max(d.top + d.height as i32);
        }
        ((r - l) as u32, (b - t) as u32)
    }
    pub fn create_window(&mut self, _title: &str, _state: WindowState) -> u64 {
        let id = self.next_window_id; self.next_window_id += 1;
        self.windows.push((id, id + 0x1000));
        self.actions.push(RecordedAction::CreateWindow); id
    }
    pub fn create_offscreen_context(&mut self) -> u64 {
        let id = self.next_context_id; self.next_context_id += 1;
        self.actions.push(RecordedAction::CreateContext); id
    }
    pub fn dispose_context(&mut self, _ctx: u64) -> Success {
        self.actions.push(RecordedAction::DisposeContext); Success::Success
    }
    pub fn open_x11_im(&mut self) -> bool {
        self.xim = 1; self.xic = 1;
        self.actions.push(RecordedAction::OpenInputMethod); true
    }
    pub fn destroy_im(&mut self) {
        self.xim = 0; self.xic = 0;
        self.actions.push(RecordedAction::CloseInputMethod);
    }
    pub fn find_ghost_window(&self, x_window: u64) -> Option<u64> {
        self.windows.iter().find(|w| w.1 == x_window).map(|w| w.0)
    }
    pub fn sleep_till_event(&mut self, _max_sleep_ms: i64) {
        self.actions.push(RecordedAction::CheckIfEvent);
    }
    pub fn process_events(&mut self, wait_for_event: bool, queue: &[XEvent]) -> bool {
        if wait_for_event && queue.is_empty() { self.sleep_till_event(100); }
        for xe in queue {
            self.actions.push(RecordedAction::NextEvent);
            self.process_event(xe);
        }
        self.generate_window_expose_events();
        true
    }
    pub fn process_event(&mut self, xe: &XEvent) -> Option<Event> {
        let kind = route_x_event(xe)?;
        let window = self.find_ghost_window(xe.window).unwrap_or(0);
        let mut e = Event::new(kind, window);
        e.time_ms = self.ms_from_input_time(xe.time);
        e.x = xe.x; e.y = xe.y;
        self.modifiers = modifiers_from_state(xe.state);
        self.buttons = buttons_from_state(xe.state);
        match kind {
            EventKind::KeyDown | EventKind::KeyUp => {
                e.key = ghost_key_from_keysym_or_keycode(xe.keysym, xe.keysym);
                e.text = char::from_u32(xe.keysym as u32)
                    .filter(|c| !c.is_control()).map(|c| c.to_string()).unwrap_or_default();
            }
            EventKind::ButtonDown | EventKind::ButtonUp => {
                e.button = ghost_button_from_x(xe.button);
            }
            EventKind::Wheel => {
                let (_dx, dy) = wheel_delta_from_button(xe.button);
                e.wheel_delta = dy;
            }
            EventKind::CursorMove => { self.cursor = (xe.x_root, xe.y_root); }
            EventKind::WindowClose => {
                if xe.atom == self.atoms.wm_delete_window {
                    self.windows.retain(|w| w.0 != window);
                }
            }
            EventKind::ClipboardRequest => {
                self.actions.push(RecordedAction::SendSelectionNotify);
            }
            _ => {}
        }
        self.events.push(e.clone());
        Some(e)
    }
    pub fn get_pixel_at_cursor(&mut self) -> [f32; 3] {
        self.actions.push(RecordedAction::GetImage); [0.0, 0.0, 0.0]
    }
    pub fn get_modifier_keys(&self) -> ModifierKeys { self.modifiers }
    pub fn get_buttons(&self) -> Buttons { self.buttons }
    pub fn get_cursor_position(&mut self) -> (i32, i32) {
        self.actions.push(RecordedAction::QueryPointer); self.cursor
    }
    pub fn set_cursor_position(&mut self, x: i32, y: i32) -> Success {
        self.cursor = (x, y);
        self.actions.push(RecordedAction::WarpPointer); Success::Success
    }
    pub fn get_capabilities(&self) -> u32 {
        // ALL minus clipboard-image, IME, decoration styles, RGBA cursor,
        // cursor generator, window path.
        const ALL: u32 = 0xFFFF;
        ALL & !((1 << 0) | (1 << 1) | (1 << 2) | (1 << 3) | (1 << 4) | (1 << 5))
    }
    pub fn add_dirty_window(&mut self, window: u64) {
        if !self.dirty_windows.contains(&window) { self.dirty_windows.push(window); }
    }
    pub fn generate_window_expose_events(&mut self) -> bool {
        let dirty = std::mem::take(&mut self.dirty_windows);
        let any = !dirty.is_empty();
        for w in dirty {
            let mut e = Event::new(EventKind::WindowUpdate, w);
            e.time_ms = self.now_ms;
            self.events.push(e);
        }
        any
    }
    pub fn get_clipboard(&mut self, selection: bool) -> String {
        self.actions.push(RecordedAction::ConvertSelection);
        self.clipboard.get(selection).to_string()
    }
    pub fn put_clipboard(&mut self, buffer: &str, selection: bool) {
        self.clipboard.put(buffer, selection);
        self.actions.push(RecordedAction::SetSelectionOwner);
    }
    pub fn show_message_box(&mut self, title: &str, message: &str) -> Success {
        let _dialog = DialogData::new(title, message);
        self.actions.push(RecordedAction::ShowMessageBox); Success::Success
    }
    pub fn push_drag_drop_event(&mut self, window: u64, x: i32, y: i32,
                                text: String) -> Success {
        let mut e = Event::new(EventKind::DragDrop, window);
        e.x = x; e.y = y; e.text = text;
        self.events.push(e); Success::Success
    }
    pub fn refresh_xinput_devices(&mut self, devices: &[InputDeviceInfo]) {
        self.clear_xinput_devices();
        if !self.xinput_present { return; }
        self.actions.push(RecordedAction::ListInputDevices);
        for dev in devices {
            let mode = tablet_mode_from_name(Some(&dev.name), dev.device_type.as_deref());
            if mode == TabletMode::None { continue; }
            let axis = |i: usize| dev.axes_max.get(i).copied().unwrap_or(0);
            self.tablets.push(TabletX11 {
                mode, device_id: dev.id, device: dev.id,
                pressure_levels: axis(2),
                xtilt_levels: if dev.axes_max.len() > 3 { axis(3) } else { 0 },
                ytilt_levels: if dev.axes_max.len() > 4 { axis(4) } else { 0 },
                ..TabletX11::default()
            });
            self.actions.push(RecordedAction::OpenDevice);
        }
    }
    pub fn clear_xinput_devices(&mut self) {
        if !self.tablets.is_empty() { self.actions.push(RecordedAction::CloseDevice); }
        self.tablets.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bits_and_keys() {
        assert!(bit_is_on(&[0b0000_0100], 2));
        assert!(!bit_is_on(&[0b0000_0100], 3));
        assert_eq!(ghost_key_from_keysym(0xFF1B), 27);
        assert_eq!(ghost_key_from_keysym(b'a' as u64), b'a' as i32);
        assert_eq!(ghost_key_from_keysym_or_keycode(0x6C1, b'l' as u64), b'l' as i32);
        assert_eq!(ghost_button_from_x(1), 0);
        assert_eq!(wheel_delta_from_button(4), (0, 1));
    }
    #[test]
    fn tablet_classification() {
        assert_eq!(tablet_mode_from_name(Some("Wacom Intuos Pen stylus"), Some("STYLUS")),
                   TabletMode::Stylus);
        assert_eq!(tablet_mode_from_name(Some("Pen and Eraser"), Some("ERASER")),
                   TabletMode::Eraser);
        assert_eq!(tablet_mode_from_name(Some("Wacom Pad"), Some("PAD")), TabletMode::None);
        assert_eq!(tablet_mode_from_name(Some("penultimate mouse"), None), TabletMode::None);
        assert!(match_token("Wacom-Intuos_pen", "pen"));
    }
    #[test]
    fn event_dispatch_and_dirty() {
        let mut s = SystemX11::new();
        assert_eq!(s.init(), Success::Success);
        let win = s.create_window("t", WindowState::Normal);
        let xwin = s.windows[0].1;
        let xe = XEvent { event_type: x_event::BUTTON_PRESS, window: xwin,
                          button: 4, time: 100, ..XEvent::default() };
        let e = s.process_event(&xe).unwrap();
        assert_eq!(e.kind, EventKind::Wheel);
        assert_eq!(e.wheel_delta, 1);
        assert_eq!(e.window, win);
        s.add_dirty_window(win); s.add_dirty_window(win);
        assert!(s.generate_window_expose_events());
        assert!(!s.generate_window_expose_events());
    }
    #[test]
    fn clipboard_negotiation() {
        let mut s = SystemX11::new();
        s.init();
        s.put_clipboard("hello", false);
        let targets = s.clipboard.serve_request(false, ClipboardTarget::Targets, &s.atoms)
            .unwrap();
        assert_eq!(targets.len(), 24);
        let text = s.clipboard.serve_request(false, ClipboardTarget::Utf8String, &s.atoms)
            .unwrap();
        assert_eq!(text, b"hello");
        s.clipboard.selection_clear(false);
        assert!(s.clipboard.serve_request(false, ClipboardTarget::Utf8String, &s.atoms).is_none());
        let mut incr = IncrTransfer::new(b"abcdef".to_vec(), 2);
        assert_eq!(incr.next_chunk(), b"ab");
        assert_eq!(incr.next_chunk(), b"cd");
    }
    #[test]
    fn timestamp_wrap_and_devices() {
        let mut ts = TimestampData { base_ms: 500, last_event_time: u32::MAX - 5, offset_ms: 0 };
        assert_eq!(ts.ms_from_input_time(4), 510);
        let mut s = SystemX11::new();
        s.xinput_present = true;
        s.refresh_xinput_devices(&[
            InputDeviceInfo { id: 10, name: "Wacom Pen".into(),
                              device_type: Some("STYLUS".into()),
                              axes_max: vec![100, 100, 2047, 63, 63] },
            InputDeviceInfo { id: 11, name: "Mouse".into(), device_type: None,
                              axes_max: vec![] },
        ]);
        assert_eq!(s.tablets.len(), 1);
        assert_eq!(s.tablets[0].pressure_levels, 2047);
        assert!((s.tablets[0].pressure_normalized(2047) - 1.0).abs() < 1e-9);
    }
}
