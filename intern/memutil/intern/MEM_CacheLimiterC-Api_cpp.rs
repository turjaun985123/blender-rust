//! Conversion of upstream Blender file `intern/memutil/intern/MEM_CacheLimiterC-Api.cpp`.
//!
//! Implementation of the cache-limiter C-API. Two layers, as in the
//! original:
//! - the global limit state (maximum, default 32 MiB, and disabled flag);
//! - `MEM_CacheLimiterCClass`, which wraps the generic limiter over
//!   `MEM_CacheLimiterHandleCClass` entries. Each entry pairs the caller's
//!   `void *` data with a back-pointer to its owner and its node in the
//!   owner's entry list; destroying an entry runs the caller's data
//!   destructor and unlinks the node. Deleting the limiter nulls every
//!   entry's data first, so managed objects are *not* destructed.
//!
//! Safe-Rust model: `void *` data is an opaque [`DataId`] token, handles
//! are ids, the entry list is a `Vec<HandleId>` in insertion order, and
//! the queue/eviction algorithms duplicate the generic limiter's logic
//! (each converted file is self-contained). Free functions keep the exact
//! C names; `Option<&mut _>` parameters play the role of possibly-null
//! pointers (the original would crash on null for most of them; here they
//! are no-ops returning zero/`None`).

#![allow(non_snake_case)]

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub const ORIGINAL_PATH: &str = "intern/memutil/intern/MEM_CacheLimiterC-Api.cpp";
pub const ORIGINAL_LINES: u32 = 218;
pub const STATUS: &str =
    "written-partial: extern \"C\" raw-pointer FFI surface modelled as safe id-based API";

/// Opaque token for a managed `void *` data object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DataId(pub u64);

/// Opaque handle to one managed object (`MEM_CacheLimiterHandleC *`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HandleId(pub u64);

/// Removes data from memory.
pub type DestructFunc = fn(DataId);
/// Measures stored data element size, in bytes.
pub type DataSizeFunc = fn(DataId) -> usize;
/// Measures priority of an item when freeing memory (smaller frees first);
/// receives the default priority as second argument.
pub type ItemPriorityFunc = fn(DataId, i32) -> i32;
/// Checks whether an item could be destroyed.
pub type ItemDestroyableFunc = fn(DataId) -> bool;
/// Stand-in for guardedalloc's `MEM_get_memory_in_use()`.
pub type MemoryInUseFunc = fn() -> usize;

// ---------------------------------------------------------------------------
// Global limit state (`is_disabled`, `get_max()`).
// ---------------------------------------------------------------------------

/// Default maximum: 32 MiB.
pub const DEFAULT_MAXIMUM: usize = 32 * 1024 * 1024;

static MAXIMUM: AtomicUsize = AtomicUsize::new(DEFAULT_MAXIMUM);
static DISABLED: AtomicBool = AtomicBool::new(false);

pub fn MEM_CacheLimiter_set_maximum(maximum: usize) {
    MAXIMUM.store(maximum, Ordering::Relaxed);
}

pub fn MEM_CacheLimiter_get_maximum() -> usize {
    MAXIMUM.load(Ordering::Relaxed)
}

pub fn MEM_CacheLimiter_set_disabled(disabled: bool) {
    DISABLED.store(disabled, Ordering::Relaxed);
}

pub fn MEM_CacheLimiter_is_disabled() -> bool {
    DISABLED.load(Ordering::Relaxed)
}

// ---------------------------------------------------------------------------
// Entry (`MEM_CacheLimiterHandleCClass`) and limiter (`MEM_CacheLimiterCClass`
// plus the generic queue it wraps).
// ---------------------------------------------------------------------------

#[derive(Debug)]
struct Handle {
    id: HandleId,
    /// `None` after the data was destructed or nulled by limiter deletion.
    data: Option<DataId>,
    refcount: i32,
    /// Index in the limiter queue; meaningless once unmanaged.
    pos: usize,
    /// Whether the handle is still in the queue (not unmanaged/evicted).
    managed: bool,
}

impl Handle {
    fn can_destroy(&self) -> bool {
        self.data.is_none() || self.refcount == 0
    }
}

