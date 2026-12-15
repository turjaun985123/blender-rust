//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_WindowWin32.cc`.
//!
//! Win32 window implementation: geometry, state, cursor capture, tablet, DPI and progress.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_WindowWin32.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1365;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Win32 HWND creation, WndProc, Wintab/pointer, theme/DPI/HDR and IME calls recorded as actions, not executed";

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
pub enum RecordedAction { CreateWindow, DestroyWindow, SetWindowText, AdjustWindowRect, SetWindowPos, ShowWindow, SetCursor, CaptureMouse, ReleaseCapture, LoadWintab, CloseWintab, ThemeRefresh, UpdateDpi, SetProgressBar, EndProgressBar, BeginIme, EndIme, RegisterAppUserModel, UpdateHdrInfo, NewDrawingContext }
impl RecordedAction {
    pub fn name(&self) -> &'static str { match self { RecordedAction::CreateWindow=>"CreateWindow", RecordedAction::DestroyWindow=>"DestroyWindow", RecordedAction::SetWindowText=>"SetWindowText", RecordedAction::AdjustWindowRect=>"AdjustWindowRect", RecordedAction::SetWindowPos=>"SetWindowPos", RecordedAction::ShowWindow=>"ShowWindow", RecordedAction::SetCursor=>"SetCursor", RecordedAction::CaptureMouse=>"CaptureMouse", RecordedAction::ReleaseCapture=>"ReleaseCapture", RecordedAction::LoadWintab=>"LoadWintab", RecordedAction::CloseWintab=>"CloseWintab", RecordedAction::ThemeRefresh=>"ThemeRefresh", RecordedAction::UpdateDpi=>"UpdateDpi", RecordedAction::SetProgressBar=>"SetProgressBar", RecordedAction::EndProgressBar=>"EndProgressBar", RecordedAction::BeginIme=>"BeginIme", RecordedAction::EndIme=>"EndIme", RecordedAction::RegisterAppUserModel=>"RegisterAppUserModel", RecordedAction::UpdateHdrInfo=>"UpdateHdrInfo", RecordedAction::NewDrawingContext=>"NewDrawingContext", } }
}

