//! Rust port of upstream Blender file `source/blender/blenlib/BLI_linklist_lockfree.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_linklist_lockfree.hh";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

//! Lock-free singly linked list declarations (`LockfreeLinkList` /
//! `LockfreeLinkNode`, Valois queue with a permanent dummy head).
//! The implementation is in `intern/BLI_linklist_lockfree.cc`;
//! this port provides the same node/list shape over atomics so the
//! header is usable on its own. Nodes are caller-owned upstream;
//! here payloads are boxed and freed by `free`/`clear` callbacks.

use std::sync::atomic::{AtomicPtr, Ordering};

/// List node (`LockfreeLinkNode`); subclassing upstream = payload `T`.
pub struct LockfreeLinkNode<T> {
    pub next: AtomicPtr<LockfreeLinkNode<T>>,
    pub data: Option<T>,
}

/// Lock-free list with dummy head (`LockfreeLinkList`).
pub struct LockfreeLinkList<T> {
    dummy: Box<LockfreeLinkNode<T>>,
    head: AtomicPtr<LockfreeLinkNode<T>>,
    tail: AtomicPtr<LockfreeLinkNode<T>>,
}

// SAFETY: all shared state is atomic pointers; payloads move between
// threads only through the atomic link publication in `insert`.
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
        Self {
            dummy,
            head: AtomicPtr::new(p),
            tail: AtomicPtr::new(p),
        }
    }
    /// `BLI_linklist_lockfree_insert` (append at tail).
    pub fn insert(&self, data: T) {
        let node = Box::into_raw(Box::new(LockfreeLinkNode {
            next: AtomicPtr::new(std::ptr::null_mut()),
            data: Some(data),
        }));
        loop {
            let tail = self.tail.load(Ordering::Acquire);
            // SAFETY: tail is the dummy or a published node, never freed
            // while the list lives (free/clear need &mut self).
            let tail_next = unsafe { (*tail).next.load(Ordering::Acquire) };
            if tail_next.is_null() {
                // SAFETY: as above; CAS publishes `node`.
                if unsafe {
                    (*tail)
                        .next
                        .compare_exchange(tail_next, node, Ordering::AcqRel, Ordering::Acquire)
                        .is_ok()
                } {
                    let _ = self.tail.compare_exchange(
                        tail,
                        node,
                        Ordering::AcqRel,
                        Ordering::Acquire,
                    );
                    return;
                }
            } else {
                let _ = self.tail.compare_exchange(
                    tail,
                    tail_next,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                );
            }
        }
    }
    /// First user node (`BLI_linklist_lockfree_begin`); iterate via
    /// `next`. Only valid while no `free`/`clear` runs.
    pub fn begin(&self) -> *const LockfreeLinkNode<T> {
        // SAFETY: head is the dummy node owned by self.
        unsafe { (*self.head.load(Ordering::Acquire)).next.load(Ordering::Acquire) }
    }
    /// Snapshot of payloads in insertion order (safe convenience).
    pub fn iter_snapshot(&self) -> Vec<&T> {
        let mut out = Vec::new();
        let mut cur = self.begin();
        while !cur.is_null() {
            // SAFETY: nodes stay alive until &mut free/clear/drop.
            unsafe {
                if let Some(d) = &(*cur).data {
                    out.push(d);
                }
                cur = (*cur).next.load(Ordering::Acquire);
            }
        }
        out
    }
    /// `BLI_linklist_lockfree_free` + re-init (`..._clear`): run
    /// `free_func` on each payload and release all nodes.
    pub fn clear(&mut self, mut free_func: impl FnMut(T)) {
        let mut cur = self.begin() as *mut LockfreeLinkNode<T>;
        while !cur.is_null() {
            // SAFETY: exclusive &mut access; each node freed once.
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
    fn insert_and_clear() {
        let mut list = LockfreeLinkList::new();
        list.insert(1);
        list.insert(2);
        assert_eq!(list.iter_snapshot(), vec![&1, &2]);
        let mut freed = Vec::new();
        list.clear(|v| freed.push(v));
        assert_eq!(freed, vec![1, 2]);
        assert!(list.begin().is_null());
    }
}
