//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_CallbackEventConsumer.cc`.
//!
//! Forwards each event to the stored callback with its user-data id.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_CallbackEventConsumer.cc";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventRef { pub event_type: i32, pub time: u64, pub window: u64 }
pub type EventCallback = fn(event: &EventRef, user_data: u64) -> bool;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallbackEventConsumer { pub event_callback: Option<EventCallback>, pub user_data: u64 }
impl CallbackEventConsumer {
    pub fn new(event_callback: Option<EventCallback>, user_data: u64) -> Self { Self { event_callback, user_data } }
    pub fn process_event(&self, event: &EventRef) -> bool {
        match self.event_callback { Some(cb) => cb(event, self.user_data), None => false }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn cb(event: &EventRef, user_data: u64) -> bool { event.window == user_data }
    #[test]
    fn forwards() {
        let c = CallbackEventConsumer::new(Some(cb), 5);
        assert!(c.process_event(&EventRef { event_type: 1, time: 0, window: 5 }));
        assert!(!c.process_event(&EventRef { event_type: 1, time: 0, window: 6 }));
        assert!(!CallbackEventConsumer::new(None, 0).process_event(&EventRef { event_type: 0, time: 0, window: 0 }));
    }
}
