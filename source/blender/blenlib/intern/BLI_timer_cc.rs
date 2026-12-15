//! Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_timer.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_timer.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 149;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";


//! Global timer registry: register callbacks with a first interval;
//! `execute` runs due callbacks, rescheduling by their return value
//! (< 0 removes). Unregister/free tag for removal and clear user data;
//! file load drops non-persistent timers.
//!
//! Omissions: user data is owned by the entry (`Box<dyn Any>`, dropped on
//! removal = `user_data_free`); not thread-safe, as upstream (main thread).

use std::any::Any;
use std::sync::OnceLock;
use std::time::Instant;

fn now_seconds() -> f64 {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    EPOCH.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// Callback receives its uuid and mutable user data; returns the next
/// interval in seconds, or < 0 to be removed.
pub type TimerFunc = Box<dyn FnMut(usize, &mut Option<Box<dyn Any>>) -> f64>;

struct TimedFunction {
    func: TimerFunc,
    user_data: Option<Box<dyn Any>>,
    next_time: f64,
    uuid: usize,
    tag_removal: bool,
    persistent: bool,
}

#[derive(Default)]
pub struct TimerContainer {
    funcs: Vec<TimedFunction>,
}

impl TimerContainer {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(
        &mut self,
        uuid: usize,
        func: TimerFunc,
        user_data: Option<Box<dyn Any>>,
        first_interval: f64,
        persistent: bool,
    ) {
        self.register_at(uuid, func, user_data, now_seconds() + first_interval, persistent);
    }
    fn register_at(
        &mut self,
        uuid: usize,
        func: TimerFunc,
        user_data: Option<Box<dyn Any>>,
        next_time: f64,
        persistent: bool,
    ) {
        self.funcs.push(TimedFunction {
            func,
            user_data,
            next_time,
            uuid,
            tag_removal: false,
            persistent,
        });
    }
    /// Tag for removal and clear user data now; false if not found.
    pub fn unregister(&mut self, uuid: usize) -> bool {
        for timed in &mut self.funcs {
            if timed.uuid == uuid && !timed.tag_removal {
                timed.tag_removal = true;
                timed.user_data = None;
                return true;
            }
        }
        false
    }
    pub fn is_registered(&self, uuid: usize) -> bool {
        self.funcs.iter().any(|t| t.uuid == uuid && !t.tag_removal)
    }
    /// Execute all due functions, then remove tagged ones.
    pub fn execute(&mut self) {
        self.execute_at(now_seconds());
    }
    fn execute_at(&mut self, current_time: f64) {
        for timed in &mut self.funcs {
            if timed.tag_removal || timed.next_time > current_time {
                continue;
            }
            let ret = (timed.func)(timed.uuid, &mut timed.user_data);
            if ret < 0.0 {
                timed.tag_removal = true;
            } else {
                timed.next_time = current_time + ret;
            }
        }
        self.remove_tagged();
    }
    fn remove_tagged(&mut self) {
        self.funcs.retain(|t| !t.tag_removal);
    }
    pub fn free(&mut self) {
        for timed in &mut self.funcs {
            timed.tag_removal = true;
            timed.user_data = None;
        }
        self.remove_tagged();
    }
    /// On file load: drop non-persistent timers (tagged; removed on next
    /// execute, as upstream).
    pub fn on_file_load(&mut self) {
        for timed in &mut self.funcs {
            if !timed.persistent {
                timed.tag_removal = true;
            }
        }
    }
    pub fn len(&self) -> usize {
        self.funcs.iter().filter(|t| !t.tag_removal).count()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/* Global registry (upstream `GlobalTimer`), main-thread only. */
thread_local! {
    static GLOBAL_TIMER: std::cell::RefCell<TimerContainer> =
        const { std::cell::RefCell::new(TimerContainer { funcs: Vec::new() }) };
}
pub fn bli_timer_register(
    uuid: usize,
    func: TimerFunc,
    user_data: Option<Box<dyn Any>>,
    first_interval: f64,
    persistent: bool,
) {
    GLOBAL_TIMER.with(|g| g.borrow_mut().register(uuid, func, user_data, first_interval, persistent));
}
pub fn bli_timer_is_registered(uuid: usize) -> bool {
    GLOBAL_TIMER.with(|g| g.borrow().is_registered(uuid))
}
pub fn bli_timer_unregister(uuid: usize) -> bool {
    GLOBAL_TIMER.with(|g| g.borrow_mut().unregister(uuid))
}
pub fn bli_timer_execute() {
    GLOBAL_TIMER.with(|g| g.borrow_mut().execute());
}
pub fn bli_timer_free() {
    GLOBAL_TIMER.with(|g| g.borrow_mut().free());
}
pub fn bli_timer_on_file_load() {
    GLOBAL_TIMER.with(|g| g.borrow_mut().on_file_load());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;
    #[test]
    fn lifecycle() {
        let mut timers = TimerContainer::new();
        let hits = Rc::new(Cell::new(0));
        let h = hits.clone();
        timers.register_at(
            1,
            Box::new(move |_, _| {
                h.set(h.get() + 1);
                if h.get() >= 2 { -1.0 } else { 10.0 }
            }),
            None,
            100.0,
            false,
        );
        assert!(timers.is_registered(1));
        timers.execute_at(50.0);
        assert_eq!(hits.get(), 0);
        timers.execute_at(100.0);
        assert_eq!(hits.get(), 1);
        timers.execute_at(110.0);
        assert_eq!(hits.get(), 2);
        assert!(!timers.is_registered(1));
        assert!(!timers.unregister(1));
    }
    #[test]
    fn persistent_survives_load() {
        let mut timers = TimerContainer::new();
        timers.register_at(1, Box::new(|_, _| 1.0), None, 0.0, false);
        timers.register_at(2, Box::new(|_, _| 1.0), None, 0.0, true);
        timers.on_file_load();
        assert!(!timers.is_registered(1));
        assert!(timers.is_registered(2));
        timers.free();
        assert!(timers.is_empty());
    }
}
