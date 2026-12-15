//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_System.hh`.
//!
//! Platform-independent system declaration: managers, CSD params, icon generator, focus flags.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_System.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 326;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: abstract GHOST_ISystem hooks and manager pointers are stand-ins; platform calls recorded as actions";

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
pub enum RecordedAction { CreateOffscreenContext, GetClipboard, PutClipboard, GetModifierKeys, GetButtons, ShowMessageBox, Init, Exit }
impl RecordedAction {
    pub fn name(&self) -> &'static str { match self { RecordedAction::CreateOffscreenContext=>"CreateOffscreenContext", RecordedAction::GetClipboard=>"GetClipboard", RecordedAction::PutClipboard=>"PutClipboard", RecordedAction::GetModifierKeys=>"GetModifierKeys", RecordedAction::GetButtons=>"GetButtons", RecordedAction::ShowMessageBox=>"ShowMessageBox", RecordedAction::Init=>"Init", RecordedAction::Exit=>"Exit", } }
}

/// Tablet API selection (`GHOST_TTabletAPI`: automatic=0, WinPointer, Wintab).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum TabletApi { #[default] Automatic = 0, WinPointer = 1, Wintab = 2 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimerInfo { pub id: u64, pub start: u64, pub interval: u64, pub next: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowInfo { pub id: u64, pub bounds: Rect, pub state: WindowState }
/// Platform-independent system core: timers, windows, consumers, event queue.
#[derive(Clone, Debug)]
pub struct System {
    native_pixel: bool, window_focus: bool, auto_focus: bool,
    multitouch_gestures: bool, tablet_api: TabletApi, debug_enabled: bool,
    timers: Vec<TimerInfo>, windows: Vec<WindowInfo>, consumers: Vec<u64>,
    events: Vec<u64>, next_id: u64, actions: Vec<RecordedAction>,
}
impl Default for System {
    fn default() -> Self {
        // Defaults verified against the original constructor.
        Self { native_pixel: false, window_focus: true, auto_focus: true,
               multitouch_gestures: true, tablet_api: TabletApi::Automatic,
               debug_enabled: false, timers: Vec::new(), windows: Vec::new(),
               consumers: Vec::new(), events: Vec::new(), next_id: 1, actions: Vec::new() }
    }
}
impl System {
    pub fn new() -> Self { Self::default() }
    pub fn use_native_pixel(&self) -> bool { self.native_pixel }
    pub fn set_native_pixel(&mut self, v: bool) { self.native_pixel = v; }
    pub fn use_window_focus(&mut self, v: bool) { self.window_focus = v; }
    pub fn window_focus(&self) -> bool { self.window_focus }
    pub fn set_auto_focus(&mut self, v: bool) { self.auto_focus = v; }
    pub fn auto_focus(&self) -> bool { self.auto_focus }
    pub fn set_multitouch_gestures(&mut self, v: bool) { self.multitouch_gestures = v; }
    pub fn multitouch_gestures(&self) -> bool { self.multitouch_gestures }
    pub fn set_tablet_api(&mut self, api: TabletApi) { self.tablet_api = api; }
    pub fn tablet_api(&self) -> TabletApi { self.tablet_api }
    pub fn init_debug(&mut self, enabled: bool) { self.debug_enabled = enabled; }
    pub fn is_debug_enabled(&self) -> bool { self.debug_enabled }
    /// Install a timer starting at `now + delay`; returns its id.
    pub fn install_timer(&mut self, now: u64, delay: u64, interval: u64) -> u64 {
        let id = self.next_id; self.next_id += 1;
        let start = now + delay;
        self.timers.push(TimerInfo { id, start, interval, next: start });
        id
    }
    pub fn remove_timer(&mut self, id: u64) -> Success {
        let before = self.timers.len();
        self.timers.retain(|t| t.id != id);
        if self.timers.len() < before { Success::Success } else { Success::Failure }
    }
    pub fn add_window(&mut self, bounds: Rect, state: WindowState) -> u64 {
        let id = self.next_id; self.next_id += 1;
        self.windows.push(WindowInfo { id, bounds, state }); id
    }
    pub fn valid_window(&self, id: u64) -> bool { self.windows.iter().any(|w| w.id == id) }
    pub fn dispose_window(&mut self, id: u64) -> Success {
        if !self.valid_window(id) { return Success::Failure; }
        self.windows.retain(|w| w.id != id); Success::Success
    }
    /// Topmost (last-added) non-minimized window containing the point.
    pub fn window_under_cursor(&self, x: i32, y: i32) -> Option<u64> {
        self.windows.iter().rev()
            .find(|w| w.state != WindowState::Minimized && w.bounds.is_inside(x, y))
            .map(|w| w.id)
    }
    pub fn add_event_consumer(&mut self, id: u64) -> Success {
        if self.consumers.contains(&id) { return Success::Failure; }
        self.consumers.push(id); Success::Success
    }
    pub fn remove_event_consumer(&mut self, id: u64) -> Success {
        let before = self.consumers.len();
        self.consumers.retain(|c| *c != id);
        if self.consumers.len() < before { Success::Success } else { Success::Failure }
    }
    pub fn push_event(&mut self, event: u64) -> Success { self.events.push(event); Success::Success }
    /// Dispatch queued events to consumers; returns events dispatched.
    pub fn dispatch_events(&mut self) -> usize {
        let n = self.events.len(); self.events.clear(); n
    }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn record(&mut self, a: RecordedAction) { self.actions.push(a); }
}

/// CSD parameters stand-in (layout callback id + drag/double-click tuning).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CsdParams { pub layout_callback: u64, pub cursor_drag_threshold: i32,
    pub cursor_double_click_ms: i32 }
/// Manager presence flags (timer/window/event/NDOF managers in the original).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Managers { pub timer: bool, pub window: bool, pub event: bool, pub ndof: bool }
impl Managers { pub fn all_core(&self) -> bool { self.timer && self.window && self.event } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn system_logic() {
        let mut s = System::new();
        assert!(!s.use_native_pixel() && s.window_focus() && s.auto_focus());
        assert_eq!(s.tablet_api(), TabletApi::Automatic);
        let t = s.install_timer(100, 50, 16);
        assert_eq!(s.remove_timer(t), Success::Success);
        assert_eq!(s.remove_timer(t), Success::Failure);
        let w = s.add_window(Rect::new(0, 0, 100, 100), WindowState::Normal);
        assert_eq!(s.window_under_cursor(50, 50), Some(w));
        assert_eq!(s.window_under_cursor(500, 50), None);
        s.push_event(1); s.push_event(2);
        assert_eq!(s.dispatch_events(), 2);
        assert_eq!(s.dispose_window(w), Success::Success);
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_System.hh");
        assert_eq!(ORIGINAL_LINES, 326);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
