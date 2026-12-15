//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_WindowSDL.cc`.
//!
//! SDL window implementation: creation flags, state mapping, cursor shapes and DPI.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_WindowSDL.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 692;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: SDL window/cursor creation, fullscreen and mouse-mode calls recorded as actions, not executed";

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
pub enum RecordedAction { CreateSdlWindow, DestroySdlWindow, SetWindowTitle, SetWindowSize, SetWindowFullscreen, ShowCursor, HideCursor, CreateCustomCursor, FreeCustomCursor, WarpMouse, SetRelativeMouseMode, NewDrawingContext, Invalidate }
impl RecordedAction {
    pub fn name(&self) -> &'static str { match self { RecordedAction::CreateSdlWindow=>"CreateSdlWindow", RecordedAction::DestroySdlWindow=>"DestroySdlWindow", RecordedAction::SetWindowTitle=>"SetWindowTitle", RecordedAction::SetWindowSize=>"SetWindowSize", RecordedAction::SetWindowFullscreen=>"SetWindowFullscreen", RecordedAction::ShowCursor=>"ShowCursor", RecordedAction::HideCursor=>"HideCursor", RecordedAction::CreateCustomCursor=>"CreateCustomCursor", RecordedAction::FreeCustomCursor=>"FreeCustomCursor", RecordedAction::WarpMouse=>"WarpMouse", RecordedAction::SetRelativeMouseMode=>"SetRelativeMouseMode", RecordedAction::NewDrawingContext=>"NewDrawingContext", RecordedAction::Invalidate=>"Invalidate", } }
}

/// Converted `WindowSdl`: window state plus the recorded platform-action plan.
#[derive(Clone, Debug)]
pub struct WindowSdl {
    title: String, bounds: Rect, state: WindowState, valid: bool,
    is_dialog: bool, cursor_visible: bool, dpi_hint: u16,
    actions: Vec<RecordedAction>,
    invalid_window: bool, exclusive: bool,
}
impl WindowSdl {
    pub fn new(title: impl Into<String>, left: i32, top: i32, width: u32, height: u32,
               state: WindowState, is_dialog: bool) -> Self {
        Self { title: title.into(), bounds: Rect::new(left, top, width, height), state,
               valid: width > 0 && height > 0, is_dialog, cursor_visible: true,
               dpi_hint: 96, actions: Vec::new(),
               invalid_window: false, exclusive: false, }
    }
    pub fn get_valid(&self) -> bool { self.valid }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into(); self.actions.push(RecordedAction::CreateSdlWindow);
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

    pub fn validate(&mut self) { self.invalid_window = false; }
    pub fn mark_invalid(&mut self) { self.invalid_window = true; }
    pub fn has_cursor_shape(&self, _shape: u32) -> Success { Success::Success }
    pub fn set_cursor_grab(&mut self, grab: bool) -> Success {
        self.record(if grab { RecordedAction::SetRelativeMouseMode }
                    else { RecordedAction::WarpMouse });
        Success::Success
    }

}

/// SDL window-flag bits modelled for state mapping.
pub mod sdl_flags {
    pub const FULLSCREEN: u32 = 0x0000_0001;
    pub const OPENGL: u32 = 0x0000_0002;
    pub const HIDDEN: u32 = 0x0000_0008;
    pub const RESIZABLE: u32 = 0x0000_0020;
    pub const MINIMIZED: u32 = 0x0000_0040;
    pub const MAXIMIZED: u32 = 0x0000_0080;
    pub const VULKAN: u32 = 0x1000_0000;
    pub const METAL: u32 = 0x2000_0000;
}
pub fn state_from_sdl_flags(flags: u32) -> WindowState {
    if flags & sdl_flags::FULLSCREEN != 0 { WindowState::FullScreen }
    else if flags & sdl_flags::MAXIMIZED != 0 { WindowState::Maximized }
    else if flags & sdl_flags::MINIMIZED != 0 { WindowState::Minimized }
    else { WindowState::Normal }
}
/// Default-cursor bitmap colours used by the SDL custom-cursor fallback.
pub const CURSOR_BLACK: [u8; 3] = [0, 0, 0];
pub const CURSOR_WHITE: [u8; 3] = [255, 255, 255];
pub const CURSOR_TRANSPARENT: [u8; 3] = [0, 0, 0];

pub fn creation_flags(state: WindowState, exclusive: bool, dialog: bool) -> u32 {
    let mut flags = sdl_flags::RESIZABLE;
    match state {
        WindowState::FullScreen => flags |= sdl_flags::FULLSCREEN,
        WindowState::Maximized => flags |= sdl_flags::MAXIMIZED,
        WindowState::Minimized => flags |= sdl_flags::MINIMIZED,
        WindowState::Normal => {}
    }
    if exclusive || dialog { flags &= !sdl_flags::RESIZABLE; }
    flags
}
/// DPI hint from display DPI, defaulting to 96 when unknown.
pub fn dpi_hint_from_display(dpi: Option<f32>) -> u16 {
    match dpi { Some(d) if d > 0.0 => d.round() as u16, _ => 96 }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_logic() {
        let mut w = WindowSdl::new("Blender", 10, 20, 800, 600, WindowState::Normal, false);
        assert!(w.get_valid()); assert_eq!(w.client_bounds().width(), 800);
        assert_eq!(w.screen_to_client(15, 25), (5, 5));
        assert_eq!(w.client_to_screen(5, 5), (15, 25));
        assert_eq!(w.set_client_size(0, 10), Success::Failure);
        assert_eq!(w.set_client_size(1024, 768), Success::Success);
        assert_eq!(w.set_state(WindowState::Maximized), Success::Success);
        w.record(RecordedAction::SetWindowTitle);
        assert!(!w.drain_actions()[0].name().is_empty());
        assert_eq!(WindowState::FullScreen as i32, 3);
        assert!(creation_flags(WindowState::FullScreen, false, false) & sdl_flags::FULLSCREEN != 0);
        assert_eq!(dpi_hint_from_display(None), 96);
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_WindowSDL.cc");
        assert_eq!(ORIGINAL_LINES, 692);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
