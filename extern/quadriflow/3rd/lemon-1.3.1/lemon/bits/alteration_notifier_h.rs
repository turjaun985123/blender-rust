//! Rust conversion of `extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/alteration_notifier.h`.
//! Third-party: LEMON 1.3.1 (EGRES), permissive licence — see its LICENSE.
//! Observer notifier for graph alterations: observers attach to a
//! notifier and receive add/erase/clear/build events for item ids.
//! Observers are trait objects keyed by an attach handle; a lock count
//! defers detach (ImmediateDetach) as in the original.
pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/lemon/bits/alteration_notifier.h";
pub const ORIGINAL_LINES: u32 = 472;
pub const STATUS: &str = "written-partial: intrusive observer list and container back-pointer replaced by handle-keyed trait objects; max-id/container queries take plain inputs";
/// Observer interface (`ObserverBase`): all callbacks default to no-op
/// except `clear`/`build`, which in the original throw
/// `ImmediateDetach` unless overridden — here they return it.
pub trait Observer {
    fn add(&mut self, _id: usize) {}
    fn add_many(&mut self, ids: &[usize]) { for &id in ids { self.add(id); } }
    fn erase(&mut self, _id: usize) {}
    fn erase_many(&mut self, ids: &[usize]) { for &id in ids { self.erase(id); } }
    fn clear(&mut self) -> Result<(), ImmediateDetach> { Err(ImmediateDetach) }
    fn build(&mut self, _max_id: i32, _live_ids: &[usize]) -> Result<(), ImmediateDetach> {
        Err(ImmediateDetach)
    }
}
/// Thrown from clear/build by observers that cannot follow the
/// alteration; the notifier then detaches them immediately.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImmediateDetach;
impl std::fmt::Display for ImmediateDetach {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "observer requested immediate detach")
    }
}
impl std::error::Error for ImmediateDetach {}

pub struct AlterationNotifier {
    observers: Vec<Option<Box<dyn Observer>>>,
    lock_count: usize,
    pending_detach: Vec<usize>,
}
impl Default for AlterationNotifier { fn default() -> Self { Self::new() } }
impl AlterationNotifier {
    pub fn new() -> Self {
        Self { observers: Vec::new(), lock_count: 0, pending_detach: Vec::new() }
    }
    /// Attach an observer; returns its handle.
    pub fn attach(&mut self, observer: Box<dyn Observer>) -> usize {
        if let Some(slot) = self.observers.iter().position(|o| o.is_none()) {
            self.observers[slot] = Some(observer);
            slot
        } else {
            self.observers.push(Some(observer));
            self.observers.len() - 1
        }
    }
    pub fn attached(&self, handle: usize) -> bool {
        self.observers.get(handle).map(|o| o.is_some()).unwrap_or(false)
    }
    pub fn observer_count(&self) -> usize {
        self.observers.iter().filter(|o| o.is_some()).count()
    }
    /// Detach; while locked, detachment is deferred until unlock.
    pub fn detach(&mut self, handle: usize) {
        if self.lock_count > 0 {
            if !self.pending_detach.contains(&handle) {
                self.pending_detach.push(handle);
            }
        } else if handle < self.observers.len() {
            self.observers[handle] = None;
        }
    }
    pub fn lock(&mut self) { self.lock_count += 1; }
    pub fn unlock(&mut self) {
        self.lock_count = self.lock_count.saturating_sub(1);
        if self.lock_count == 0 {
            for handle in std::mem::take(&mut self.pending_detach) {
                if handle < self.observers.len() { self.observers[handle] = None; }
            }
        }
    }
    pub fn locked(&self) -> bool { self.lock_count > 0 }
    fn for_each(&mut self, mut f: impl FnMut(&mut dyn Observer)) {
        // Reverse order, as the original iterates rbegin..rend.
        for slot in self.observers.iter_mut().rev() {
            if let Some(obs) = slot { f(obs.as_mut()); }
        }
    }
    pub fn notify_add(&mut self, id: usize) { self.for_each(|o| o.add(id)); }
    pub fn notify_add_many(&mut self, ids: &[usize]) {
        self.for_each(|o| o.add_many(ids));
    }
    pub fn notify_erase(&mut self, id: usize) { self.for_each(|o| o.erase(id)); }
    pub fn notify_erase_many(&mut self, ids: &[usize]) {
        self.for_each(|o| o.erase_many(ids));
    }
    /// Notify clear; observers returning ImmediateDetach are detached.
    pub fn notify_clear(&mut self) {
        for slot in self.observers.iter_mut() {
            let detach = match slot {
                Some(obs) => obs.clear().is_err(),
                None => false,
            };
            if detach { *slot = None; }
        }
    }
    /// Notify build (container rebuilt with the given live ids).
    pub fn notify_build(&mut self, max_id: i32, live_ids: &[usize]) {
        for slot in self.observers.iter_mut() {
            let detach = match slot {
                Some(obs) => obs.build(max_id, live_ids).is_err(),
                None => false,
            };
            if detach { *slot = None; }
        }
    }
    /// First live id / iteration helpers over a plain live-id list,
    /// mirroring the container queries observers make in `build`.
    pub fn first(live_ids: &[usize]) -> Option<usize> { live_ids.first().copied() }
    pub fn max_id(live_ids: &[usize]) -> i32 {
        live_ids.iter().max().map(|&i| i as i32).unwrap_or(-1)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    struct Recorder(Rc<RefCell<Vec<String>>>);
    impl Observer for Recorder {
        fn add(&mut self, id: usize) { self.0.borrow_mut().push(format!("add{id}")); }
        fn erase(&mut self, id: usize) { self.0.borrow_mut().push(format!("erase{id}")); }
        fn clear(&mut self) -> Result<(), ImmediateDetach> {
            self.0.borrow_mut().push("clear".into());
            Ok(())
        }
        fn build(&mut self, max_id: i32, live: &[usize]) -> Result<(), ImmediateDetach> {
            self.0.borrow_mut().push(format!("build{max_id}:{}", live.len()));
            Ok(())
        }
    }
    struct Fragile;
    impl Observer for Fragile {} // clear/build detach immediately
    #[test]
    fn notify_and_detach() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut n = AlterationNotifier::new();
        let h = n.attach(Box::new(Recorder(log.clone())));
        let fragile = n.attach(Box::new(Fragile));
        n.notify_add(1);
        n.notify_add_many(&[2, 3]);
        n.notify_erase(2);
        assert_eq!(*log.borrow(), vec!["add1", "add2", "add3", "erase2"]);
        n.notify_build(5, &[0, 1, 4]);
        assert!(!n.attached(fragile)); // ImmediateDetach honoured
        assert!(n.attached(h));
        n.lock();
        n.detach(h);
        assert!(n.attached(h)); // deferred while locked
        n.unlock();
        assert!(!n.attached(h));
        assert_eq!(AlterationNotifier::max_id(&[0, 4]), 4);
        assert_eq!(AlterationNotifier::max_id(&[]), -1);
        let h2 = n.attach(Box::new(Recorder(log.clone())));
        n.notify_clear();
        assert!(n.attached(h2));
        assert_eq!(log.borrow().last().unwrap(), "clear");
    }
}
