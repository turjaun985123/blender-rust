//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_Util.hh`.
//!
//! RAII wrapper for C custom data with an optional free function.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_Util.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 33;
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

/// Converted `GHOST_C_CustomDataWrapper`: owns custom data plus an optional
/// free callback, invoked on drop only when both are present (as original).
pub struct CustomDataWrapper<T> {
    custom_data: Option<T>,
    free_fn: Option<Box<dyn FnOnce(T)>>,
}
impl<T> CustomDataWrapper<T> {
    pub fn new(custom_data: Option<T>, free_fn: Option<Box<dyn FnOnce(T)>>) -> Self {
        Self { custom_data, free_fn }
    }
    pub fn has_data(&self) -> bool { self.custom_data.is_some() }
    pub fn has_free_fn(&self) -> bool { self.free_fn.is_some() }
    pub fn data(&self) -> Option<&T> { self.custom_data.as_ref() }
    /// Release ownership without calling the free function.
    pub fn release(&mut self) -> Option<T> {
        self.free_fn = None;
        self.custom_data.take()
    }
    /// Free now (if both present) instead of waiting for drop.
    pub fn free_now(&mut self) {
        if let (Some(data), Some(free)) = (self.custom_data.take(), self.free_fn.take()) {
            free(data);
        }
    }
}
impl<T> Drop for CustomDataWrapper<T> {
    fn drop(&mut self) { self.free_now(); }
}
impl<T: std::fmt::Debug> std::fmt::Debug for CustomDataWrapper<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CustomDataWrapper")
            .field("custom_data", &self.custom_data)
            .field("has_free_fn", &self.free_fn.is_some())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn util_logic() {
        use std::cell::Cell;
        use std::rc::Rc;
        let freed = Rc::new(Cell::new(0));
        let flag = freed.clone();
        {
            let _w = CustomDataWrapper::new(Some(42),
                Some(Box::new(move |v: i32| flag.set(v)) as Box<dyn FnOnce(i32)>));
        }
        assert_eq!(freed.get(), 42);
        let mut w: CustomDataWrapper<i32> = CustomDataWrapper::new(Some(1), None);
        assert_eq!(w.release(), Some(1));
        assert!(!w.has_data());
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_Util.hh");
        assert_eq!(ORIGINAL_LINES, 33);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
