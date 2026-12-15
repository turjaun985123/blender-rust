//! Conversion of upstream Blender file `intern/memutil/MEM_CacheLimiter.h`.
//!
//! Generic memory-cache management: managed objects sit in a queue ordered
//! from least to most recently touched; when total memory in use exceeds a
//! global maximum, least-priority destroyable objects are evicted until the
//! limit holds again. Objects with a non-zero reference count are never
//! evicted. C code uses the C-API in `MEM_CacheLimiterC-Api.h` instead.
//!
//! Safe-Rust model: the limiter owns the handles in a `Vec` (the C++
//! `std::vector<Handle*, MEM_Allocator<...>>` queue). Callers hold opaque
//! [`HandleId`]s instead of raw handle pointers; every handle operation of
//! the C++ class (`ref`/`unref`/`get`/`touch`/`unmanage`/...) is a method
//! on the limiter taking an id. Queue-order algorithms — including the
//! swap-with-back removal and the touch shuffle — reproduce the original
//! exactly, quirks included. The element type `T` replaces the C++
//! convention that `T::get_data()` yields the `void *` handed to callbacks:
//! callbacks here receive `&T` directly. `MEM_get_memory_in_use()` (used
//! when no data-size callback is set) is a stand-in callback.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub const ORIGINAL_PATH: &str = "intern/memutil/MEM_CacheLimiter.h";
pub const ORIGINAL_LINES: u32 = 315;
pub const STATUS: &str = "written";

// ---------------------------------------------------------------------------
// Global limit state. Declared here (and in the C-API header) in the
// original; defined in `intern/MEM_CacheLimiterC-Api.cpp` with a default
// maximum of 32 MiB. Each converted file is self-contained, so the state
// lives here too with the same default.
// ---------------------------------------------------------------------------

/// Default global maximum: 32 MiB.
pub const DEFAULT_MAXIMUM: usize = 32 * 1024 * 1024;

static MAXIMUM: AtomicUsize = AtomicUsize::new(DEFAULT_MAXIMUM);
static DISABLED: AtomicBool = AtomicBool::new(false);

/// `MEM_CacheLimiter_set_maximum`: set the global memory ceiling in bytes.
/// Zero disables enforcement (see `enforce_limits`).
pub fn mem_cache_limiter_set_maximum(maximum: usize) {
    MAXIMUM.store(maximum, Ordering::Relaxed);
}

/// `MEM_CacheLimiter_get_maximum`.
pub fn mem_cache_limiter_get_maximum() -> usize {
    MAXIMUM.load(Ordering::Relaxed)
}

/// `MEM_CacheLimiter_set_disabled`: while disabled, `enforce_limits` is a
/// no-op regardless of the maximum.
pub fn mem_cache_limiter_set_disabled(disabled: bool) {
    DISABLED.store(disabled, Ordering::Relaxed);
}

/// `MEM_CacheLimiter_is_disabled`.
pub fn mem_cache_limiter_is_disabled() -> bool {
    DISABLED.load(Ordering::Relaxed)
}

// ---------------------------------------------------------------------------
// Callback types (the C++ member type aliases). Plain function pointers,
// as in the original.
// ---------------------------------------------------------------------------

/// Measures the stored size of one element, in bytes.
pub type DataSizeFunc<T> = fn(&T) -> usize;
/// Adjusts an element's eviction priority. Receives the default priority
/// (`-(queue_len - index - 1)`, so the oldest element starts lowest) and
/// returns the priority to use; the smallest priority is evicted first.
pub type ItemPriorityFunc<T> = fn(&T, i32) -> i32;
/// Reports whether an element may currently be destroyed, on top of the
/// reference-count check.
pub type ItemDestroyableFunc<T> = fn(&T) -> bool;
/// Stand-in for guardedalloc's `MEM_get_memory_in_use()`.
pub type MemoryInUseFunc = fn() -> usize;

/// Opaque reference to a managed element, replacing the raw
/// `MEM_CacheLimiterHandle<T> *` of the original. Ids are never reused
/// within one limiter, so a stale id simply finds nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HandleId(u64);

impl HandleId {
    pub fn raw(self) -> u64 {
        self.0
    }
}

