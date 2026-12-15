//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_WindowCocoa.mm`.
//!
//! Cocoa window implementation: geometry conversion, state, cursor, progress and IME behaviour.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_WindowCocoa.mm";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1212;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Objective-C/AppKit/Metal implementation recorded as actions; NSWindow creation, cursor images and IME text input not executed";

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
pub enum RecordedAction { SetTitle, SetPath, ApplyDecorationStyle, SetState, SetOrder, LoadCursor, SetProgressBar, EndProgressBar, SetNativePixelSize, UpdateDrawingSize, BeginIme, EndIme, Invalidate, SetCursorVisibility, SetCursorGrab, SetCursorShape, SetCustomCursorShape, NewDrawingContext }
impl RecordedAction {
    pub fn name(&self) -> &'static str { match self { RecordedAction::SetTitle=>"SetTitle", RecordedAction::SetPath=>"SetPath", RecordedAction::ApplyDecorationStyle=>"ApplyDecorationStyle", RecordedAction::SetState=>"SetState", RecordedAction::SetOrder=>"SetOrder", RecordedAction::LoadCursor=>"LoadCursor", RecordedAction::SetProgressBar=>"SetProgressBar", RecordedAction::EndProgressBar=>"EndProgressBar", RecordedAction::SetNativePixelSize=>"SetNativePixelSize", RecordedAction::UpdateDrawingSize=>"UpdateDrawingSize", RecordedAction::BeginIme=>"BeginIme", RecordedAction::EndIme=>"EndIme", RecordedAction::Invalidate=>"Invalidate", RecordedAction::SetCursorVisibility=>"SetCursorVisibility", RecordedAction::SetCursorGrab=>"SetCursorGrab", RecordedAction::SetCursorShape=>"SetCursorShape", RecordedAction::SetCustomCursorShape=>"SetCustomCursorShape", RecordedAction::NewDrawingContext=>"NewDrawingContext", } }
}

/// Converted `WindowCocoa`: window state plus the recorded platform-action plan.
#[derive(Clone, Debug)]
pub struct WindowCocoa {
    title: String, bounds: Rect, state: WindowState, valid: bool,
    is_dialog: bool, cursor_visible: bool, dpi_hint: u16,
    actions: Vec<RecordedAction>,
    modified: bool, immediate_draw: bool, path: String, progress: Option<f32>, ime_active: bool,
}
impl WindowCocoa {
    pub fn new(title: impl Into<String>, left: i32, top: i32, width: u32, height: u32,
               state: WindowState, is_dialog: bool) -> Self {
        Self { title: title.into(), bounds: Rect::new(left, top, width, height), state,
               valid: width > 0 && height > 0, is_dialog, cursor_visible: true,
               dpi_hint: 96, actions: Vec::new(),
               modified: false, immediate_draw: false, path: String::new(), progress: None, ime_active: false, }
    }
    pub fn get_valid(&self) -> bool { self.valid }
    pub fn title(&self) -> &str { &self.title }
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into(); self.actions.push(RecordedAction::SetTitle);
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

    pub fn set_path(&mut self, path: impl Into<String>) { self.path = path.into(); }
    pub fn set_modified_state(&mut self, modified: bool) -> Success {
        self.modified = modified; Success::Success
    }
    pub fn set_progress_bar(&mut self, progress: f32) -> Success {
        self.progress = Some(progress.clamp(0.0, 1.0));
        self.record(RecordedAction::SetProgressBar); Success::Success
    }
    pub fn end_progress_bar(&mut self) -> Success {
        self.progress = None; self.record(RecordedAction::EndProgressBar); Success::Success
    }
    pub fn progress(&self) -> Option<f32> { self.progress }
    pub fn begin_ime(&mut self, _x: i32, _y: i32, _w: i32, _h: i32, _completed: bool) {
        self.ime_active = true; self.record(RecordedAction::BeginIme);
    }
    pub fn end_ime(&mut self) { self.ime_active = false; self.record(RecordedAction::EndIme); }
    pub fn ime_active(&self) -> bool { self.ime_active }
    pub fn has_cursor_shape(&self, _shape: u32) -> Success { Success::Success }

}

/// Drawing-context kinds (`GHOST_TDrawingContextType` subset used by Cocoa).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum DrawingContextType { #[default] None = 0, OpenGl = 1, Metal = 3 }
/// IME composition event stand-in (`GHOST_EventIME`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventIme { pub msec: u64, pub event_type: u32, pub window_id: u64, pub text: String }
/// Convert a point between Cocoa bottom-left and GHOST top-left origins.
pub fn flip_y(y: i32, screen_height: i32) -> i32 { screen_height - y }

/// Window style-mask bits modelled from the Cocoa implementation.
pub mod style_mask {
    pub const TITLED: u64 = 1 << 0; pub const CLOSABLE: u64 = 1 << 1;
    pub const MINIATURIZABLE: u64 = 1 << 2; pub const RESIZABLE: u64 = 1 << 3;
    pub const FULL_SCREEN: u64 = 1 << 14;
}
pub fn style_mask_for(state: WindowState, is_dialog: bool) -> u64 {
    let mut mask = style_mask::TITLED | style_mask::CLOSABLE;
    if !is_dialog { mask |= style_mask::MINIATURIZABLE | style_mask::RESIZABLE; }
    if state == WindowState::FullScreen { mask |= style_mask::FULL_SCREEN; }
    mask
}
/// Backing scale from native-pixel size over logical size.
pub fn backing_scale(native: u32, logical: u32) -> f32 {
    if logical == 0 { 1.0 } else { native as f32 / logical as f32 }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_logic() {
        let mut w = WindowCocoa::new("Blender", 10, 20, 800, 600, WindowState::Normal, false);
        assert!(w.get_valid()); assert_eq!(w.client_bounds().width(), 800);
        assert_eq!(w.screen_to_client(15, 25), (5, 5));
        assert_eq!(w.client_to_screen(5, 5), (15, 25));
        assert_eq!(w.set_client_size(0, 10), Success::Failure);
        assert_eq!(w.set_client_size(1024, 768), Success::Success);
        assert_eq!(w.set_state(WindowState::Maximized), Success::Success);
        w.record(RecordedAction::SetTitle);
        assert!(!w.drain_actions()[0].name().is_empty());
        assert_eq!(WindowState::FullScreen as i32, 3);
        assert!(style_mask_for(WindowState::FullScreen, false) & style_mask::FULL_SCREEN != 0);
        assert_eq!(backing_scale(1600, 800), 2.0);
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_WindowCocoa.mm");
        assert_eq!(ORIGINAL_LINES, 1212);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
