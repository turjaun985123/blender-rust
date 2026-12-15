//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_SystemX11.hh`.
//!
//! X11 system declaration: display, atoms, clipboard, tablet and error-handler state.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_SystemX11.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 394;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: X11 Display/Atom/XIM/XInput handles are stand-ins; Xlib calls recorded as actions";

/// Mirrors `GHOST_TSuccess` (`GHOST_kFailure = 0`, `GHOST_kSuccess = 1`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Success { #[default] Failure = 0, Success = 1 }
impl Success { pub fn is_success(self) -> bool { self == Success::Success } }
/// Mirrors `GHOST_TWindowState` values 0..=3.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum WindowState { #[default] Normal = 0, Maximized = 1, Minimized = 2, FullScreen = 3 }
/// Axis-aligned bounds stand-in for `GHOST_Rect` (left/top/right/bottom).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }
impl Rect {
    pub fn new(left: i32, top: i32, width: u32, height: u32) -> Self {
        Self { left, top, right: left + width as i32, bottom: top + height as i32 }
    }
    pub fn width(&self) -> i32 { self.right - self.left }
    pub fn height(&self) -> i32 { self.bottom - self.top }
    pub fn is_inside(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
    pub fn screen_to_client(&self, x: i32, y: i32) -> (i32, i32) { (x - self.left, y - self.top) }
    pub fn client_to_screen(&self, x: i32, y: i32) -> (i32, i32) { (x + self.left, y + self.top) }
}

/// A platform/runtime operation recorded instead of executed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedAction { OpenDisplay, CloseDisplay, InternAtoms, CreateWindow, ProcessEvents, WarpPointer, QueryPointer, GetClipboard, PutClipboard, OpenInputMethod, RefreshXInputDevices, ShowMessageBox, GenerateExposeEvents }
impl RecordedAction {
    pub fn name(&self) -> &'static str { match self { RecordedAction::OpenDisplay=>"OpenDisplay", RecordedAction::CloseDisplay=>"CloseDisplay", RecordedAction::InternAtoms=>"InternAtoms", RecordedAction::CreateWindow=>"CreateWindow", RecordedAction::ProcessEvents=>"ProcessEvents", RecordedAction::WarpPointer=>"WarpPointer", RecordedAction::QueryPointer=>"QueryPointer", RecordedAction::GetClipboard=>"GetClipboard", RecordedAction::PutClipboard=>"PutClipboard", RecordedAction::OpenInputMethod=>"OpenInputMethod", RecordedAction::RefreshXInputDevices=>"RefreshXInputDevices", RecordedAction::ShowMessageBox=>"ShowMessageBox", RecordedAction::GenerateExposeEvents=>"GenerateExposeEvents", } }
}

/// Resource name/class used for the X11 input-method connection.
pub const X11_RES_NAME: &str = "Blender";
pub const X11_RES_CLASS: &str = "Blender";
/// Atom stand-ins interned at init (names mirror the original struct fields).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct X11Atoms { pub wm_state: u64, pub wm_change_state: u64, pub wm_delete_window: u64,
    pub net_wm_state: u64, pub net_wm_state_fullscreen: u64, pub clipboard: u64, pub targets: u64 }
/// XInput tablet stand-in (`GHOST_TabletX11`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TabletX11 { pub device_id: u64, pub motion_event: i32, pub prox_in_event: i32,
    pub prox_out_event: i32, pub press_event: i32, pub pressure_levels: i32,
    pub xtilt_levels: i32, pub ytilt_levels: i32 }
/// Saved X error handlers (override/restore macros in the original).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ErrorHandlers { pub handler: u64, pub handler_io: u64, pub installed: bool }
impl ErrorHandlers {
    pub fn override_handlers(&mut self) { self.installed = true; }
    pub fn restore(&mut self) { self.installed = false; }
}
#[derive(Clone, Debug, Default)]
pub struct SystemX11 {
    display: u64, atoms: X11Atoms, tablets: Vec<TabletX11>, handlers: ErrorHandlers,
    dirty_windows: Vec<u64>, num_displays: u8, main_display: (u32, u32),
    cursor: (i32, i32), clipboard: String, selection: String, actions: Vec<RecordedAction>,
}
impl SystemX11 {
    pub fn new() -> Self { Self { num_displays: 1, main_display: (1920, 1080), ..Self::default() } }
    pub fn init(&mut self) -> Success {
        self.display = 1; self.handlers.override_handlers();
        self.actions.push(RecordedAction::OpenDisplay); Success::Success
    }
    pub fn get_num_displays(&self) -> u8 { self.num_displays }
    pub fn main_display_dimensions(&self) -> (u32, u32) { self.main_display }
    pub fn all_display_dimensions(&self) -> (u32, u32) {
        (self.main_display.0 * u32::from(self.num_displays.max(1)), self.main_display.1)
    }
    pub fn add_dirty_window(&mut self, window: u64) {
        if !self.dirty_windows.contains(&window) { self.dirty_windows.push(window); }
    }
    pub fn take_dirty_windows(&mut self) -> Vec<u64> { std::mem::take(&mut self.dirty_windows) }
    /// Convert a wrapping 32-bit X timestamp to monotonic milliseconds.
    pub fn ms_from_input_time(&self, timestamp: u32, now_ms: u64) -> u64 {
        let base = now_ms & !0xffff_ffffu64;
        let candidate = base | u64::from(timestamp);
        if candidate > now_ms + 0x8000_0000 { candidate.saturating_sub(0x1_0000_0000) } else { candidate }
    }
    pub fn get_cursor_position(&self) -> (i32, i32) { self.cursor }
    pub fn set_cursor_position(&mut self, x: i32, y: i32) -> Success {
        self.cursor = (x, y); self.actions.push(RecordedAction::WarpPointer); Success::Success
    }
    pub fn put_clipboard(&mut self, buffer: &str, selection: bool) {
        if selection { self.selection = buffer.into(); } else { self.clipboard = buffer.into(); }
        self.actions.push(RecordedAction::PutClipboard);
    }
    pub fn get_clipboard(&self, selection: bool) -> &str {
        if selection { &self.selection } else { &self.clipboard }
    }
    pub fn refresh_xinput_devices(&mut self, tablets: Vec<TabletX11>) {
        self.tablets = tablets; self.actions.push(RecordedAction::RefreshXInputDevices);
    }
    pub fn tablets(&self) -> &[TabletX11] { &self.tablets }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn x11_logic() {
        let mut s = SystemX11::new();
        assert_eq!(s.init(), Success::Success);
        assert_eq!(s.all_display_dimensions(), (1920, 1080));
        s.add_dirty_window(7); s.add_dirty_window(7);
        assert_eq!(s.take_dirty_windows(), vec![7]);
        s.put_clipboard("hi", true); assert_eq!(s.get_clipboard(true), "hi");
        assert_eq!(s.ms_from_input_time(5, 0x1_0000_0010), 0x1_0000_0005);
        assert_eq!(X11_RES_NAME, "Blender");
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_SystemX11.hh");
        assert_eq!(ORIGINAL_LINES, 394);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