/// One managed element plus its bookkeeping (the C++ handle class).
/// `pos` is the element's current index in the limiter's queue and is
/// maintained by every queue mutation, as in the original.
#[derive(Debug)]
struct Handle<T> {
    id: HandleId,
    data: Option<T>,
    refcount: i32,
    pos: usize,
}

impl<T> Handle<T> {
    /// `can_destroy`: no data, or nobody references the element.
    fn can_destroy(&self) -> bool {
        self.data.is_none() || self.refcount == 0
    }
}

/// The cache limiter (`MEM_CacheLimiter<T>`).
///
/// Dropping the limiter drops every remaining handle and its data, matching
/// the C++ destructor deleting all queued handles. (The C-API wrapper
/// nulls the data first so managed objects survive limiter deletion; see
/// the C-API conversion.)
#[derive(Debug)]
pub struct MemCacheLimiter<T> {
    queue: Vec<Handle<T>>,
    next_id: u64,
    data_size_func: Option<DataSizeFunc<T>>,
    item_priority_func: Option<ItemPriorityFunc<T>>,
    item_destroyable_func: Option<ItemDestroyableFunc<T>>,
    memory_in_use_func: Option<MemoryInUseFunc>,
}

impl<T> MemCacheLimiter<T> {
    /// Create a limiter. `data_size_func` may be `None`, in which case
    /// memory accounting falls back to the global memory-in-use figure.
    ///
    /// Note: the C++ constructor leaves the priority/destroyable callback
    /// members uninitialized; here they start as `None`, which is the
    /// behaviour callers rely on.
    pub fn new(data_size_func: Option<DataSizeFunc<T>>) -> Self {
        Self {
            queue: Vec::new(),
            next_id: 0,
            data_size_func,
            item_priority_func: None,
            item_destroyable_func: None,
            memory_in_use_func: None,
        }
    }

    /// Install the stand-in for `MEM_get_memory_in_use()`, consulted when
    /// no data-size callback is set.
    pub fn set_memory_in_use_func(&mut self, func: Option<MemoryInUseFunc>) {
        self.memory_in_use_func = func;
    }

    pub fn set_item_priority_func(&mut self, func: Option<ItemPriorityFunc<T>>) {
        self.item_priority_func = func;
    }

    pub fn set_item_destroyable_func(&mut self, func: Option<ItemDestroyableFunc<T>>) {
        self.item_destroyable_func = func;
    }

