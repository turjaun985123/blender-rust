//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemWin32.cc`.
//!
//! Win32 back-end: raw-input keyboard/NDOF, Wintab & Windows-Ink pointer,
//! trackpad, wheel accumulation, clipboard (text + DIBV5/PNG/file-path image),
//! console handling and the window-procedure message dispatch. Win32 handles
//! are stand-ins; every OS call is recorded as an action. Key conversion,
//! message routing and accumulation logic are real.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemWin32.cc";
pub const ORIGINAL_LINES: u32 = 3003;
pub const STATUS: &str = "written-partial: HWND/HDC/HKL/RAWINPUT/Wintab/D3D handles are stand-ins and Win32 calls recorded as actions; s_wndProc condensed to message-routing table; clipboard image codecs (DIBV5/PNG/ImBuf) modelled as format selection over pixel buffers";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Success { #[default] Failure = 0, Success = 1 }
impl Success { pub fn is_success(self) -> bool { self == Success::Success } }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum WindowState { #[default] Normal = 0, Maximized = 1, Minimized = 2, FullScreen = 3 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum TabletApi { #[default] Wintab = 0, WindowsInk = 1 }

pub const WINDOW_CLASS_NAME: &str = "GHOST_WindowClass";
pub const WHEEL_DELTA: i32 = 120;

/* ---------------- NDOF long-button translation ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum NdofButton {
    Bottom = 3, Left = 5, Back = 6, RollCcw = 9, Iso2 = 11,
    SpinCcw = 32, TiltCcw = 34, SaveV1 = 103, SaveV2 = 104, SaveV3 = 105,
}
/// Known SpaceMouse long-press ids map to named buttons; others pass through.
pub fn translate_long_button_to_ndof_button(long_key: u16) -> u16 {
    match long_key {
        3 | 5 | 6 | 9 | 11 | 32 | 34 | 103 | 104 | 105 => long_key,
        other => other,
    }
}
pub fn ndof_button_name(long_key: u16) -> Option<&'static str> {
    Some(match long_key {
        3 => "bottom", 5 => "left", 6 => "back", 9 => "roll_ccw", 11 => "iso2",
        32 => "spin_ccw", 34 => "tilt_ccw", 103 => "save_v1",
        104 => "save_v2", 105 => "save_v3", _ => return None,
    })
}

/* ---------------- raw input registration ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RawInputDevice { pub usage_page: u16, pub usage: u16 }
pub fn raw_input_devices(with_ndof: bool) -> Vec<RawInputDevice> {
    let mut v = vec![RawInputDevice { usage_page: 0x01, usage: 0x06 }]; // keyboard
    if with_ndof { v.push(RawInputDevice { usage_page: 0x01, usage: 0x08 }); } // multi-axis
    v
}

/* ---------------- keys ---------------- */

pub mod vk {
    pub const BACK: i16 = 0x08; pub const TAB: i16 = 0x09; pub const RETURN: i16 = 0x0D;
    pub const SHIFT: i16 = 0x10; pub const CONTROL: i16 = 0x11; pub const MENU: i16 = 0x12;
    pub const PAUSE: i16 = 0x13; pub const CAPITAL: i16 = 0x14; pub const ESCAPE: i16 = 0x1B;
    pub const SPACE: i16 = 0x20; pub const PRIOR: i16 = 0x21; pub const NEXT: i16 = 0x22;
    pub const END: i16 = 0x23; pub const HOME: i16 = 0x24;
    pub const LEFT: i16 = 0x25; pub const UP: i16 = 0x26; pub const RIGHT: i16 = 0x27;
    pub const DOWN: i16 = 0x28; pub const INSERT: i16 = 0x2D; pub const DELETE: i16 = 0x2E;
    pub const LWIN: i16 = 0x5B; pub const RWIN: i16 = 0x5C; pub const APPS: i16 = 0x5D;
    pub const NUMPAD0: i16 = 0x60; pub const MULTIPLY: i16 = 0x6A; pub const ADD: i16 = 0x6B;
    pub const SUBTRACT: i16 = 0x6D; pub const DECIMAL: i16 = 0x6E; pub const DIVIDE: i16 = 0x6F;
    pub const F1: i16 = 0x70; pub const NUMLOCK: i16 = 0x90; pub const SCROLL: i16 = 0x91;
    pub const LSHIFT: i16 = 0xA0; pub const RSHIFT: i16 = 0xA1;
    pub const LCONTROL: i16 = 0xA2; pub const RCONTROL: i16 = 0xA3;
    pub const LMENU: i16 = 0xA4; pub const RMENU: i16 = 0xA5;
    pub const OEM_1: i16 = 0xBA; pub const OEM_PLUS: i16 = 0xBB; pub const OEM_COMMA: i16 = 0xBC;
    pub const OEM_MINUS: i16 = 0xBD; pub const OEM_PERIOD: i16 = 0xBE; pub const OEM_2: i16 = 0xBF;
    pub const OEM_3: i16 = 0xC0; pub const OEM_4: i16 = 0xDB; pub const OEM_5: i16 = 0xDC;
    pub const OEM_6: i16 = 0xDD; pub const OEM_7: i16 = 0xDE; pub const OEM_8: i16 = 0xDF;
}
/// GHOST key ids used here: ASCII for printables, 0x100+ for specials, -1 unknown.
pub fn convert_key(vkey: i16, _scan_code: i16, extend: i16) -> i32 {
    use vk::*;
    match vkey {
        0x30..=0x39 => i32::from(vkey),                    // '0'..'9'
        0x41..=0x5A => i32::from(vkey) + 32,               // 'a'..'z'
        NUMPAD0..=0x69 => 0x200 + i32::from(vkey - NUMPAD0),
        F1..=0x7B => 0x120 + i32::from(vkey - F1),         // F1..F12
        ESCAPE => 27, TAB => 9, RETURN => if extend != 0 { 0x201 } else { 13 },
        BACK => 8, SPACE => 32, DELETE => 127,
        HOME => 0x100, END => 0x101, PRIOR => 0x102, NEXT => 0x103,
        LEFT => 0x104, RIGHT => 0x105, UP => 0x106, DOWN => 0x107,
        INSERT => 0x108, PAUSE => 0x109,
        SHIFT | LSHIFT => 0x110, RSHIFT => 0x111,
        CONTROL | LCONTROL => 0x112, RCONTROL => 0x113,
        MENU | LMENU => 0x114, RMENU => 0x115,
        LWIN | RWIN => 0x116, APPS => 0x117,
        CAPITAL => 0x118, NUMLOCK => 0x119, SCROLL => 0x11A,
        MULTIPLY => 0x20A, ADD => 0x20B, SUBTRACT => 0x20C,
        DECIMAL => 0x20D, DIVIDE => 0x20E,
        OEM_1 => ';' as i32, OEM_PLUS => '=' as i32, OEM_COMMA => ',' as i32,
        OEM_MINUS => '-' as i32, OEM_PERIOD => '.' as i32, OEM_2 => '/' as i32,
        OEM_3 => '`' as i32, OEM_4 => '[' as i32, OEM_5 => '\\' as i32,
        OEM_6 => ']' as i32, OEM_7 => '\'' as i32,
        _ => -1,
    }
}
/// Exotic-layout fallback (`processSpecialKey`): char from MapVirtualKey.
pub fn process_special_key(vkey: i16, mapped_char: Option<char>, lang_id: u16) -> i32 {
    if vkey == 0xFF { return -1; }
    match mapped_char {
        Some('"') | Some('\'') => '\'' as i32,
        Some('.') => 0x20D,
        Some('/') => '/' as i32,
        Some('`') | Some('²') => '`' as i32,
        Some('i') => 'i' as i32,
        _ => {
            if vkey == vk::OEM_7 { '\'' as i32 }
            else if vkey == vk::OEM_8 && (lang_id & 0x3FF) == 0x0C { 0x12C } // F13, French
            else { -1 }
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RawKeyboard { pub make_code: u16, pub flags: u16, pub vkey: u16, pub message: u32 }
impl RawKeyboard {
    pub const RI_KEY_BREAK: u16 = 0x01;
    pub const RI_KEY_E0: u16 = 0x02;
    pub const RI_KEY_E1: u16 = 0x04;
    pub const WM_KEYUP: u32 = 0x0101;
    pub const WM_SYSKEYUP: u32 = 0x0105;
}
/// `hardKey`: true keys from raw input; sticky-keys release via message too.
pub fn hard_key(raw: &RawKeyboard) -> (i32, bool) {
    let key_down = raw.flags & RawKeyboard::RI_KEY_BREAK == 0
        && raw.message != RawKeyboard::WM_KEYUP
        && raw.message != RawKeyboard::WM_SYSKEYUP;
    let extend = (raw.flags & (RawKeyboard::RI_KEY_E1 | RawKeyboard::RI_KEY_E0)) as i16;
    (convert_key(raw.vkey as i16, raw.make_code as i16, extend), key_down)
}

/* ---------------- events / messages ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    ButtonDown, ButtonUp, CursorMove, KeyDown, KeyUp, WheelVertical,
    WheelHorizontal, WindowActivate, WindowDeactivate, WindowClose,
    WindowSize, WindowMove, DragDrop, Ime, Trackpad, NdofMotion, NdofButton,
    Tablet, Paint, Quit,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub kind: EventKind, pub window: u64, pub time_ms: u64,
    pub x: i32, pub y: i32, pub button: i32, pub key: i32,
    pub wheel_notches: i32, pub pressure: f64, pub text: String,
}
impl Event {
    pub fn new(kind: EventKind, window: u64) -> Self {
        Self { kind, window, time_ms: 0, x: 0, y: 0, button: 0, key: -1,
               wheel_notches: 0, pressure: 0.0, text: String::new() }
    }
}
pub mod wm {
    pub const DESTROY: u32 = 0x0002; pub const MOVE: u32 = 0x0003;
    pub const SIZE: u32 = 0x0005; pub const ACTIVATE: u32 = 0x0006;
    pub const SETFOCUS: u32 = 0x0007; pub const KILLFOCUS: u32 = 0x0008;
    pub const PAINT: u32 = 0x000F; pub const CLOSE: u32 = 0x0010;
    pub const QUIT: u32 = 0x0012; pub const ERASEBKGND: u32 = 0x0014;
    pub const GETMINMAXINFO: u32 = 0x0024; pub const SETCURSOR: u32 = 0x0020;
    pub const INPUT: u32 = 0x00FF; pub const KEYDOWN: u32 = 0x0100;
    pub const KEYUP: u32 = 0x0101; pub const CHAR: u32 = 0x0102;
    pub const SYSKEYDOWN: u32 = 0x0104; pub const SYSKEYUP: u32 = 0x0105;
    pub const IME_STARTCOMPOSITION: u32 = 0x010D;
    pub const IME_ENDCOMPOSITION: u32 = 0x010E;
    pub const IME_COMPOSITION: u32 = 0x010F;
    pub const MOUSEMOVE: u32 = 0x0200;
    pub const LBUTTONDOWN: u32 = 0x0201; pub const LBUTTONUP: u32 = 0x0202;
    pub const RBUTTONDOWN: u32 = 0x0204; pub const RBUTTONUP: u32 = 0x0205;
    pub const MBUTTONDOWN: u32 = 0x0207; pub const MBUTTONUP: u32 = 0x0208;
    pub const MOUSEWHEEL: u32 = 0x020A; pub const XBUTTONDOWN: u32 = 0x020B;
    pub const XBUTTONUP: u32 = 0x020C; pub const MOUSEHWHEEL: u32 = 0x020E;
    pub const DROPFILES: u32 = 0x0233;
    pub const POINTERUPDATE: u32 = 0x0245; pub const POINTERDOWN: u32 = 0x0246;
    pub const POINTERUP: u32 = 0x0247;
    pub const WT_PACKET: u32 = 0x7FF0; // Wintab range base (stand-in)
}
/// Route a window message to an event kind (`s_wndProc` dispatch table).
pub fn wnd_proc_route(msg: u32) -> Option<EventKind> {
    use wm::*;
    Some(match msg {
        LBUTTONDOWN | RBUTTONDOWN | MBUTTONDOWN | XBUTTONDOWN | POINTERDOWN =>
            EventKind::ButtonDown,
        LBUTTONUP | RBUTTONUP | MBUTTONUP | XBUTTONUP | POINTERUP => EventKind::ButtonUp,
        MOUSEMOVE | POINTERUPDATE => EventKind::CursorMove,
        MOUSEWHEEL => EventKind::WheelVertical,
        MOUSEHWHEEL => EventKind::WheelHorizontal,
        KEYDOWN | SYSKEYDOWN => EventKind::KeyDown,
        KEYUP | SYSKEYUP => EventKind::KeyUp,
        SIZE => EventKind::WindowSize,
        MOVE => EventKind::WindowMove,
        ACTIVATE | SETFOCUS => EventKind::WindowActivate,
        KILLFOCUS => EventKind::WindowDeactivate,
        CLOSE | DESTROY => EventKind::WindowClose,
        DROPFILES => EventKind::DragDrop,
        IME_STARTCOMPOSITION | IME_ENDCOMPOSITION | IME_COMPOSITION => EventKind::Ime,
        WT_PACKET => EventKind::Tablet,
        PAINT => EventKind::Paint,
        QUIT => EventKind::Quit,
        _ => return None,
    })
}
pub fn button_from_message(msg: u32, xbutton: u16) -> i32 {
    use wm::*;
    match msg {
        LBUTTONDOWN | LBUTTONUP => 0,
        MBUTTONDOWN | MBUTTONUP => 1,
        RBUTTONDOWN | RBUTTONUP => 2,
        XBUTTONDOWN | XBUTTONUP => if xbutton == 1 { 3 } else { 4 },
        _ => -1,
    }
}
/// Signed wheel delta packed in the high word of wParam.
pub fn wheel_delta_from_wparam(wparam: u64) -> i32 {
    ((wparam >> 16) & 0xFFFF) as u16 as i16 as i32
}
pub fn xy_from_lparam(lparam: i64) -> (i32, i32) {
    ((lparam & 0xFFFF) as u16 as i16 as i32,
     ((lparam >> 16) & 0xFFFF) as u16 as i16 as i32)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedAction {
    InitCommonControls, SetProcessDpiAware, RegisterRawInputDevices,
    QueryPerformanceFrequency, RegisterClass, UnregisterClass,
    CreateWindow, CreateOffscreenContext, DisposeContext,
    CreateContextD3d, DisposeContextD3d, PeekMessage, TranslateMessage,
    DispatchMessage, GetCursorPos, SetCursorPos, GetPixel,
    GetKeyboardLayout, MapVirtualKey, PutClipboard, GetClipboard,
    PutClipboardImage, GetClipboardImage, ShowMessageBox,
    ShowConsole, HideConsole, FreeConsole, AllocConsole,
    WintabPacket, TrackpadDrive,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModifierKeys {
    pub left_shift: bool, pub right_shift: bool, pub left_ctrl: bool,
    pub right_ctrl: bool, pub left_alt: bool, pub right_alt: bool, pub os_key: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Buttons {
    pub left: bool, pub middle: bool, pub right: bool,
    pub button4: bool, pub button5: bool, pub button6: bool, pub button7: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DisplayRect { pub left: i32, pub top: i32, pub width: u32, pub height: u32, pub primary: bool }

/// Clipboard image source format, in the original's preference order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipboardImageFormat { FilePath, DibV5, Png, Dib }
pub fn clipboard_image_format(available: &[ClipboardImageFormat]) -> Option<ClipboardImageFormat> {
    for want in [ClipboardImageFormat::FilePath, ClipboardImageFormat::DibV5,
                 ClipboardImageFormat::Png, ClipboardImageFormat::Dib] {
        if available.contains(&want) { return Some(want); }
    }
    None
}
/// BGRA (DIB) <-> RGBA packed-u32 conversion.
pub fn bgra_to_rgba(px: u32) -> u32 {
    (px & 0xFF00_FF00) | ((px & 0xFF) << 16) | ((px >> 16) & 0xFF)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TabletState {
    pub proximity: bool, pub x: i32, pub y: i32, pub pressure: f64,
    pub tilt: (f64, f64), pub buttons: u32, pub eraser: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrackpadState { pub contacts: u32, pub dx: f64, pub dy: f64, pub scale: f64 }

/// Started-from-command-prompt heuristic over parent process name.
pub fn is_started_from_command_prompt(parent_name: Option<&str>) -> bool {
    match parent_name {
        Some(name) => {
            let n = name.to_ascii_lowercase();
            n.contains("cmd.exe") || n.contains("powershell") || n.contains("windowsterminal")
        }
        None => false,
    }
}

#[derive(Clone, Debug)]
pub struct SystemWin32 {
    pub has_performance_counter: bool, pub freq: i64,
    pub has_alt_gr: bool, pub lang_id: u16, pub keylayout: u64,
    pub console_status: bool, pub started_from_prompt: bool,
    pub wheel_delta_accum_vertical: i32, pub wheel_delta_accum_horizontal: i32,
    pub displays: Vec<DisplayRect>, pub cursor: (i32, i32),
    pub cursor_preferred_logical_size: u32,
    pub modifiers: ModifierKeys, pub buttons: Buttons,
    pub clipboard: String, pub clipboard_image: Option<(Vec<u32>, i32, i32)>,
    pub tablet_api: TabletApi, pub tablet: TabletState,
    pub trackpad: TrackpadState, pub debug_flags: u32,
    pub windows: Vec<u64>, pub next_window_id: u64, pub next_context_id: u64,
    pub events: Vec<Event>, pub message_time_ms: u64, pub now_ms: u64,
    pub actions: Vec<RecordedAction>,
}
impl Default for SystemWin32 { fn default() -> Self { Self::new() } }
impl SystemWin32 {
    pub fn new() -> Self {
        Self { has_performance_counter: false, freq: 0, has_alt_gr: false,
            lang_id: 0, keylayout: 0, console_status: true, started_from_prompt: false,
            wheel_delta_accum_vertical: 0, wheel_delta_accum_horizontal: 0,
            displays: vec![DisplayRect { left: 0, top: 0, width: 1920, height: 1080, primary: true }],
            cursor: (0, 0), cursor_preferred_logical_size: 32,
            modifiers: ModifierKeys::default(), buttons: Buttons::default(),
            clipboard: String::new(), clipboard_image: None,
            tablet_api: TabletApi::Wintab, tablet: TabletState::default(),
            trackpad: TrackpadState::default(), debug_flags: 0,
            windows: Vec::new(), next_window_id: 1, next_context_id: 1,
            events: Vec::new(), message_time_ms: 0, now_ms: 0, actions: Vec::new() }
    }
    pub fn init(&mut self) -> Success {
        self.actions.push(RecordedAction::InitCommonControls);
        self.actions.push(RecordedAction::SetProcessDpiAware);
        self.actions.push(RecordedAction::RegisterRawInputDevices);
        self.actions.push(RecordedAction::QueryPerformanceFrequency);
        self.actions.push(RecordedAction::RegisterClass);
        self.handle_keyboard_change();
        Success::Success
    }
    pub fn exit(&mut self) -> Success {
        self.windows.clear();
        self.actions.push(RecordedAction::UnregisterClass);
        Success::Success
    }
    pub fn handle_keyboard_change(&mut self) {
        self.actions.push(RecordedAction::GetKeyboardLayout);
        self.lang_id = (self.keylayout & 0xFFFF) as u16;
    }
    pub fn performance_counter_to_millis(&self, ticks: i64) -> u64 {
        if !self.has_performance_counter || self.freq <= 0 { return 0; }
        ((ticks as i128 * 1000) / self.freq as i128).max(0) as u64
    }
    pub fn get_milli_seconds(&self) -> u64 { self.now_ms }
    pub fn get_message_time(&self) -> u64 { self.message_time_ms }
    pub fn get_num_displays(&self) -> u8 { self.displays.len().min(255) as u8 }
    pub fn main_display_dimensions(&self) -> (u32, u32) {
        match self.displays.iter().find(|d| d.primary).or_else(|| self.displays.first()) {
            Some(d) => (d.width, d.height), None => (0, 0),
        }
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
        self.windows.push(id);
        self.actions.push(RecordedAction::CreateWindow); id
    }
    pub fn create_offscreen_context(&mut self) -> u64 {
        let id = self.next_context_id; self.next_context_id += 1;
        self.actions.push(RecordedAction::CreateOffscreenContext); id
    }
    pub fn dispose_context(&mut self, _ctx: u64) -> Success {
        self.actions.push(RecordedAction::DisposeContext); Success::Success
    }
    pub fn create_offscreen_context_d3d(&mut self) -> u64 {
        let id = self.next_context_id; self.next_context_id += 1;
        self.actions.push(RecordedAction::CreateContextD3d); id
    }
    pub fn dispose_context_d3d(&mut self, _ctx: u64) -> Success {
        self.actions.push(RecordedAction::DisposeContextD3d); Success::Success
    }
    pub fn process_events(&mut self, _wait: bool) -> bool {
        self.actions.push(RecordedAction::PeekMessage);
        self.actions.push(RecordedAction::TranslateMessage);
        self.actions.push(RecordedAction::DispatchMessage);
        self.drive_trackpad();
        true
    }
    /// Feed one window message through the dispatch table.
    pub fn wnd_proc(&mut self, window: u64, msg: u32, wparam: u64, lparam: i64) -> Option<Event> {
        let kind = wnd_proc_route(msg)?;
        let mut e = Event::new(kind, window);
        e.time_ms = self.message_time_ms;
        let (x, y) = xy_from_lparam(lparam);
        e.x = x; e.y = y;
        match kind {
            EventKind::ButtonDown | EventKind::ButtonUp => {
                e.button = button_from_message(msg, ((wparam >> 16) & 0xFFFF) as u16);
                self.set_button(e.button, kind == EventKind::ButtonDown);
            }
            EventKind::CursorMove => { self.cursor = (x, y); }
            EventKind::WheelVertical => {
                e.wheel_notches = self.process_wheel(true, wheel_delta_from_wparam(wparam));
                if e.wheel_notches == 0 { return None; }
            }
            EventKind::WheelHorizontal => {
                e.wheel_notches = self.process_wheel(false, wheel_delta_from_wparam(wparam));
                if e.wheel_notches == 0 { return None; }
            }
            EventKind::KeyDown | EventKind::KeyUp => {
                e.key = convert_key((wparam & 0xFFFF) as i16, 0,
                                    if lparam & (1 << 24) != 0 { 1 } else { 0 });
            }
            _ => {}
        }
        self.events.push(e.clone());
        Some(e)
    }
    fn set_button(&mut self, button: i32, down: bool) {
        match button {
            0 => self.buttons.left = down, 1 => self.buttons.middle = down,
            2 => self.buttons.right = down, 3 => self.buttons.button4 = down,
            4 => self.buttons.button5 = down, _ => {}
        }
    }
    pub fn process_wheel(&mut self, vertical: bool, delta: i32) -> i32 {
        let accum = if vertical { &mut self.wheel_delta_accum_vertical }
                    else { &mut self.wheel_delta_accum_horizontal };
        *accum += delta;
        let notches = *accum / WHEEL_DELTA;
        *accum -= notches * WHEEL_DELTA;
        notches
    }
    pub fn process_button_event(&mut self, window: u64, button: i32, down: bool) -> Event {
        self.set_button(button, down);
        let mut e = Event::new(
            if down { EventKind::ButtonDown } else { EventKind::ButtonUp }, window);
        e.button = button; e.x = self.cursor.0; e.y = self.cursor.1;
        self.events.push(e.clone()); e
    }
    pub fn process_cursor_event(&mut self, window: u64, x: i32, y: i32) -> Event {
        self.cursor = (x, y);
        let mut e = Event::new(EventKind::CursorMove, window);
        e.x = x; e.y = y; self.events.push(e.clone()); e
    }
    pub fn process_key_event(&mut self, window: u64, raw: &RawKeyboard) -> Event {
        let (key, down) = hard_key(raw);
        let mut e = Event::new(if down { EventKind::KeyDown } else { EventKind::KeyUp }, window);
        e.key = key; self.events.push(e.clone()); e
    }
    pub fn process_wintab_event(&mut self, window: u64, packet: TabletState) {
        self.tablet = packet;
        self.actions.push(RecordedAction::WintabPacket);
        let mut e = Event::new(EventKind::Tablet, window);
        e.x = packet.x; e.y = packet.y; e.pressure = packet.pressure;
        self.events.push(e);
    }
    pub fn process_pointer_event(&mut self, window: u64, x: i32, y: i32,
                                 pressure: f64, down: bool) {
        self.tablet = TabletState { proximity: true, x, y, pressure,
            ..self.tablet };
        let mut e = Event::new(
            if down { EventKind::ButtonDown } else { EventKind::CursorMove }, window);
        e.x = x; e.y = y; e.pressure = pressure;
        self.events.push(e);
    }
    pub fn process_ndof(&mut self, long_button: Option<u16>) -> bool {
        match long_button {
            Some(b) => {
                let mut e = Event::new(EventKind::NdofButton, 0);
                e.button = i32::from(translate_long_button_to_ndof_button(b));
                self.events.push(e); true
            }
            None => false,
        }
    }
    pub fn drive_trackpad(&mut self) { self.actions.push(RecordedAction::TrackpadDrive); }
    pub fn process_trackpad(&mut self, state: TrackpadState) {
        self.trackpad = state;
        if state.contacts > 0 {
            self.events.push(Event::new(EventKind::Trackpad, 0));
        }
    }
    pub fn get_cursor_position(&mut self) -> (i32, i32) {
        self.actions.push(RecordedAction::GetCursorPos); self.cursor
    }
    pub fn set_cursor_position(&mut self, x: i32, y: i32) -> Success {
        self.cursor = (x, y);
        self.actions.push(RecordedAction::SetCursorPos); Success::Success
    }
    pub fn get_pixel_at_cursor(&mut self) -> [f32; 3] {
        self.actions.push(RecordedAction::GetPixel); [0.0, 0.0, 0.0]
    }
    pub fn get_cursor_preferred_logical_size(&self) -> u32 { self.cursor_preferred_logical_size }
    pub fn get_window_under_cursor(&self, x: i32, y: i32) -> Option<u64> {
        if self.displays.iter().any(|d| x >= d.left && x < d.left + d.width as i32
            && y >= d.top && y < d.top + d.height as i32) {
            self.windows.last().copied()
        } else { None }
    }
    pub fn get_modifier_keys(&self) -> ModifierKeys { self.modifiers }
    pub fn get_buttons(&self) -> Buttons { self.buttons }
    pub fn get_capabilities(&self) -> u32 {
        // ALL minus primary-selection, hyper key, cursor generator, window path.
        const ALL: u32 = 0xFFFF;
        const NO_PRIMARY: u32 = 1 << 0;
        const NO_HYPER: u32 = 1 << 1;
        const NO_CURSOR_GEN: u32 = 1 << 2;
        const NO_WINDOW_PATH: u32 = 1 << 3;
        ALL & !(NO_PRIMARY | NO_HYPER | NO_CURSOR_GEN | NO_WINDOW_PATH)
    }
    pub fn get_clipboard(&mut self, _selection: bool) -> &str {
        self.actions.push(RecordedAction::GetClipboard); &self.clipboard
    }
    pub fn put_clipboard(&mut self, buffer: &str, _selection: bool) {
        self.clipboard = buffer.to_string();
        self.actions.push(RecordedAction::PutClipboard);
    }
    pub fn has_clipboard_image(&self) -> Success {
        if self.clipboard_image.is_some() { Success::Success } else { Success::Failure }
    }
    pub fn get_clipboard_image(&mut self) -> Option<(Vec<u32>, i32, i32)> {
        self.actions.push(RecordedAction::GetClipboardImage);
        self.clipboard_image.clone()
    }
    pub fn put_clipboard_image(&mut self, rgba: Vec<u32>, w: i32, h: i32) -> Success {
        if w <= 0 || h <= 0 || rgba.len() < (w * h) as usize { return Success::Failure; }
        self.clipboard_image = Some((rgba, w, h));
        self.actions.push(RecordedAction::PutClipboardImage); Success::Success
    }
    pub fn show_message_box(&mut self, _title: &str, _message: &str) -> Success {
        self.actions.push(RecordedAction::ShowMessageBox); Success::Success
    }
    pub fn push_drag_drop_event(&mut self, window: u64, x: i32, y: i32, text: String) -> Success {
        let mut e = Event::new(EventKind::DragDrop, window);
        e.x = x; e.y = y; e.text = text;
        self.events.push(e); Success::Success
    }
    pub fn set_tablet_api(&mut self, api: TabletApi) { self.tablet_api = api; }
    pub fn init_debug(&mut self, flags: u32) { self.debug_flags = flags; }
    pub fn set_console_window_state(&mut self, show: bool) -> bool {
        self.console_status = show;
        self.actions.push(if show { RecordedAction::ShowConsole }
                          else { RecordedAction::HideConsole });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ndof_and_raw_input() {
        assert_eq!(ndof_button_name(103), Some("save_v1"));
        assert_eq!(ndof_button_name(999), None);
        assert_eq!(raw_input_devices(true).len(), 2);
        assert_eq!(raw_input_devices(false).len(), 1);
    }
    #[test]
    fn key_conversion() {
        assert_eq!(convert_key(b'A' as i16, 0, 0), b'a' as i32);
        assert_eq!(convert_key(b'5' as i16, 0, 0), b'5' as i32);
        assert_eq!(convert_key(vk::ESCAPE, 0, 0), 27);
        assert_eq!(convert_key(vk::F1, 0, 0), 0x120);
        assert_eq!(convert_key(0xFF, 0, 0), -1);
        assert_eq!(process_special_key(0xFF, Some('"'), 0), -1);
        assert_eq!(process_special_key(vk::OEM_8, None, 0x040C), 0x12C);
        let raw = RawKeyboard { vkey: b'B' as u16, message: RawKeyboard::WM_KEYUP,
                                ..Default::default() };
        assert_eq!(hard_key(&raw), (b'b' as i32, false));
    }
    #[test]
    fn message_dispatch_and_wheel() {
        let mut s = SystemWin32::new();
        let win = s.create_window("t", WindowState::Normal);
        let lparam = (20i64 << 16) | 10;
        let e = s.wnd_proc(win, wm::LBUTTONDOWN, 0, lparam).unwrap();
        assert_eq!(e.kind, EventKind::ButtonDown);
        assert_eq!((e.x, e.y), (10, 20));
        assert!(s.buttons.left);
        // Two half-notch wheel messages -> one event.
        let half = (60u64) << 16;
        assert!(s.wnd_proc(win, wm::MOUSEWHEEL, half, 0).is_none());
        let e = s.wnd_proc(win, wm::MOUSEWHEEL, half, 0).unwrap();
        assert_eq!(e.wheel_notches, 1);
        assert_eq!(wheel_delta_from_wparam(0xFF88_0000), -120);
    }
    #[test]
    fn clipboard_and_console() {
        assert_eq!(clipboard_image_format(&[ClipboardImageFormat::Dib,
                                            ClipboardImageFormat::Png]),
                   Some(ClipboardImageFormat::Png));
        assert_eq!(bgra_to_rgba(0xFF112233), 0xFF332211);
        assert!(is_started_from_command_prompt(Some("cmd.exe")));
        assert!(!is_started_from_command_prompt(Some("explorer.exe")));
        let mut s = SystemWin32::new();
        assert_eq!(s.init(), Success::Success);
        s.put_clipboard("hi", false);
        assert_eq!(s.get_clipboard(false), "hi");
        assert!(s.set_console_window_state(false));
        assert!(!s.console_status);
    }
}
