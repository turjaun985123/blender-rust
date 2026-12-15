//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_WindowNULL.hh`.
//!
//! Headless null window: every operation is a no-op with fixed return values.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_WindowNULL.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 148;
/// Conversion status of this file.
pub const STATUS: &str = "written";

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

/// Converted `GHOST_WindowNULL`. Behaviour verified against the inline
/// original: valid, title is "untitled", resize/swap/activate fail,
/// cursor/state operations succeed, coordinate mapping is identity.
#[derive(Clone, Debug)]
pub struct WindowNull { width: u32, height: u32, state: WindowState }
impl WindowNull {
    pub fn new(width: u32, height: u32, state: WindowState) -> Self {
        Self { width, height, state }
    }
    pub fn get_valid(&self) -> bool { true }
    pub fn title(&self) -> &'static str { "untitled" }
    pub fn set_title(&mut self, _title: &str) {}
    pub fn set_path(&mut self, _path: &str) {}
    pub fn size(&self) -> (u32, u32) { (self.width, self.height) }
    pub fn window_bounds(&self) -> Rect { self.client_bounds() }
    pub fn client_bounds(&self) -> Rect { Rect::new(0, 0, self.width, self.height) }
    pub fn set_client_width(&mut self, _w: u32) -> Success { Success::Failure }
    pub fn set_client_height(&mut self, _h: u32) -> Success { Success::Failure }
    pub fn set_client_size(&mut self, _w: u32, _h: u32) -> Success { Success::Failure }
    pub fn screen_to_client(&self, x: i32, y: i32) -> (i32, i32) { (x, y) }
    pub fn client_to_screen(&self, x: i32, y: i32) -> (i32, i32) { (x, y) }
    pub fn swap_buffer_release(&mut self) -> Success { Success::Failure }
    pub fn activate_drawing_context(&mut self) -> Success { Success::Failure }
    pub fn install_drawing_context(&mut self) -> Success { Success::Success }
    pub fn remove_drawing_context(&mut self) -> Success { Success::Success }
    pub fn set_cursor_grab(&mut self) -> Success { Success::Success }
    pub fn set_cursor_shape(&mut self) -> Success { Success::Success }
    pub fn has_cursor_shape(&self) -> Success { Success::Success }
    pub fn set_custom_cursor_shape(&mut self) -> Success { Success::Success }
    pub fn set_cursor_visibility(&mut self, _visible: bool) -> Success { Success::Success }
    pub fn set_state(&mut self, _state: WindowState) -> Success { Success::Success }
    pub fn get_state(&self) -> WindowState { WindowState::Normal }
    pub fn stored_state(&self) -> WindowState { self.state }
    pub fn invalidate(&mut self) -> Success { Success::Success }
    pub fn is_dialog(&self) -> bool { false }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn null_window_logic() {
        let mut w = WindowNull::new(640, 480, WindowState::Maximized);
        assert!(w.get_valid()); assert_eq!(w.title(), "untitled");
        assert_eq!(w.set_client_size(10, 10), Success::Failure);
        assert_eq!(w.swap_buffer_release(), Success::Failure);
        assert_eq!(w.get_state(), WindowState::Normal);
        assert_eq!(w.screen_to_client(3, 4), (3, 4));
        assert_eq!(w.client_bounds().width(), 640);
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_WindowNULL.hh");
        assert_eq!(ORIGINAL_LINES, 148);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