/// Converted `WindowWin32`: window state plus the recorded platform-action plan.
#[derive(Clone, Debug)]
pub struct WindowWin32 {
    title: String, bounds: Rect, state: WindowState, valid: bool,
    is_dialog: bool, cursor_visible: bool, dpi_hint: u16,
    actions: Vec<RecordedAction>,
    mouse_captured: bool, tablet_api: TabletApi, pen: PointerPenInfo, progress: Option<f32>, dialog: bool,
}
impl WindowWin32 {
    pub fn new(title: impl Into<String>, left: i32, top: i32, width: u32, height: u32,
               state: WindowState, is_dialog: bool) -> Self {
        Self { title: title.into(), bounds: Rect::new(left, top, width, height), state,
               valid: width > 0 && height > 0, is_dialog, cursor_visible: true,
               dpi_hint: 96, actions: Vec::new(),
               mouse_captured: false, tablet_api: TabletApi::Automatic, pen: PointerPenInfo::default(), progress: None, dialog: false, }
    }
    pub fn get_valid(&self) -> bool { self.valid }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into(); self.actions.push(RecordedAction::CreateWindow);
    }
    pub fn get_state(&self) -> WindowState { self.state }
    pub fn set_state(&mut self, state: WindowState) -> Success {
        if !self.valid { return Success::Failure; }
        self.state = state; Success::Success
    }
    pub fn is_dialog(&self) -> bool { self.is_dialog }
    pub fn window_bounds(&self) -> Rect { self.bounds }
    pub fn client_bounds(&self) -> Rect { self.bounds }
    pub fn set_client_width(&mut self, width: u32) -> Success { self.set_client_size(width, self.bounds.height().max(0) as u32) }
    pub fn set_client_height(&mut self, height: u32) -> Success { self.set_client_size(self.bounds.width().max(0) as u32, height) }
    pub fn set_client_size(&mut self, width: u32, height: u32) -> Success {
        if width == 0 || height == 0 { return Success::Failure; }
        self.bounds.right = self.bounds.left + width as i32;
        self.bounds.bottom = self.bounds.top + height as i32;
        Success::Success
    }
    pub fn screen_to_client(&self, x: i32, y: i32) -> (i32, i32) { self.bounds.screen_to_client(x, y) }
    pub fn client_to_screen(&self, x: i32, y: i32) -> (i32, i32) { self.bounds.client_to_screen(x, y) }
    pub fn set_cursor_visibility(&mut self, visible: bool) -> Success {
        self.cursor_visible = visible; Success::Success
    }
    pub fn cursor_visible(&self) -> bool { self.cursor_visible }
    pub fn dpi_hint(&self) -> u16 { self.dpi_hint }
    pub fn set_dpi_hint(&mut self, dpi: u16) { if dpi > 0 { self.dpi_hint = dpi; } }
    /// DPI scale relative to the 96-DPI baseline.
    pub fn dpi_scale(&self) -> f32 { self.dpi_hint as f32 / 96.0 }
    pub fn invalidate(&mut self) -> Success {
        if self.valid { Success::Success } else { Success::Failure }
    }
    pub fn record(&mut self, action: RecordedAction) { self.actions.push(action); }
    pub fn recorded_actions(&self) -> &[RecordedAction] { &self.actions }
    pub fn drain_actions(&mut self) -> Vec<RecordedAction> { std::mem::take(&mut self.actions) }

    pub fn update_mouse_capture(&mut self, capture: bool) {
        self.mouse_captured = capture;
        self.record(if capture { RecordedAction::CaptureMouse }
                    else { RecordedAction::ReleaseCapture });
    }
    pub fn lost_mouse_capture(&mut self) { self.mouse_captured = false; }
    pub fn mouse_captured(&self) -> bool { self.mouse_captured }
    pub fn using_tablet_api(&self, api: TabletApi) -> bool { self.tablet_api == api }
    pub fn set_tablet_api(&mut self, api: TabletApi) { self.tablet_api = api; }
    pub fn reset_pointer_pen_info(&mut self) { self.pen = PointerPenInfo::default(); }
    pub fn pointer_pen_info(&self) -> PointerPenInfo { self.pen }
    pub fn set_progress_bar(&mut self, progress: f32) -> Success {
        self.progress = Some(progress.clamp(0.0, 1.0));
        self.record(RecordedAction::SetProgressBar); Success::Success
    }
    pub fn end_progress_bar(&mut self) -> Success {
        self.progress = None; self.record(RecordedAction::EndProgressBar); Success::Success
    }
    pub fn progress(&self) -> Option<f32> { self.progress }
    pub fn has_cursor_shape(&self, _shape: u32) -> Success { Success::Success }
    pub fn apply_window_decoration_style(&mut self) -> Success { Success::Success }

}

/// Optimus enablement export value in the original (`NvOptimusEnablement`).
pub const NV_OPTIMUS_ENABLEMENT: u32 = 0x0000_0001;
/// Tablet API selection (`GHOST_TTabletAPI`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum TabletApi { #[default] Automatic = 0, WinPointer = 1, Wintab = 2 }
/// Pointer-pen info stand-in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerPenInfo { pub pressure: u32, pub rotation: u32, pub tilt_x: i32, pub tilt_y: i32 }
/// Adjust a client rect by non-client frame insets (caption/borders).
pub fn adjust_window_rect(client: Rect, frame: (i32, i32, i32, i32)) -> Rect {
    Rect { left: client.left - frame.0, top: client.top - frame.1,
           right: client.right + frame.2, bottom: client.bottom + frame.3 }
}
pub fn dpi_scale(dpi: u32) -> f32 { if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 } }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_logic() {
        let mut w = WindowWin32::new("Blender", 10, 20, 800, 600, WindowState::Normal, false);
        assert!(w.get_valid()); assert_eq!(w.client_bounds().width(), 800);
        assert_eq!(w.screen_to_client(15, 25), (5, 5));
        assert_eq!(w.client_to_screen(5, 5), (15, 25));
        assert_eq!(w.set_client_size(0, 10), Success::Failure);
        assert_eq!(w.set_client_size(1024, 768), Success::Success);
        assert_eq!(w.set_state(WindowState::Maximized), Success::Success);
        w.record(RecordedAction::SetWindowText);
        assert!(!w.drain_actions()[0].name().is_empty());
        assert_eq!(WindowState::FullScreen as i32, 3);
        assert_eq!(NV_OPTIMUS_ENABLEMENT, 1);
        assert_eq!(dpi_scale(192), 2.0);
        assert_eq!(adjust_window_rect(Rect::new(10, 10, 100, 100), (8, 30, 8, 8)).width(), 116);
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_WindowWin32.cc");
        assert_eq!(ORIGINAL_LINES, 1365);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
