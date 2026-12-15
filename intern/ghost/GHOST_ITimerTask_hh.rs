//! Conversion of upstream Blender file `intern/ghost/GHOST_ITimerTask.hh`.
//!
//! Timer-task interface: tasks are created/installed by the system and
//! their callback fires periodically from the UI thread while GHOST
//! processes messages. Ghost convention: stand-in ids, no OS timers.

pub const ORIGINAL_PATH: &str = "intern/ghost/GHOST_ITimerTask.hh";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";

pub type TimerTaskId = u64;
pub type UserDataId = u64;
/// `GHOST_TimerProcPtr`: `(task, time_ms_since_start)`. The task is passed
/// by id here instead of as a raw pointer.
pub type TimerProc = fn(task: TimerTaskId, time_ms: u64);

/// `GHOST_ITimerTask` interface.
pub trait ITimerTask {
    fn timer_proc(&self) -> Option<TimerProc>;
    fn set_timer_proc(&mut self, proc_: Option<TimerProc>);
    fn user_data(&self) -> UserDataId;
    fn set_user_data(&mut self, user_data: UserDataId);
}

/// Concrete stand-in timer task.
#[derive(Clone, Copy, Debug, Default)]
pub struct TimerTask {
    pub id: TimerTaskId,
    proc_: Option<TimerProc>,
    user_data: UserDataId,
    /// Firings recorded so far (stand-in for scheduler state).
    pub fire_count: u64,
    pub last_fire_time_ms: u64,
}
impl TimerTask {
    pub fn new(id: TimerTaskId, proc_: Option<TimerProc>, user_data: UserDataId) -> Self {
        Self { id, proc_, user_data, fire_count: 0, last_fire_time_ms: 0 }
    }
    /// Invoke the callback as the scheduler would; `false` if none set.
    pub fn fire(&mut self, time_ms: u64) -> bool {
        match self.proc_ {
            Some(p) => {
                self.fire_count += 1;
                self.last_fire_time_ms = time_ms;
                p(self.id, time_ms);
                true
            }
            None => false,
        }
    }
}
impl ITimerTask for TimerTask {
    fn timer_proc(&self) -> Option<TimerProc> { self.proc_ }
    fn set_timer_proc(&mut self, proc_: Option<TimerProc>) { self.proc_ = proc_; }
    fn user_data(&self) -> UserDataId { self.user_data }
    fn set_user_data(&mut self, user_data: UserDataId) { self.user_data = user_data; }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEEN: AtomicU64 = AtomicU64::new(0);
    fn proc_(task: TimerTaskId, time_ms: u64) {
        SEEN.store(task * 1000 + time_ms, Ordering::SeqCst);
    }
    #[test]
    fn accessors_and_fire() {
        let mut t = TimerTask::new(3, None, 7);
        assert!(!t.fire(10));
        t.set_timer_proc(Some(proc_));
        t.set_user_data(8);
        assert!(t.timer_proc().is_some());
        assert_eq!(t.user_data(), 8);
        assert!(t.fire(25));
        assert_eq!((t.fire_count, t.last_fire_time_ms), (1, 25));
        assert_eq!(SEEN.load(Ordering::SeqCst), 3025);
    }
}
