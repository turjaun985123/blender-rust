//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_WindowManager.cc`.
//!
//! Window manager implementation: add/remove, active window, OS-window lookup.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_WindowManager.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 105;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ManagedWindow { pub id: u64, pub os_window: u64 }
/// Converted `GHOST_WindowManager`: window list plus the one active window.
#[derive(Clone, Debug, Default)]
pub struct WindowManager { windows: Vec<ManagedWindow>, active: Option<u64> }
impl WindowManager {
    pub fn new() -> Self { Self::default() }
    pub fn add_window(&mut self, window: Option<ManagedWindow>) -> Success {
        let Some(window) = window else { return Success::Failure; };
        if self.window_found(window.id) { return Success::Failure; }
        self.windows.push(window); Success::Success
    }
    pub fn remove_window(&mut self, id: u64) -> Success {
        if !self.window_found(id) { return Success::Failure; }
        self.set_window_inactive(id);
        self.windows.retain(|w| w.id != id);
        Success::Success
    }
    pub fn window_found(&self, id: u64) -> bool { self.windows.iter().any(|w| w.id == id) }
    pub fn set_active_window(&mut self, id: u64) -> Success {
        if self.active == Some(id) { return Success::Success; }
        if !self.window_found(id) { return Success::Failure; }
        self.active = Some(id); Success::Success
    }
    pub fn active_window(&self) -> Option<u64> { self.active }
    pub fn set_window_inactive(&mut self, id: u64) {
        if self.active == Some(id) { self.active = None; }
    }
    pub fn windows(&self) -> &[ManagedWindow] { &self.windows }
    pub fn window_associated_with_os_window(&self, os_window: u64) -> Option<u64> {
        self.windows.iter().find(|w| w.os_window == os_window).map(|w| w.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_manager_logic() {
        let mut m = WindowManager::new();
        assert_eq!(m.add_window(None), Success::Failure);
        assert_eq!(m.add_window(Some(ManagedWindow { id: 1, os_window: 10 })), Success::Success);
        assert_eq!(m.add_window(Some(ManagedWindow { id: 1, os_window: 10 })), Success::Failure);
        assert_eq!(m.set_active_window(2), Success::Failure);
        assert_eq!(m.set_active_window(1), Success::Success);
        assert_eq!(m.window_associated_with_os_window(10), Some(1));
        assert_eq!(m.remove_window(1), Success::Success);
        assert_eq!(m.active_window(), None);
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_WindowManager.cc");
        assert_eq!(ORIGINAL_LINES, 105);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
