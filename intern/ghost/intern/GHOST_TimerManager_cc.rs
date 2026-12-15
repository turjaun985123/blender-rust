//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_TimerManager.cc`.
//!
//! Timer manager implementation: add/remove, next fire time, firing arithmetic.
//! Platform/runtime calls are modelled as recorded actions over stand-in
//! handles (write-only conversion; nothing here touches the OS).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_TimerManager.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 123;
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimerTask { pub id: u64, pub start: u64, pub interval: u64, pub next: u64 }
impl TimerTask {
    pub fn new(id: u64, start: u64, interval: u64) -> Self {
        Self { id, start, interval, next: start }
    }
}
/// Converted `GHOST_TimerManager`: owns the timer list.
#[derive(Clone, Debug, Default)]
pub struct TimerManager { timers: Vec<TimerTask>, fired: Vec<(u64, u64)> }
impl TimerManager {
    pub fn new() -> Self { Self::default() }
    pub fn num_timers(&self) -> u32 { self.timers.len() as u32 }
    pub fn timer_found(&self, id: u64) -> bool { self.timers.iter().any(|t| t.id == id) }
    pub fn add_timer(&mut self, timer: TimerTask) -> Success {
        if self.timer_found(timer.id) { return Success::Failure; }
        self.timers.push(timer); Success::Success
    }
    pub fn remove_timer(&mut self, id: u64) -> Success {
        let before = self.timers.len();
        self.timers.retain(|t| t.id != id);
        if self.timers.len() < before { Success::Success } else { Success::Failure }
    }
    pub fn next_fire_time(&self) -> u64 {
        self.timers.iter().map(|t| t.next).min().unwrap_or(FIRE_TIME_NEVER)
    }
    /// Fire one timer when `time > next`; records `(id, time - start)`.
    pub fn fire_timer(&mut self, time: u64, id: u64) -> bool {
        let Some(task) = self.timers.iter_mut().find(|t| t.id == id) else { return false; };
        if time <= task.next || task.interval == 0 { return false; }
        let elapsed = time - task.start;
        let num_calls = (task.next - task.start) / task.interval + 1;
        task.next = task.start + num_calls * task.interval;
        self.fired.push((id, elapsed));
        true
    }
    pub fn fire_timers(&mut self, time: u64) -> bool {
        let ids: Vec<u64> = self.timers.iter().map(|t| t.id).collect();
        let mut any = false;
        for id in ids { if self.fire_timer(time, id) { any = true; } }
        any
    }
    pub fn dispose_timers(&mut self) { self.timers.clear(); }
    pub fn fired(&self) -> &[(u64, u64)] { &self.fired }
    pub fn timers(&self) -> &[TimerTask] { &self.timers }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timer_manager_logic() {
        let mut m = TimerManager::new();
        assert_eq!(m.next_fire_time(), FIRE_TIME_NEVER);
        assert_eq!(m.add_timer(TimerTask::new(1, 100, 16)), Success::Success);
        assert_eq!(m.add_timer(TimerTask::new(1, 100, 16)), Success::Failure);
        assert_eq!(m.num_timers(), 1);
        assert!(!m.fire_timers(100));
        assert!(m.fire_timers(200));
        assert_eq!(m.fired(), &[(1, 100)]);
        assert_eq!(m.timers()[0].next, 116);
        assert_eq!(m.remove_timer(1), Success::Success);
        assert_eq!(m.remove_timer(1), Success::Failure);
    }
    #[test]
    fn metadata() {
        assert_eq!(ORIGINAL_PATH, "intern/ghost/intern/GHOST_TimerManager.cc");
        assert_eq!(ORIGINAL_LINES, 123);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }
}