/// The C-API limiter object. Dropping it without
/// [`delete_MEM_CacheLimiter`] behaves like deleting it: managed data is
/// left untouched (destructors are not called).
#[derive(Debug)]
pub struct MemCacheLimiterCClass {
    data_destructor: DestructFunc,
    data_size_func: Option<DataSizeFunc>,
    item_priority_func: Option<ItemPriorityFunc>,
    item_destroyable_func: Option<ItemDestroyableFunc>,
    memory_in_use_func: Option<MemoryInUseFunc>,
    /// Eviction queue of handle ids, least-recently-touched first.
    queue: Vec<HandleId>,
    /// All entries ever inserted and not yet destructed, in insertion
    /// order (the `cclass_list`). Unmanaged entries stay listed, exactly
    /// as in the original.
    cclass_list: Vec<HandleId>,
    handles: Vec<Handle>,
    next_id: u64,
}

impl MemCacheLimiterCClass {
    pub fn new(data_destructor: DestructFunc, data_size: Option<DataSizeFunc>) -> Self {
        Self {
            data_destructor,
            data_size_func: data_size,
            item_priority_func: None,
            item_destroyable_func: None,
            memory_in_use_func: None,
            queue: Vec::new(),
            cclass_list: Vec::new(),
            handles: Vec::new(),
            next_id: 0,
        }
    }

    /// Install the stand-in for `MEM_get_memory_in_use()`.
    pub fn set_memory_in_use_func(&mut self, func: Option<MemoryInUseFunc>) {
        self.memory_in_use_func = func;
    }

    fn handle(&self, id: HandleId) -> Option<&Handle> {
        self.handles.iter().find(|h| h.id == id)
    }

    fn handle_mut(&mut self, id: HandleId) -> Option<&mut Handle> {
        self.handles.iter_mut().find(|h| h.id == id)
    }

    /// Manage `data`: create the entry, append it to the entry list, and
    /// insert its handle at the tail of the eviction queue.
    pub fn insert(&mut self, data: DataId) -> HandleId {
        let id = HandleId(self.next_id);
        self.next_id += 1;
        let pos = self.queue.len();
        self.handles.push(Handle {
            id,
            data: Some(data),
            refcount: 0,
            pos,
            managed: true,
        });
        self.cclass_list.push(id);
        self.queue.push(id);
        id
    }

    /// `destruct(data, it)`: run the caller's destructor and unlink the
    /// entry from the entry list.
    fn destruct(&mut self, id: HandleId) {
        if let Some(data) = self.handle_mut(id).and_then(|h| h.data.take()) {
            (self.data_destructor)(data);
        }
        self.cclass_list.retain(|&listed| listed != id);
    }

    /// Remove a handle from the queue by swapping the back element into
    /// its slot (the generic limiter's `unmanage` shuffle).
    fn remove_from_queue(&mut self, id: HandleId) {
        let Some(pos) = self.queue.iter().position(|&queued| queued == id) else {
            return;
        };
        let last = self.queue.len() - 1;
        self.queue.swap(pos, last);
        self.queue.pop();
        if pos < self.queue.len() {
            let moved = self.queue[pos];
            if let Some(handle) = self.handle_mut(moved) {
                handle.pos = pos;
            }
        }
        if let Some(handle) = self.handle_mut(id) {
            handle.managed = false;
        }
    }

    /// Stop managing the object without deleting it: the handle leaves
    /// the queue, the entry stays in the entry list, and the data token
    /// is returned to the caller. (In the original the entry object
    /// likewise survives in the list until limiter deletion.)
    pub fn unmanage(&mut self, id: HandleId) -> Option<DataId> {
        let data = self.handle(id).filter(|h| h.managed)?.data;
        self.remove_from_queue(id);
        data
    }

