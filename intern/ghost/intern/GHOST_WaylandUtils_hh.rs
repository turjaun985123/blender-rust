//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_WaylandUtils.hh`.
//!
//! Wayland array iteration helper replacing the warning-prone C macro.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_WaylandUtils.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 20;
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

/// Stand-in for `wl_array`: byte size plus element storage.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WlArray<T> { pub size_bytes: usize, data: Vec<T> }
impl<T> WlArray<T> {
    pub fn new(data: Vec<T>) -> Self {
        let size_bytes = data.len() * std::mem::size_of::<T>();
        Self { size_bytes, data }
    }
    pub fn len(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
    /// Element count implied by the byte size, as the C macro computes it
    /// by pointer arithmetic over `data .. data + size`.
    pub fn element_count(&self) -> usize {
        let elem = std::mem::size_of::<T>();
        if elem == 0 { 0 } else { self.size_bytes / elem }
    }
    /// `WL_ARRAY_FOR_EACH` equivalent: iterate every element in order.
    pub fn for_each(&self) -> impl Iterator<Item = &T> {
        self.data.iter().take(self.element_count())
    }
    pub fn for_each_mut(&mut self) -> impl Iterator<Item = &mut T> {
        let n = self.element_count();
        self.data.iter_mut().take(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wayland_utils_logic() {
        let mut a = WlArray::new(vec![1u32, 2, 3]);
        assert_eq!(a.size_bytes, 12);
        assert_eq!(a.element_count(), 3);
        assert_eq!(a.for_each().sum::<u32>(), 6);
        for v in a.for_each_mut() { *v += 1; }
        assert_eq!(a.for_each().sum::<u32>(), 9);
        assert!(WlArray::<u8>::default().is_empty());
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_WaylandUtils.hh");
        assert_eq!(ORIGINAL_LINES, 20);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