    /// Number of managed elements currently in the queue.
    pub fn len(&self) -> usize {
        self.queue.len()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    /// Queue order snapshot (oldest / least recently touched first).
    pub fn queue_order(&self) -> Vec<HandleId> {
        self.queue.iter().map(|h| h.id).collect()
    }

    fn index_of(&self, id: HandleId) -> Option<usize> {
        self.queue.iter().position(|h| h.id == id)
    }

    /// Manage `elem`, appending it at the tail (most-recent end) of the
    /// queue. Returns the handle id used for all further operations.
    pub fn insert(&mut self, elem: T) -> HandleId {
        let id = HandleId(self.next_id);
        self.next_id += 1;
        let pos = self.queue.len();
        self.queue.push(Handle {
            id,
            data: Some(elem),
            refcount: 0,
            pos,
        });
        id
    }

    /// Stop managing the element and return it without destroying it.
    /// Removal swaps the queue's back element into the freed slot, exactly
    /// like the original (so queue order is not preserved for the swapped
    /// element). Returns `None` for an unknown or already-removed id, or
    /// if the data was already destroyed.
    pub fn unmanage(&mut self, id: HandleId) -> Option<T> {
        let pos = self.index_of(id)?;
        let handle = self.remove_at(pos);
        handle.data
    }

    /// Swap-with-back removal shared by `unmanage` and eviction; keeps the
    /// moved element's `pos` up to date.
    fn remove_at(&mut self, pos: usize) -> Handle<T> {
        let last = self.queue.len() - 1;
        self.queue.swap(pos, last);
        let handle = self.queue.pop().expect("queue non-empty");
        if pos < self.queue.len() {
            self.queue[pos].pos = pos;
        }
        handle
    }

    /// Increment the reference count. Referenced elements are never
    /// evicted. Returns the new count, or `None` for an unknown id.
    pub fn ref_handle(&mut self, id: HandleId) -> Option<i32> {
        let handle = self.queue.iter_mut().find(|h| h.id == id)?;
        handle.refcount += 1;
        Some(handle.refcount)
    }

    /// Decrement the reference count (may go negative, as in the original;
    /// only exactly-zero counts as unreferenced for `can_destroy` when
    /// data is present... note `can_destroy` tests `!refcount`).
    pub fn unref_handle(&mut self, id: HandleId) -> Option<i32> {
        let handle = self.queue.iter_mut().find(|h| h.id == id)?;
        handle.refcount -= 1;
        Some(handle.refcount)
    }

    pub fn get_refcount(&self, id: HandleId) -> Option<i32> {
        self.queue.iter().find(|h| h.id == id).map(|h| h.refcount)
    }

    /// Borrow the managed element, if still present.
    pub fn get(&self, id: HandleId) -> Option<&T> {
        self.queue
            .iter()
            .find(|h| h.id == id)
            .and_then(|h| h.data.as_ref())
    }

    pub fn get_mut(&mut self, id: HandleId) -> Option<&mut T> {
        self.queue
            .iter_mut()
            .find(|h| h.id == id)
            .and_then(|h| h.data.as_mut())
    }

    /// Whether the element could be destroyed right now (handle-level
    /// check only; the destroyable callback is consulted during eviction).
    pub fn can_destroy(&self, id: HandleId) -> bool {
        self.queue
            .iter()
            .find(|h| h.id == id)
            .is_some_and(|h| h.can_destroy())
    }

    /// Destroy the element if possible and unmanage its handle, returning
    /// whether destruction happened. The destroyed value is dropped.
    pub fn destroy_if_possible(&mut self, id: HandleId) -> bool {
        let Some(pos) = self.index_of(id) else {
            return false;
        };
        if !self.queue[pos].can_destroy() {
            return false;
        }
        let mut handle = self.remove_at(pos);
        handle.data = None; // delete data
        true
    }

    /// Raise the element's priority: move it to the tail of the deletion
    /// chain. No-op when a custom priority callback is installed (the
    /// queue is scanned fully anyway), and for unknown ids.
    ///
    /// Reproduces the original shuffle faithfully: the back element moves
    /// into the touched element's slot, then the touched element is pushed
    /// at the back — so touching also demotes whatever was last.
    pub fn touch(&mut self, id: HandleId) {
        if self.item_priority_func.is_some() {
            return;
        }
        let Some(pos) = self.index_of(id) else {
            return;
        };
        let last = self.queue.len() - 1;
        self.queue.swap(pos, last);
        let mut handle = self.queue.pop().expect("queue non-empty");
        if pos < self.queue.len() {
            self.queue[pos].pos = pos;
        }
        handle.pos = self.queue.len();
        self.queue.push(handle);
    }

    fn global_memory_in_use(&self) -> usize {
        self.memory_in_use_func.map_or(0, |f| f())
    }

    /// Total memory in use: sum of element sizes via the data-size
    /// callback, or the global figure when no callback is set. Elements
    /// whose data is already gone contribute nothing (the C++ original
    /// would dereference them; they cannot exist there because destruction
    /// also unmanages).
    pub fn get_memory_in_use(&self) -> usize {
        match self.data_size_func {
            Some(size_of) => self
                .queue
                .iter()
                .filter_map(|h| h.data.as_ref())
                .map(size_of)
                .sum(),
            None => self.global_memory_in_use(),
        }
    }

    /// Whether an element may be evicted: handle-level check plus the
    /// optional destroyable callback.
    fn can_destroy_element(&self, handle: &Handle<T>) -> bool {
        if !handle.can_destroy() {
            return false;
        }
        if let (Some(check), Some(data)) = (self.item_destroyable_func, handle.data.as_ref()) {
            if !check(data) {
                return false;
            }
        }
        true
    }

    /// Index of the least-priority destroyable element, if any.
    ///
    /// Without a priority callback: the first destroyable element in queue
    /// order. With one: every destroyable element is scored with default
    /// priority `-(queue_len - index - 1)` adjusted by the callback, and
    /// the smallest score wins; ties keep the earlier element.
    fn least_priority_destroyable_index(&self) -> Option<usize> {
        if self.queue.is_empty() {
            return None;
        }
        match self.item_priority_func {
            None => self
                .queue
                .iter()
                .position(|h| self.can_destroy_element(h)),
            Some(priority_of) => {
                let mut best: Option<usize> = None;
                let mut best_priority: i32 = 0;
                for (i, handle) in self.queue.iter().enumerate() {
                    if !self.can_destroy_element(handle) {
                        continue;
                    }
                    let Some(data) = handle.data.as_ref() else {
                        continue;
                    };
                    // Casting a size type to int is questionable, but
                    // unlikely to cause problems (original comment).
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

    /// Evict least-priority destroyable elements until memory in use is at
    /// or below the global maximum. No-op while disabled, or when the
    /// maximum is zero. Returns the ids evicted, in eviction order (the
    /// original returns nothing; the list aids testing and logging).
    pub fn enforce_limits(&mut self) -> Vec<HandleId> {
        self.enforce_limits_with(
            mem_cache_limiter_get_maximum(),
            mem_cache_limiter_is_disabled(),
        )
    }

    /// [`MemCacheLimiter::enforce_limits`] with explicit limit state, for
    /// callers (and tests) that must not touch the globals.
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
            let id = self.queue[index].id;
            // Size credited back after destruction. Without a data-size
            // callback the original credits the drop in the global figure.
            let cur_size = match self.data_size_func {
                Some(size_of) => self.queue[index].data.as_ref().map_or(0, size_of),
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
                // Cannot happen: the element was just deemed destroyable.
                // Break rather than spin if invariants ever change.
                break;
            }
        }
        evicted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Image {
        name: &'static str,
        bytes: usize,
        priority: i32,
        destroyable: bool,
    }

    fn image(name: &'static str, bytes: usize) -> Image {
        Image {
            name,
            bytes,
            priority: 0,
            destroyable: true,
        }
    }

    fn size_of(img: &Image) -> usize {
        img.bytes
    }

    #[test]
    fn insert_get_ref_unref() {
        let mut cache = MemCacheLimiter::new(Some(size_of));
        let a = cache.insert(image("a", 10));
        let b = cache.insert(image("b", 20));
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get(a).map(|i| i.name), Some("a"));
        assert_eq!(cache.get_refcount(a), Some(0));
        assert_eq!(cache.ref_handle(a), Some(1));
        assert_eq!(cache.ref_handle(a), Some(2));
        assert_eq!(cache.unref_handle(a), Some(1));
        assert!(!cache.can_destroy(a));
        assert!(cache.can_destroy(b));
        assert_eq!(cache.get_memory_in_use(), 30);
    }

    #[test]
    fn enforce_evicts_oldest_first_until_under_limit() {
        let mut cache = MemCacheLimiter::new(Some(size_of));
        let a = cache.insert(image("a", 100));
        let b = cache.insert(image("b", 100));
        let c = cache.insert(image("c", 100));
        let evicted = cache.enforce_limits_with(150, false);
        assert_eq!(evicted, vec![a, b]);
        assert_eq!(cache.queue_order(), vec![c]);
        assert_eq!(cache.get_memory_in_use(), 100);
    }

    #[test]
    fn referenced_elements_are_never_evicted() {
        let mut cache = MemCacheLimiter::new(Some(size_of));
        let a = cache.insert(image("a", 100));
        let b = cache.insert(image("b", 100));
        cache.ref_handle(a);
        // Only b can go; still over the limit afterwards, then stop.
        assert_eq!(cache.enforce_limits_with(50, false), vec![b]);
        assert_eq!(cache.queue_order(), vec![a]);
        cache.unref_handle(a);
        assert_eq!(cache.enforce_limits_with(50, false), vec![a]);
        assert!(cache.is_empty());
    }

    #[test]
    fn disabled_or_zero_maximum_is_noop() {
        let mut cache = MemCacheLimiter::new(Some(size_of));
        cache.insert(image("a", 100));
        assert!(cache.enforce_limits_with(10, true).is_empty());
        assert!(cache.enforce_limits_with(0, false).is_empty());
        assert!(cache.enforce_limits_with(100, false).is_empty());
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn touch_moves_to_tail_and_demotes_previous_tail() {
        let mut cache = MemCacheLimiter::new(Some(size_of));
        let a = cache.insert(image("a", 1));
        let b = cache.insert(image("b", 1));
        let c = cache.insert(image("c", 1));
        cache.touch(a);
        // Original shuffle: c (back) takes a's slot, a goes to the back.
        assert_eq!(cache.queue_order(), vec![c, b, a]);
        // Touching the tail element leaves order unchanged.
        cache.touch(a);
        assert_eq!(cache.queue_order(), vec![c, b, a]);
    }

    #[test]
    fn unmanage_returns_data_and_swaps_back_in() {
        let mut cache = MemCacheLimiter::new(Some(size_of));
        let a = cache.insert(image("a", 1));
        let b = cache.insert(image("b", 1));
        let c = cache.insert(image("c", 1));
        let taken = cache.unmanage(a).expect("a present");
        assert_eq!(taken.name, "a");
        assert_eq!(cache.queue_order(), vec![c, b]);
        assert!(cache.unmanage(a).is_none());
        assert!(cache.get(a).is_none());
    }

    #[test]
    fn priority_callback_picks_smallest_adjusted_priority() {
        fn priority_of(img: &Image, _default: i32) -> i32 {
            img.priority
        }
        let mut cache = MemCacheLimiter::new(Some(size_of));
        let mut low = image("low", 100);
        low.priority = -5;
        let mut high = image("high", 100);
        high.priority = 10;
        let high_id = cache.insert(high);
        let low_id = cache.insert(low);
        cache.set_item_priority_func(Some(priority_of));
        // Touch is a no-op with a priority callback installed.
        cache.touch(high_id);
        assert_eq!(cache.queue_order(), vec![high_id, low_id]);
        assert_eq!(cache.enforce_limits_with(100, false), vec![low_id]);
    }

    #[test]
    fn destroyable_callback_gates_eviction() {
        fn destroyable(img: &Image) -> bool {
            img.destroyable
        }
        let mut cache = MemCacheLimiter::new(Some(size_of));
        let mut pinned = image("pinned", 100);
        pinned.destroyable = false;
        let pinned_id = cache.insert(pinned);
        let free_id = cache.insert(image("free", 100));
        cache.set_item_destroyable_func(Some(destroyable));
        assert_eq!(cache.enforce_limits_with(100, false), vec![free_id]);
        assert_eq!(cache.queue_order(), vec![pinned_id]);
        // Nothing destroyable left: enforcement stops instead of spinning.
        assert!(cache.enforce_limits_with(1, false).is_empty());
    }

    #[test]
    fn without_size_func_uses_global_figure() {
        fn global_use() -> usize {
            1_000
        }
        let mut cache: MemCacheLimiter<Image> = MemCacheLimiter::new(None);
        cache.set_memory_in_use_func(Some(global_use));
        cache.insert(image("a", 1));
        assert_eq!(cache.get_memory_in_use(), 1_000);
        // Global figure never drops, so everything destroyable is evicted
        // and the loop ends on an empty queue.
        assert_eq!(cache.enforce_limits_with(10, false).len(), 1);
        assert!(cache.is_empty());
    }

    #[test]
    fn global_limit_state_roundtrip() {
        // Single test touching the globals; restores defaults afterwards.
        mem_cache_limiter_set_maximum(1234);
        assert_eq!(mem_cache_limiter_get_maximum(), 1234);
        mem_cache_limiter_set_disabled(true);
        assert!(mem_cache_limiter_is_disabled());
        mem_cache_limiter_set_maximum(DEFAULT_MAXIMUM);
        mem_cache_limiter_set_disabled(false);
        assert_eq!(mem_cache_limiter_get_maximum(), 32 * 1024 * 1024);
        assert!(!mem_cache_limiter_is_disabled());
    }
}