    /// Raise priority: move to the tail of the deletion chain, unless a
    /// custom priority callback makes queue order irrelevant. Reproduces
    /// the original shuffle (back element takes the touched slot).
    pub fn touch(&mut self, id: HandleId) {
        if self.item_priority_func.is_some() {
            return;
        }
        let Some(pos) = self.queue.iter().position(|&queued| queued == id) else {
            return;
        };
        let last = self.queue.len() - 1;
        self.queue.swap(pos, last);
        let touched = self.queue.pop().expect("queue non-empty");
        if pos < self.queue.len() {
            let moved = self.queue[pos];
            if let Some(handle) = self.handle_mut(moved) {
                handle.pos = pos;
            }
        }
        if let Some(handle) = self.handle_mut(touched) {
            handle.pos = self.queue.len();
        }
        self.queue.push(touched);
    }

    pub fn ref_handle(&mut self, id: HandleId) {
        if let Some(handle) = self.handle_mut(id) {
            handle.refcount += 1;
        }
    }

    pub fn unref_handle(&mut self, id: HandleId) {
        if let Some(handle) = self.handle_mut(id) {
            handle.refcount -= 1;
        }
    }

    pub fn get_refcount(&self, id: HandleId) -> i32 {
        self.handle(id).map_or(0, |h| h.refcount)
    }

    pub fn get(&self, id: HandleId) -> Option<DataId> {
        self.handle(id).and_then(|h| h.data)
    }

    pub fn set_item_priority_func(&mut self, func: Option<ItemPriorityFunc>) {
        self.item_priority_func = func;
    }

    pub fn set_item_destroyable_func(&mut self, func: Option<ItemDestroyableFunc>) {
        self.item_destroyable_func = func;
    }

    fn global_memory_in_use(&self) -> usize {
        self.memory_in_use_func.map_or(0, |f| f())
    }

    pub fn get_memory_in_use(&self) -> usize {
        match self.data_size_func {
            Some(size_of) => self
                .queue
                .iter()
                .filter_map(|&id| self.handle(id).and_then(|h| h.data))
                .map(size_of)
                .sum(),
            None => self.global_memory_in_use(),
        }
    }

    fn can_destroy_element(&self, id: HandleId) -> bool {
        let Some(handle) = self.handle(id) else {
            return false;
        };
        if !handle.can_destroy() {
            return false;
        }
        if let (Some(check), Some(data)) = (self.item_destroyable_func, handle.data) {
            if !check(data) {
                return false;
            }
        }
        true
    }

    /// Least-priority destroyable queue index: first destroyable without
    /// a priority callback; smallest callback-adjusted priority with one
    /// (default priority `-(queue_len - index - 1)`, ties keep earlier).
    fn least_priority_destroyable_index(&self) -> Option<usize> {
        if self.queue.is_empty() {
            return None;
        }
        match self.item_priority_func {
            None => self
                .queue
                .iter()
                .position(|&id| self.can_destroy_element(id)),
            Some(priority_of) => {
                let mut best: Option<usize> = None;
                let mut best_priority: i32 = 0;
                for (i, &id) in self.queue.iter().enumerate() {
                    if !self.can_destroy_element(id) {
                        continue;
                    }
                    let Some(data) = self.handle(id).and_then(|h| h.data) else {
                        continue;
                    };
                    let default_priority = -((self.queue.len() as i32) - (i as i32) - 1);
                    let priority = priority_of(data, default_priority);
                    if best.is_none() || priority < best_priority {
                        best_priority = priority;
                        best = Some(i);
                    }
                }
                best
            }
        }
    }

    /// Destroy one element if possible: run the data destructor, unlink
    /// the entry, and remove the handle from the queue.
    fn destroy_if_possible(&mut self, id: HandleId) -> bool {
        match self.handle(id) {
            Some(handle) if handle.managed && handle.can_destroy() => {}
            _ => return false,
        }
        self.destruct(id);
        self.remove_from_queue(id);
        true
    }

    /// Free objects until the global memory constraints are satisfied.
    /// Returns evicted handle ids in order (the C function returns void).
    pub fn enforce_limits(&mut self) -> Vec<HandleId> {
        self.enforce_limits_with(
            MEM_CacheLimiter_get_maximum(),
            MEM_CacheLimiter_is_disabled(),
        )
    }

