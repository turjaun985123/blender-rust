//! Conversion of upstream Blender file `intern/ghost/GHOST_IEventConsumer.hh`.
//!
//! Interface for objects interested in receiving events; registered with
//! the system (`GHOST_ISystem::addEventConsumer`) and called from
//! `dispatchEvents`. Ghost convention: logic over stand-ins.

pub const ORIGINAL_PATH: &str = "intern/ghost/GHOST_IEventConsumer.hh";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written";

/// Minimal event view a consumer needs (stand-in for `GHOST_IEvent`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventView<'a> {
    /// `GHOST_TEventType` discriminant.
    pub ty: i32,
    pub time: u64,
    pub window: Option<u64>,
    pub data: &'a [u8],
}

/// `GHOST_IEventConsumer`: `process_event` returns whether handled.
pub trait IEventConsumer {
    fn process_event(&mut self, event: &EventView<'_>) -> bool;
}

/// Consumer that records every event type it saw; `handled_types` decides
/// the return value (empty = handles everything).
#[derive(Clone, Debug, Default)]
pub struct RecordingConsumer {
    pub seen: Vec<i32>,
    pub handled_types: Vec<i32>,
}
impl IEventConsumer for RecordingConsumer {
    fn process_event(&mut self, event: &EventView<'_>) -> bool {
        self.seen.push(event.ty);
        self.handled_types.is_empty() || self.handled_types.contains(&event.ty)
    }
}

/// Consumer that never handles anything (event falls through).
#[derive(Clone, Copy, Debug, Default)]
pub struct IgnoringConsumer;
impl IEventConsumer for IgnoringConsumer {
    fn process_event(&mut self, _event: &EventView<'_>) -> bool { false }
}

/// Offer the event to each consumer in registration order until one
/// handles it; returns whether any did.
pub fn dispatch_until_handled(
    consumers: &mut [&mut dyn IEventConsumer],
    event: &EventView<'_>,
) -> bool {
    consumers.iter_mut().any(|c| c.process_event(event))
}

/// Offer the event to every consumer regardless; returns handled count.
pub fn dispatch_to_all(
    consumers: &mut [&mut dyn IEventConsumer],
    event: &EventView<'_>,
) -> usize {
    consumers.iter_mut().filter(|c| c.process_event(event)).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ev(ty: i32) -> EventView<'static> {
        EventView { ty, time: 0, window: None, data: &[] }
    }
    #[test]
    fn dispatch_semantics() {
        let mut a = IgnoringConsumer;
        let mut b = RecordingConsumer { seen: vec![], handled_types: vec![8] };
        let mut c = RecordingConsumer::default();
        {
            let mut list: Vec<&mut dyn IEventConsumer> = vec![&mut a, &mut b, &mut c];
            assert!(dispatch_until_handled(&mut list, &ev(8)));
        }
        assert_eq!(b.seen, vec![8]);
        assert!(c.seen.is_empty());
        let mut list: Vec<&mut dyn IEventConsumer> = vec![&mut b, &mut c];
        assert_eq!(dispatch_to_all(&mut list, &ev(1)), 1);
    }
}
