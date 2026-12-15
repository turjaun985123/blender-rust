//! Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_linklist_lockfree.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_linklist_lockfree.cc";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written";

//! Valois lock-free queue implementation (`BLI_linklist_lockfree_*`):
//! dummy head node, CAS append at the tail, helping advance a stale
//! tail. Same algorithm as upstream, over `AtomicPtr`; payloads are
//! boxed nodes freed by `free`/`clear` (upstream: caller callback).

use std::sync::atomic::{AtomicPtr, Ordering};

pub struct LockfreeLinkNode<T> {
    pub next: AtomicPtr<LockfreeLinkNode<T>>,
    pub data: Option<T>,
}

pub struct LockfreeLinkList<T> {
    dummy: Box<LockfreeLinkNode<T>>,
    head: AtomicPtr<LockfreeLinkNode<T>>,
    tail: AtomicPtr<LockfreeLinkNode<T>>,
}
// SAFETY: shared state is atomic pointers only; see header port.
unsafe impl<T: Send> Send for LockfreeLinkList<T> {}
unsafe impl<T: Send> Sync for LockfreeLinkList<T> {}

impl<T> LockfreeLinkList<T> {
    /// `BLI_linklist_lockfree_init`.
    pub fn new() -> Self {
        let mut dummy = Box::new(LockfreeLinkNode {
            next: AtomicPtr::new(std::ptr::null_mut()),
            data: None,
        });
        let p = &mut *dummy as *mut _;
        Self { dummy, head: AtomicPtr::new(p), tail: AtomicPtr::new(p) }
    }
    /// `BLI_linklist_lockfree_insert`.
    pub fn insert(&self, data: T) {
        let node = Box::into_raw(Box::new(LockfreeLinkNode {
            next: AtomicPtr::new(std::ptr::null_mut()),
            data: Some(data),
        }));
        loop {
            let tail = self.tail.load(Ordering::Acquire);
            // SAFETY: tail is dummy/published node, alive while list is.
            let tail_next = unsafe { (*tail).next.load(Ordering::Acquire) };
            if tail_next.is_null() {
                // SAFETY: as above; successful CAS links the new node.
                let linked = unsafe {
                    (*tail)
                        .next
                        .compare_exchange(tail_next, node, Ordering::AcqRel, Ordering::Acquire)
                        .is_ok()
                };
                if linked {
                    let _ = self
                        .tail
                        .compare_exchange(tail, node, Ordering::AcqRel, Ordering::Acquire);
                    return;
                }
            } else {
                // Help advance the stale tail, then retry.
                let _ = self
                    .tail
                    .compare_exchange(tail, tail_next, Ordering::AcqRel, Ordering::Acquire);
            }
        }
    }
    /// `BLI_linklist_lockfree_begin`.
    pub fn begin(&self) -> *const LockfreeLinkNode<T> {
        // SAFETY: head is the owned dummy node.
        unsafe { (*self.head.load(Ordering::Acquire)).next.load(Ordering::Acquire) }
    }
    pub fn iter_snapshot(&self) -> Vec<&T> {
        let mut out = Vec::new();
        let mut cur = self.begin();
        while !cur.is_null() {
            // SAFETY: nodes live until &mut free/clear/drop.
            unsafe {
                if let Some(d) = &(*cur).data {
                    out.push(d);
                }
                cur = (*cur).next.load(Ordering::Acquire);
            }
        }
        out
    }
    /// `BLI_linklist_lockfree_free` (callback per payload).
    pub fn free(&mut self, mut free_func: impl FnMut(T)) {
        let mut cur = self.begin() as *mut LockfreeLinkNode<T>;
        while !cur.is_null() {
            // SAFETY: &mut exclusivity; each node reclaimed once.
            unsafe {
                let next = (*cur).next.load(Ordering::Relaxed);
                let mut node = Box::from_raw(cur);
                if let Some(d) = node.data.take() {
                    free_func(d);
                }
                cur = next;
            }
        }
        self.dummy.next.store(std::ptr::null_mut(), Ordering::Relaxed);
    }
    /// `BLI_linklist_lockfree_clear`: free, then re-init head/tail.
    pub fn clear(&mut self, free_func: impl FnMut(T)) {
        self.free(free_func);
        let p = &mut *self.dummy as *mut _;
        self.head.store(p, Ordering::Relaxed);
        self.tail.store(p, Ordering::Relaxed);
    }
}
impl<T> Default for LockfreeLinkList<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T> Drop for LockfreeLinkList<T> {
    fn drop(&mut self) {
        self.clear(drop);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn concurrent_inserts_all_land() {
        let list = LockfreeLinkList::new();
        std::thread::scope(|s| {
            for t in 0..4 {
                let list = &list;
                s.spawn(move || {
                    for i in 0..50 {
                        list.insert(t * 50 + i);
                    }
                });
            }
        });
        let mut got: Vec<i32> = list.iter_snapshot().into_iter().copied().collect();
        got.sort_unstable();
        assert_eq!(got, (0..200).collect::<Vec<_>>());
    }
}
