//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_TimerTask.hh`.
//!
//! Timer task declaration: start, interval, next fire time, callback and aux data.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_TimerTask.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 152;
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

/// `GHOST_kFireTimeNever` from `GHOST_Types.hh`.
pub const FIRE_TIME_NEVER: u64 = 0xFFFF_FFFF;
/// Converted `GHOST_TimerTask`: start/interval/next plus callback stand-ins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimerTask {
    start: u64, interval: u64, next: u64,
    timer_proc: u64, user_data: u64, aux_data: u32,
}
impl TimerTask {
    pub fn new(start: u64, interval: u64, timer_proc: u64, user_data: u64) -> Self {
        Self { start, interval, next: start, timer_proc, user_data, aux_data: 0 }
    }
    pub fn start(&self) -> u64 { self.start }
    pub fn set_start(&mut self, start: u64) { self.start = start; }
    pub fn interval(&self) -> u64 { self.interval }
    pub fn set_interval(&mut self, interval: u64) { self.interval = interval; }
    pub fn next(&self) -> u64 { self.next }
    pub fn set_next(&mut self, next: u64) { self.next = next; }
    pub fn timer_proc(&self) -> u64 { self.timer_proc }
    pub fn set_timer_proc(&mut self, proc_id: u64) { self.timer_proc = proc_id; }
    pub fn user_data(&self) -> u64 { self.user_data }
    pub fn set_user_data(&mut self, data: u64) { self.user_data = data; }
    pub fn aux_data(&self) -> u32 { self.aux_data }
    pub fn set_aux_data(&mut self, aux: u32) { self.aux_data = aux; }
    /// Fire when `time > next` (strict, as in the original manager);
    /// advances `next` by whole intervals from `start`. Returns elapsed
    /// time passed to the callback (`time - start`) when fired.
    pub fn fire_if_due(&mut self, time: u64) -> Option<u64> {
        if time <= self.next || self.interval == 0 { return None; }
        let elapsed = time - self.start;
        let num_calls = (self.next - self.start) / self.interval + 1;
        self.next = self.start + num_calls * self.interval;
        Some(elapsed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timer_task_logic() {
        let mut t = TimerTask::new(100, 16, 7, 9);
        assert_eq!(t.next(), 100); assert_eq!(t.aux_data(), 0);
        assert_eq!(t.fire_if_due(100), None);
        assert_eq!(t.fire_if_due(101), Some(1));
        assert_eq!(t.next(), 116);
        t.set_aux_data(3); assert_eq!(t.aux_data(), 3);
        assert_eq!(FIRE_TIME_NEVER, 0xFFFF_FFFF);
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_TimerTask.hh");
        assert_eq!(ORIGINAL_LINES, 152);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
