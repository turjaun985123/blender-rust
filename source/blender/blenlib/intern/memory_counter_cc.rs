//! Rust port of upstream Blender file `source/blender/blenlib/intern/memory_counter.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/memory_counter.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 49;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Memory counting that avoids double-counting shared data.
use std::collections::HashSet;
use std::rc::{Rc, Weak};

/// Identity token for shared data (upstream `ImplicitSharingInfo`).
pub type SharingInfo = Rc<()>;
pub type WeakSharingInfo = Weak<()>;

#[derive(Default)]
pub struct MemoryCount {
    /// Rough lower-bound total of counted bytes.
    pub total_bytes: i64,
    pub handled_shared_data: HashSet<usize>,
    weak_refs: Vec<WeakSharingInfo>,
}
impl MemoryCount {
    pub fn reset(&mut self) { *self = Self::default(); }
}
/// Counts into a [`MemoryCount`]; non-copyable/non-movable upstream, here it
/// simply borrows the count mutably.
pub struct MemoryCounter<'a> { count: &'a mut MemoryCount }
impl<'a> MemoryCounter<'a> {
    pub fn new(count: &'a mut MemoryCount) -> Self { Self { count } }
    /// Add uniquely-owned bytes.
    pub fn add(&mut self, bytes: i64) { self.count.total_bytes += bytes; }
    /// Add potentially shared data; `count_fn` runs only the first time this
    /// sharing info is seen. `None` means uniquely owned.
    pub fn add_shared(&mut self, sharing_info: Option<&SharingInfo>,
                      count_fn: impl FnOnce(&mut MemoryCounter)) {
        match sharing_info {
            None => count_fn(self),
            Some(info) => {
                let id = Rc::as_ptr(info) as usize;
                if !self.count.handled_shared_data.insert(id) { return; }
                self.count.weak_refs.push(Rc::downgrade(info));
                count_fn(self);
            }
        }
    }
    pub fn add_shared_bytes(&mut self, sharing_info: Option<&SharingInfo>, bytes: i64) {
        self.add_shared(sharing_info, |m| m.add(bytes));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn shared_counted_once() {
        let mut count = MemoryCount::default();
        let info: SharingInfo = Rc::new(());
        {
            let mut c = MemoryCounter::new(&mut count);
            c.add(10);
            c.add_shared_bytes(Some(&info), 100);
            c.add_shared_bytes(Some(&info), 100);
            c.add_shared_bytes(None, 5);
        }
        assert_eq!(count.total_bytes, 115);
        count.reset();
        assert_eq!(count.total_bytes, 0);
    }
}
