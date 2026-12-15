//! Rust port of upstream Blender file `source/blender/blenlib/intern/lazy_threading.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/lazy_threading.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 56;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Lazy threading: work stays on one thread until a task signals it is
//! about to run long, letting schedulers move waiting tasks elsewhere.
//! Receivers form a thread-local stack; isolation pushes a fresh list so
//! hints do not propagate through task isolation (deadlock avoidance).

use std::cell::RefCell;
use std::rc::Rc;

type HintFn = Rc<dyn Fn()>;

thread_local! {
    /// Stack of receiver lists; always at least one list (upstream keeps a
    /// raw stack so it can outlive leak checks — not needed in Rust).
    static HINT_RECEIVERS: RefCell<Vec<Vec<HintFn>>> = RefCell::new(vec![Vec::new()]);
}

/// Tell schedulers on this thread that a long computation is starting.
pub fn send_hint() {
    // Clone the list first: a receiver may itself send hints / register.
    let fns: Vec<HintFn> = HINT_RECEIVERS.with(|r| r.borrow().last().cloned().unwrap_or_default());
    for f in fns {
        f();
    }
}

/// Stack-allocated receiver; the callback runs on `send_hint` until dropped.
/// Upstream requires the referenced function to outlive the receiver; here
/// it is reference-counted instead.
pub struct HintReceiver {
    active: bool,
}
impl HintReceiver {
    pub fn new<F: Fn() + 'static>(f: F) -> Self {
        HINT_RECEIVERS.with(|r| r.borrow_mut().last_mut().unwrap().push(Rc::new(f)));
        Self { active: true }
    }
}
impl Drop for HintReceiver {
    fn drop(&mut self) {
        if self.active {
            HINT_RECEIVERS.with(|r| {
                if let Some(list) = r.borrow_mut().last_mut() {
                    list.pop();
                }
            });
        }
    }
}

/// Blocks hint propagation for its lifetime (task isolation boundary).
pub struct ReceiverIsolation {
    _private: (),
}
impl ReceiverIsolation {
    pub fn new() -> Self {
        HINT_RECEIVERS.with(|r| r.borrow_mut().push(Vec::new()));
        Self { _private: () }
    }
}
impl Default for ReceiverIsolation {
    fn default() -> Self { Self::new() }
}
impl Drop for ReceiverIsolation {
    fn drop(&mut self) {
        HINT_RECEIVERS.with(|r| {
            let mut stack = r.borrow_mut();
            debug_assert!(stack.last().map(|l| l.is_empty()).unwrap_or(true));
            stack.pop();
            if stack.is_empty() {
                stack.push(Vec::new());
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    #[test]
    fn hint_and_isolation() {
        let hits = Rc::new(Cell::new(0));
        let h = hits.clone();
        let _recv = HintReceiver::new(move || h.set(h.get() + 1));
        send_hint();
        assert_eq!(hits.get(), 1);
        {
            let _iso = ReceiverIsolation::new();
            send_hint();
            assert_eq!(hits.get(), 1);
        }
        send_hint();
        assert_eq!(hits.get(), 2);
    }
}