    /// [`MemCacheLimiterCClass::enforce_limits`] with explicit limit
    /// state, for callers that must not touch the globals.
    pub fn enforce_limits_with(&mut self, maximum: usize, disabled: bool) -> Vec<HandleId> {
        let mut evicted = Vec::new();
        if disabled || maximum == 0 {
            return evicted;
        }
        let mut mem_in_use = self.get_memory_in_use();
        if mem_in_use <= maximum {
            return evicted;
        }
        while !self.queue.is_empty() && mem_in_use > maximum {
            let Some(index) = self.least_priority_destroyable_index() else {
                break;
            };
            let id = self.queue[index];
            let cur_size = match self.data_size_func {
                Some(size_of) => self
                    .handle(id)
                    .and_then(|h| h.data)
                    .map_or(0, size_of),
                None => mem_in_use,
            };
            if self.destroy_if_possible(id) {
                evicted.push(id);
                if self.data_size_func.is_some() {
                    mem_in_use = mem_in_use.saturating_sub(cur_size);
                } else {
                    let now = self.global_memory_in_use();
                    mem_in_use = mem_in_use.saturating_sub(cur_size.saturating_sub(now));
                }
            } else {
                break;
            }
        }
        evicted
    }

    /// Number of handles currently in the eviction queue.
    pub fn queue_len(&self) -> usize {
        self.queue.len()
    }

    /// Queue order snapshot, least-recently-touched first.
    pub fn queue_order(&self) -> Vec<HandleId> {
        self.queue.clone()
    }

    /// Entries still in the entry list (managed plus unmanaged, minus
    /// destructed), in insertion order.
    pub fn listed_entries(&self) -> Vec<HandleId> {
        self.cclass_list.clone()
    }

    /// Limiter deletion (`~MEM_CacheLimiterCClass`): null every entry's
    /// data so no destructor runs, and return the surviving data tokens
    /// so the caller can reclaim the untouched managed objects.
    pub fn delete(mut self) -> Vec<DataId> {
        let mut surviving = Vec::new();
        for &id in &self.cclass_list.clone() {
            if let Some(data) = self.handle_mut(id).and_then(|h| h.data.take()) {
                surviving.push(data);
            }
        }
        surviving
    }
}

// ---------------------------------------------------------------------------
// The C functions. `Option<&mut _>` is the possibly-null `This` pointer.
// ---------------------------------------------------------------------------

/// `new_MEM_CacheLimiter`.
pub fn new_MEM_CacheLimiter(
    data_destructor: DestructFunc,
    data_size: Option<DataSizeFunc>,
) -> Box<MemCacheLimiterCClass> {
    Box::new(MemCacheLimiterCClass::new(data_destructor, data_size))
}

/// `delete_MEM_CacheLimiter`: frees the limiter, does not touch managed
/// objects; returns their tokens for reclaiming.
pub fn delete_MEM_CacheLimiter(limiter: Box<MemCacheLimiterCClass>) -> Vec<DataId> {
    limiter.delete()
}

/// `MEM_CacheLimiter_insert`.
pub fn MEM_CacheLimiter_insert(
    limiter: Option<&mut MemCacheLimiterCClass>,
    data: DataId,
) -> Option<HandleId> {
    limiter.map(|limiter| limiter.insert(data))
}

/// `MEM_CacheLimiter_enforce_limits`.
pub fn MEM_CacheLimiter_enforce_limits(limiter: Option<&mut MemCacheLimiterCClass>) {
    if let Some(limiter) = limiter {
        limiter.enforce_limits();
    }
}

/// `MEM_CacheLimiter_unmanage`: does not delete the managed object.
pub fn MEM_CacheLimiter_unmanage(
    limiter: Option<&mut MemCacheLimiterCClass>,
    handle: HandleId,
) -> Option<DataId> {
    limiter.and_then(|limiter| limiter.unmanage(handle))
}

/// `MEM_CacheLimiter_touch`.
pub fn MEM_CacheLimiter_touch(limiter: Option<&mut MemCacheLimiterCClass>, handle: HandleId) {
    if let Some(limiter) = limiter {
        limiter.touch(handle);
    }
}

