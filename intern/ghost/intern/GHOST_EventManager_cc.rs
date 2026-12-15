//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_EventManager.cc`.
//!
//! FIFO dispatch, consumer add/remove, window/type filtering, dispose.
//! Ghost convention: logic over stand-in handles; OS/GPU calls are
//! recorded as actions, never executed. Self-contained file.

pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_EventManager.cc";
pub const ORIGINAL_LINES: u32 = 185;
pub const STATUS: &str = "written";

use std::collections::VecDeque;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Success { Failure = 0, Success = 1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event { pub event_type: i32, pub time: u64, pub window: u64 }
/// FIFO queue: pushed at front, dispatched from back, so dispatch order
/// is push order. Handled events are retained until dispose_events.
#[derive(Clone, Debug, Default)]
pub struct EventManager {
    pub events: VecDeque<Event>, pub handled_events: VecDeque<Event>,
    pub consumers: Vec<u64>, pub dispatched: Vec<(u64, Event)>,
}
impl EventManager {
    pub fn new() -> Self { Self::default() }
    pub fn num_events(&self) -> u32 { self.events.len() as u32 }
    pub fn num_events_of_type(&self, event_type: i32) -> u32 {
        self.events.iter().filter(|e| e.event_type == event_type).count() as u32
    }
    pub fn push_event(&mut self, event: Event) -> Success {
        self.events.push_front(event); Success::Success
    }
    pub fn dispatch_event_direct(&mut self, event: &Event) {
        for consumer in self.consumers.clone() { self.dispatched.push((consumer, *event)); }
    }
    pub fn dispatch_event(&mut self) {
        if let Some(event) = self.events.pop_back() {
            self.handled_events.push_back(event);
            self.dispatch_event_direct(&event);
        }
    }
    pub fn dispatch_events(&mut self) {
        while !self.events.is_empty() { self.dispatch_event(); }
        self.dispose_events();
    }
    pub fn add_consumer(&mut self, consumer: u64) -> Success {
        if self.consumers.contains(&consumer) { Success::Failure }
        else { self.consumers.push(consumer); Success::Success }
    }
    pub fn remove_consumer(&mut self, consumer: u64) -> Success {
        match self.consumers.iter().position(|c| *c == consumer) {
            Some(i) => { self.consumers.remove(i); Success::Success } None => Success::Failure }
    }
    pub fn remove_window_events(&mut self, window: u64) { self.events.retain(|e| e.window != window); }
    pub fn remove_type_events(&mut self, event_type: i32, window: Option<u64>) {
        self.events.retain(|e| !(e.event_type == event_type && window.map(|w| e.window == w).unwrap_or(true)));
    }
    pub fn dispose_events(&mut self) { self.handled_events.clear(); self.events.clear(); }
    /// Destructor: dispose queued/handled events and delete consumers.
    pub fn destroy(&mut self) { self.dispose_events(); self.consumers.clear(); }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ev(t: i32, w: u64) -> Event { Event { event_type: t, time: 0, window: w } }
    #[test]
    fn fifo_and_consumers() {
        let mut m = EventManager::new();
        assert_eq!(m.add_consumer(1), Success::Success);
        assert_eq!(m.add_consumer(1), Success::Failure);
        assert_eq!(m.add_consumer(2), Success::Success);
        m.push_event(ev(8, 10)); m.push_event(ev(9, 10)); m.push_event(ev(8, 11));
        assert_eq!(m.num_events(), 3); assert_eq!(m.num_events_of_type(8), 2);
        m.dispatch_event();
        assert_eq!(m.dispatched[0].1.event_type, 8);
        assert_eq!(m.handled_events.len(), 1);
        m.remove_window_events(11); assert_eq!(m.num_events(), 1);
        m.remove_type_events(9, None); assert_eq!(m.num_events(), 0);
        assert_eq!(m.remove_consumer(1), Success::Success);
        assert_eq!(m.remove_consumer(1), Success::Failure);
        m.push_event(ev(1, 10)); m.dispatch_events();
        assert_eq!(m.num_events(), 0); assert!(m.handled_events.is_empty());
    }
}
