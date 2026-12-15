//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemWin32.hh`.
//! Win32 system declaration. HWND/HKL/RAWINPUT etc. are stand-ins; Win32 calls
//! are recorded as actions, never executed.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemWin32.hh";
pub const ORIGINAL_LINES: u32 = 513;
pub const STATUS: &str = "written-partial: HWND/HKL/RAWINPUT/Wintab/NDOF handles are stand-ins; Win32 calls recorded as actions";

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum ConsoleWindowState { #[default] Show = 0, Hide = 1 }

macro_rules! handle {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub struct $name(pub u64);
        impl $name { pub fn is_null(self) -> bool { self.0 == 0 } }
    };
}
handle!(Hwnd); handle!(Hkl); handle!(Hdc); handle!(Hinstance);

/// `MINMAXINFO` stand-in (POINT fields flattened).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MinMaxInfo {
    pub max_size: (i32, i32), pub max_position: (i32, i32),
    pub min_track_size: (i32, i32), pub max_track_size: (i32, i32),
}
impl Default for MinMaxInfo {
    fn default() -> Self {
        Self { max_size: (0, 0), max_position: (0, 0),
               min_track_size: (1, 1), max_track_size: (i32::MAX, i32::MAX) }
    }
}

/// Raw-input keyboard payload stand-in (`RAWINPUT` keyboard branch).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RawKeyboard {
    pub make_code: u16, pub flags: u16, pub vkey: u16,
    pub message: u32, pub extra_information: u32,
}
impl RawKeyboard {
    pub const RI_KEY_BREAK: u16 = 0x01;
    pub const RI_KEY_E0: u16 = 0x02;
    pub const RI_KEY_E1: u16 = 0x04;
    pub fn key_down(&self) -> bool { self.flags & Self::RI_KEY_BREAK == 0 }
    pub fn extended(&self) -> bool { self.flags & (Self::RI_KEY_E0 | Self::RI_KEY_E1) != 0 }
}

/// Raw-input HID payload stand-in (NDOF devices).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawHid {
    pub device: u64, pub vendor_id: u16, pub product_id: u16,
    pub report: Vec<u8>,
}

