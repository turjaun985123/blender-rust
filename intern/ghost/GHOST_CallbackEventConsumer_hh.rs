//! Conversion of upstream Blender file
//! `intern/ghost/GHOST_CallbackEventConsumer.hh`.
//!
//! Event consumer forwarding events to a plain callback routine — the
//! bridge used by the C API. Ghost convention: stand-in event/user-data
//! ids, callback recorded/invoked as a function pointer, no OS calls.

pub const ORIGINAL_PATH: &str = "intern/ghost/GHOST_CallbackEventConsumer.hh";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

/// Stand-in event view (`const GHOST_IEvent *` upstream).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventView<'a> {
    pub ty: i32,
    pub time: u64,
    pub window: Option<u64>,
    pub data: &'a [u8],
}
/// Stand-in user data (`GHOST_TUserDataPtr` = `void *` upstream).
pub type UserDataId = u64;
/// `GHOST_EventCallbackProcPtr`: returns whether the event was handled.
pub type EventCallback = fn(event: &EventView<'_>, user_data: UserDataId) -> bool;

/// Consumer interface (see `GHOST_IEventConsumer.hh`).
pub trait IEventConsumer {
    fn process_event(&mut self, event: &EventView<'_>) -> bool;
}

/// `GHOST_CallbackEventConsumer`. Upstream stores a raw function pointer
/// plus user data; a null callback would be dereferenced upstream, here
/// `None` safely reports "not handled".
#[derive(Clone, Copy, Debug, Default)]
pub struct CallbackEventConsumer {
    pub event_callback: Option<EventCallback>,
    pub user_data: UserDataId,
    /// Number of events forwarded (diagnostic stand-in state).
    pub forwarded: u64,
}
impl CallbackEventConsumer {
    pub fn new(event_callback: Option<EventCallback>, user_data: UserDataId) -> Self {
        Self { event_callback, user_data, forwarded: 0 }
    }
    pub fn set_callback(&mut self, cb: Option<EventCallback>, user_data: UserDataId) {
        self.event_callback = cb;
        self.user_data = user_data;
    }
}
impl IEventConsumer for CallbackEventConsumer {
    fn process_event(&mut self, event: &EventView<'_>) -> bool {
        match self.event_callback {
            Some(cb) => {
                self.forwarded += 1;
                cb(event, self.user_data)
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn handle_key(event: &EventView<'_>, user_data: UserDataId) -> bool {
        user_data == 99 && event.ty == 8
    }
    #[test]
    fn forwards_with_user_data() {
        let mut c = CallbackEventConsumer::new(Some(handle_key), 99);
        let key = EventView { ty: 8, time: 0, window: Some(1), data: &[] };
        let mouse = EventView { ty: 1, ..key };
        assert!(c.process_event(&key));
        assert!(!c.process_event(&mouse));
        assert_eq!(c.forwarded, 2);
        let mut none = CallbackEventConsumer::new(None, 0);
        assert!(!none.process_event(&key));
        assert_eq!(none.forwarded, 0);
    }
}