/// `MEM_CacheLimiter_ref`.
pub fn MEM_CacheLimiter_ref(limiter: Option<&mut MemCacheLimiterCClass>, handle: HandleId) {
    if let Some(limiter) = limiter {
        limiter.ref_handle(handle);
    }
}

/// `MEM_CacheLimiter_unref`.
pub fn MEM_CacheLimiter_unref(limiter: Option<&mut MemCacheLimiterCClass>, handle: HandleId) {
    if let Some(limiter) = limiter {
        limiter.unref_handle(handle);
    }
}

/// `MEM_CacheLimiter_get_refcount`.
pub fn MEM_CacheLimiter_get_refcount(
    limiter: Option<&MemCacheLimiterCClass>,
    handle: HandleId,
) -> i32 {
    limiter.map_or(0, |limiter| limiter.get_refcount(handle))
}

/// `MEM_CacheLimiter_get`.
pub fn MEM_CacheLimiter_get(
    limiter: Option<&MemCacheLimiterCClass>,
    handle: HandleId,
) -> Option<DataId> {
    limiter.and_then(|limiter| limiter.get(handle))
}

/// `MEM_CacheLimiter_ItemPriority_Func_set`.
pub fn MEM_CacheLimiter_ItemPriority_Func_set(
    limiter: Option<&mut MemCacheLimiterCClass>,
    item_priority_func: Option<ItemPriorityFunc>,
) {
    if let Some(limiter) = limiter {
        limiter.set_item_priority_func(item_priority_func);
    }
}

/// `MEM_CacheLimiter_ItemDestroyable_Func_set`.
pub fn MEM_CacheLimiter_ItemDestroyable_Func_set(
    limiter: Option<&mut MemCacheLimiterCClass>,
    item_destroyable_func: Option<ItemDestroyableFunc>,
) {
    if let Some(limiter) = limiter {
        limiter.set_item_destroyable_func(item_destroyable_func);
    }
}