/// Event stand-ins mirroring the forward-declared GHOST event classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    ButtonDown, ButtonUp, CursorMove, KeyDown, KeyUp, Wheel,
    WindowActivate, WindowDeactivate, WindowClose, WindowSize,
    DragDrop, Ime, Trackpad, Ndof,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub kind: EventKind, pub window: u64, pub time_ms: u64,
    pub x: i32, pub y: i32, pub button: i32, pub key: i32,
    pub wheel_delta: i32, pub text: String,
}
impl Event {
    pub fn new(kind: EventKind, window: u64) -> Self {
        Self { kind, window, time_ms: 0, x: 0, y: 0, button: 0, key: 0,
               wheel_delta: 0, text: String::new() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedAction {
    QueryPerformanceFrequency, RegisterRawInput, CreateWindow,
    CreateOffscreenContext, DisposeContext, CreateContextD3d, DisposeContextD3d,
    PumpMessages, GetCursorPos, SetCursorPos, GetPixelAtCursor,
    GetKeyboardLayout, VkKeyScan, PutClipboard, PutClipboardImage,
    ShowMessageBox, SetConsoleWindowState, Init, Exit,
    ProcessWintab, ProcessTrackpad, DriveTrackpad,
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

pub mod capability {
    pub const CLIPBOARD_IMAGE: u32 = 1 << 0;
    pub const TABLET: u32 = 1 << 1;
    pub const IME: u32 = 1 << 2;
    pub const NDOF: u32 = 1 << 3;
    pub const TRACKPAD: u32 = 1 << 4;
    pub const MESSAGE_BOX: u32 = 1 << 5;
    pub const WINDOW_UNDER_CURSOR: u32 = 1 << 6;
}

/// One display (monitor) rectangle in virtual-screen coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DisplayRect { pub left: i32, pub top: i32, pub width: u32, pub height: u32, pub primary: bool }

/// `GHOST_SystemWin32` declaration-level state, incl. the inline
/// `handleKeyboardChange` bookkeeping fields.
#[derive(Clone, Debug)]
pub struct SystemWin32 {
    pub has_performance_counter: bool,
    pub freq: i64,
    pub has_alt_gr: bool,
    pub lang_id: u16,
    pub keylayout: Hkl,
    pub console_status: bool,
    pub wheel_delta_accum_vertical: i32,
    pub wheel_delta_accum_horizontal: i32,
    pub displays: Vec<DisplayRect>,
    pub cursor: (i32, i32),
    pub cursor_preferred_logical_size: u32,
    pub modifiers: ModifierKeys,
    pub buttons: Buttons,
    pub clipboard: String,
    pub clipboard_image: Option<(Vec<u32>, i32, i32)>,
    pub tablet_api: TabletApi,
    pub debug_flags: u32,
    pub windows: Vec<(u64, Hwnd)>,
    pub next_window_id: u64,
    pub next_context_id: u64,
    pub events: Vec<Event>,
    pub actions: Vec<RecordedAction>,
    /// VkKeyScan results for chars 32..256, fed by the caller (stand-in).
    pub vk_scan_table: Vec<i16>,
}
impl Default for SystemWin32 { fn default() -> Self { Self::new() } }
impl SystemWin32 {
    pub fn new() -> Self {
        Self { has_performance_counter: false, freq: 0, has_alt_gr: false,
            lang_id: 0, keylayout: Hkl::default(), console_status: true,
            wheel_delta_accum_vertical: 0, wheel_delta_accum_horizontal: 0,
            displays: vec![DisplayRect { left: 0, top: 0, width: 1920, height: 1080, primary: true }],
            cursor: (0, 0), cursor_preferred_logical_size: 32,
            modifiers: ModifierKeys::default(), buttons: Buttons::default(),
            clipboard: String::new(), clipboard_image: None,
            tablet_api: TabletApi::Wintab, debug_flags: 0,
            windows: Vec::new(), next_window_id: 1, next_context_id: 1,
            events: Vec::new(), actions: Vec::new(), vk_scan_table: Vec::new() }
    }
    pub fn performance_counter_to_millis(&self, perf_ticks: i64) -> u64 {
        if !self.has_performance_counter || self.freq <= 0 { return 0; }
        ((perf_ticks as i128 * 1000) / self.freq as i128).max(0) as u64
    }
    pub fn get_num_displays(&self) -> u8 { self.displays.len().min(255) as u8 }
    pub fn main_display_dimensions(&self) -> (u32, u32) {
        match self.displays.iter().find(|d| d.primary).or_else(|| self.displays.first()) {
            Some(d) => (d.width, d.height), None => (0, 0),
        }
    }
    pub fn all_display_dimensions(&self) -> (u32, u32) {
        let (mut l, mut t, mut r, mut b) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for d in &self.displays {
            l = l.min(d.left); t = t.min(d.top);
            r = r.max(d.left + d.width as i32); b = b.max(d.top + d.height as i32);
        }
        if self.displays.is_empty() { (0, 0) } else { ((r - l) as u32, (b - t) as u32) }
    }
    pub fn create_window(&mut self, _title: &str, _state: WindowState) -> u64 {
        let id = self.next_window_id; self.next_window_id += 1;
        self.windows.push((id, Hwnd(id)));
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
    pub fn get_window_under_cursor(&self, x: i32, y: i32) -> Option<u64> {
        // Stand-in: last created window wins when cursor is on a display.
        if self.displays.iter().any(|d| x >= d.left && x < d.left + d.width as i32
            && y >= d.top && y < d.top + d.height as i32) {
            self.windows.last().map(|w| w.0)
        } else { None }
    }
    pub fn process_events(&mut self, _wait: bool) -> bool {
        self.actions.push(RecordedAction::PumpMessages); true
    }
    pub fn get_cursor_position(&mut self) -> (i32, i32) {
        self.actions.push(RecordedAction::GetCursorPos); self.cursor
    }
    pub fn set_cursor_position(&mut self, x: i32, y: i32) -> Success {
        self.cursor = (x, y); self.actions.push(RecordedAction::SetCursorPos); Success::Success
    }
    pub fn get_pixel_at_cursor(&mut self) -> [f32; 3] {
        self.actions.push(RecordedAction::GetPixelAtCursor); [0.0, 0.0, 0.0]
    }
    pub fn get_cursor_preferred_logical_size(&self) -> u32 { self.cursor_preferred_logical_size }
    pub fn get_modifier_keys(&self) -> ModifierKeys { self.modifiers }
    pub fn get_buttons(&self) -> Buttons { self.buttons }
    pub fn get_capabilities(&self) -> u32 {
        capability::CLIPBOARD_IMAGE | capability::TABLET | capability::IME
            | capability::NDOF | capability::TRACKPAD | capability::MESSAGE_BOX
            | capability::WINDOW_UNDER_CURSOR
    }
    pub fn get_clipboard(&self, _selection: bool) -> &str { &self.clipboard }
    pub fn put_clipboard(&mut self, buffer: &str, _selection: bool) {
        self.clipboard = buffer.to_string();
        self.actions.push(RecordedAction::PutClipboard);
    }
    pub fn has_clipboard_image(&self) -> Success {
        if self.clipboard_image.is_some() { Success::Success } else { Success::Failure }
    }
    pub fn get_clipboard_image(&self) -> Option<(Vec<u32>, i32, i32)> { self.clipboard_image.clone() }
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
    pub fn init_debug(&mut self, debug_flags: u32) { self.debug_flags = debug_flags; }
    pub fn init(&mut self) -> Success {
        self.actions.push(RecordedAction::QueryPerformanceFrequency);
        self.actions.push(RecordedAction::RegisterRawInput);
        self.actions.push(RecordedAction::Init);
        self.handle_keyboard_change();
        Success::Success
    }
    pub fn exit(&mut self) -> Success {
        self.windows.clear(); self.actions.push(RecordedAction::Exit); Success::Success
    }
    pub fn set_console_window_state(&mut self, action: ConsoleWindowState) -> bool {
        self.console_status = action == ConsoleWindowState::Show;
        self.actions.push(RecordedAction::SetConsoleWindowState); true
    }
    /// Inline `handleKeyboardChange`: refresh layout, lang id, AltGr probe.
    /// The VkKeyScanEx loop reads `vk_scan_table` (chars 32..256) as stand-in.
    pub fn handle_keyboard_change(&mut self) {
        self.actions.push(RecordedAction::GetKeyboardLayout);
        self.lang_id = (self.keylayout.0 & 0xFFFF) as u16;
        self.has_alt_gr = false;
        for (i, &s) in self.vk_scan_table.iter().enumerate() {
            if !(32..256).contains(&(i + 32)) { continue; }
            self.actions.push(RecordedAction::VkKeyScan);
            if s != -1 && (s & 0x600) == 0x600 { self.has_alt_gr = true; break; }
        }
    }
    /// Wheel accumulation: emit whole notches (120 units each), keep remainder.
    pub fn accumulate_wheel(&mut self, vertical: bool, delta: i32) -> i32 {
        let accum = if vertical { &mut self.wheel_delta_accum_vertical }
                    else { &mut self.wheel_delta_accum_horizontal };
        *accum += delta;
        let notches = *accum / 120;
        *accum -= notches * 120;
        notches
    }
    pub fn process_min_max_info(info: &mut MinMaxInfo) {
        // Original clamps maximised size to the work area; stand-in keeps
        // track sizes sane and ordered.
        info.min_track_size.0 = info.min_track_size.0.max(1);
        info.min_track_size.1 = info.min_track_size.1.max(1);
        info.max_track_size.0 = info.max_track_size.0.max(info.min_track_size.0);
        info.max_track_size.1 = info.max_track_size.1.max(info.min_track_size.1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn perf_and_displays() {
        let mut s = SystemWin32::new();
        s.has_performance_counter = true; s.freq = 10_000_000;
        assert_eq!(s.performance_counter_to_millis(10_000_000), 1000);
        s.displays.push(DisplayRect { left: 1920, top: 0, width: 1280, height: 1024, primary: false });
        assert_eq!(s.get_num_displays(), 2);
        assert_eq!(s.main_display_dimensions(), (1920, 1080));
        assert_eq!(s.all_display_dimensions(), (3200, 1080));
    }
    #[test]
    fn alt_gr_probe_and_wheel() {
        let mut s = SystemWin32::new();
        s.keylayout = Hkl(0x0409);
        s.vk_scan_table = vec![0; 224];
        s.vk_scan_table[10] = 0x600;
        s.handle_keyboard_change();
        assert!(s.has_alt_gr);
        assert_eq!(s.lang_id, 0x0409);
        assert_eq!(s.accumulate_wheel(true, 60), 0);
        assert_eq!(s.accumulate_wheel(true, 60), 1);
        assert_eq!(s.wheel_delta_accum_vertical, 0);
    }
    #[test]
    fn raw_keyboard_flags() {
        let raw = RawKeyboard { flags: RawKeyboard::RI_KEY_E0, ..Default::default() };
        assert!(raw.key_down() && raw.extended());
    }
}