/// `MEM_CacheLimiter_get_memory_in_use`.
pub fn MEM_CacheLimiter_get_memory_in_use(limiter: Option<&MemCacheLimiterCClass>) -> usize {
    limiter.map_or(0, |limiter| limiter.get_memory_in_use())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static DESTRUCTED: Mutex<Vec<u64>> = Mutex::new(Vec::new());

    fn record_destruct(data: DataId) {
        DESTRUCTED.lock().expect("lock").push(data.0);
    }

    fn destructed_contains(id: u64) -> bool {
        DESTRUCTED.lock().expect("lock").contains(&id)
    }

    /// Data ids double as byte sizes in these tests.
    fn size_is_id(data: DataId) -> usize {
        data.0 as usize
    }

    #[test]
    fn insert_get_ref_unref_touch_unmanage() {
        let mut limiter = new_MEM_CacheLimiter(record_destruct, Some(size_is_id));
        let a = MEM_CacheLimiter_insert(Some(&mut limiter), DataId(10)).expect("handle");
        let b = MEM_CacheLimiter_insert(Some(&mut limiter), DataId(20)).expect("handle");
        let c = MEM_CacheLimiter_insert(Some(&mut limiter), DataId(30)).expect("handle");
        assert_eq!(MEM_CacheLimiter_get(Some(&limiter), a), Some(DataId(10)));
        assert_eq!(MEM_CacheLimiter_get_memory_in_use(Some(&limiter)), 60);

        MEM_CacheLimiter_ref(Some(&mut limiter), a);
        assert_eq!(MEM_CacheLimiter_get_refcount(Some(&limiter), a), 1);
        MEM_CacheLimiter_unref(Some(&mut limiter), a);
        assert_eq!(MEM_CacheLimiter_get_refcount(Some(&limiter), a), 0);

        MEM_CacheLimiter_touch(Some(&mut limiter), a);
        assert_eq!(limiter.queue_order(), vec![c, b, a]);

        // Unmanage returns the data, does not destruct it, and the entry
        // remains in the entry list.
        let data = MEM_CacheLimiter_unmanage(Some(&mut limiter), b);
        assert_eq!(data, Some(DataId(20)));
        assert!(!destructed_contains(20));
        assert_eq!(limiter.listed_entries(), vec![a, b, c]);
        assert_eq!(limiter.queue_order(), vec![c, a]);
    }

    #[test]
    fn enforce_limits_destructs_oldest_and_unlinks() {
        let mut limiter = MemCacheLimiterCClass::new(record_destruct, Some(size_is_id));
        let a = limiter.insert(DataId(1001));
        let b = limiter.insert(DataId(1002));
        let c = limiter.insert(DataId(1003));
        // Sizes are the ids: total 3006, limit 2005 evicts a then b.
        let evicted = limiter.enforce_limits_with(2005, false);
        assert_eq!(evicted, vec![a, b]);
        assert!(destructed_contains(1001));
        assert!(destructed_contains(1002));
        assert!(!destructed_contains(1003));
        assert_eq!(limiter.queue_order(), vec![c]);
        assert_eq!(limiter.listed_entries(), vec![c]);
        assert_eq!(limiter.get(a), None);
    }

    #[test]
    fn referenced_and_undestroyable_survive_enforcement() {
        fn destroyable(data: DataId) -> bool {
            data.0 != 2002
        }
        let mut limiter = MemCacheLimiterCClass::new(record_destruct, Some(size_is_id));
        let a = limiter.insert(DataId(2001));
        let b = limiter.insert(DataId(2002));
        let c = limiter.insert(DataId(2003));
        limiter.ref_handle(a);
        limiter.set_item_destroyable_func(Some(destroyable));
        // Only c can go.
        assert_eq!(limiter.enforce_limits_with(1, false), vec![c]);
        assert_eq!(limiter.queue_len(), 2);
        assert!(!destructed_contains(2001));
        assert!(!destructed_contains(2002));
        let _ = b;
    }

    #[test]
    fn priority_callback_orders_eviction() {
        fn priority(data: DataId, _default: i32) -> i32 {
            // Smaller id = lower priority = evicted first, regardless of
            // queue position.
            data.0 as i32
        }
        let mut limiter = MemCacheLimiterCClass::new(record_destruct, Some(size_is_id));
        let big = limiter.insert(DataId(3009));
        let small = limiter.insert(DataId(3001));
        limiter.set_item_priority_func(Some(priority));
        assert_eq!(limiter.enforce_limits_with(3009, false), vec![small]);
        assert_eq!(limiter.queue_order(), vec![big]);
    }

    #[test]
    fn delete_limiter_leaves_managed_objects_untouched() {
        let mut limiter = new_MEM_CacheLimiter(record_destruct, Some(size_is_id));
        limiter.insert(DataId(4001));
        let b = limiter.insert(DataId(4002));
        limiter.unmanage(b);
        let surviving = delete_MEM_CacheLimiter(limiter);
        assert_eq!(surviving, vec![DataId(4001), DataId(4002)]);
        assert!(!destructed_contains(4001));
        assert!(!destructed_contains(4002));
    }

    #[test]
    fn null_limiter_is_tolerated() {
        assert_eq!(MEM_CacheLimiter_insert(None, DataId(1)), None);
        assert_eq!(MEM_CacheLimiter_get(None, HandleId(0)), None);
        assert_eq!(MEM_CacheLimiter_get_refcount(None, HandleId(0)), 0);
        assert_eq!(MEM_CacheLimiter_get_memory_in_use(None), 0);
        MEM_CacheLimiter_enforce_limits(None);
        MEM_CacheLimiter_touch(None, HandleId(0));
    }

    #[test]
    fn global_limit_state_roundtrip() {
        // Single test touching the globals; restores defaults afterwards.
        MEM_CacheLimiter_set_maximum(777);
        assert_eq!(MEM_CacheLimiter_get_maximum(), 777);
        MEM_CacheLimiter_set_disabled(true);
        assert!(MEM_CacheLimiter_is_disabled());
        MEM_CacheLimiter_set_maximum(DEFAULT_MAXIMUM);
        MEM_CacheLimiter_set_disabled(false);
        assert_eq!(MEM_CacheLimiter_get_maximum(), 32 * 1024 * 1024);
        assert!(!MEM_CacheLimiter_is_disabled());
    }
}
