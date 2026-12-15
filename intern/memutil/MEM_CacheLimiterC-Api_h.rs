//! Conversion of upstream Blender file `intern/memutil/MEM_CacheLimiterC-Api.h`.
//!
//! The C interface to the cache limiter: opaque limiter/handle types,
//! callback signatures, the global limit controls, and the operations C
//! callers may perform. The implementation lives in
//! `intern/MEM_CacheLimiterC-Api.cpp`.
//!
//! Safe-Rust model: managed `void *` data is an opaque [`DataId`] token,
//! opaque C structs are id newtypes, and the declared functions form the
//! [`CacheLimiterCApi`] trait that the implementation file provides. The
//! global maximum/disabled controls are implemented here directly (same
//! 32 MiB default as the `.cpp`), since this header is where C callers see
//! them declared.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub const ORIGINAL_PATH: &str = "intern/memutil/MEM_CacheLimiterC-Api.h";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str = "written";

/// Opaque token for a managed `void *` data object. The caller owns the
/// real object; the limiter only ever hands the token back to callbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DataId(pub u64);

/// Opaque limiter (`MEM_CacheLimiterC`, i.e. `struct MEM_CacheLimiter_s *`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MemCacheLimiterC(pub u64);

/// Opaque handle to one managed object (`MEM_CacheLimiterHandleC`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MemCacheLimiterHandleC(pub u64);

/// Function used to remove data from memory (`MEM_CacheLimiter_Destruct_Func`).
pub type DestructFunc = fn(DataId);
/// Function used to measure stored data element size, in bytes.
pub type DataSizeFunc = fn(DataId) -> usize;
/// Function used to measure priority of an item when freeing memory.
/// Receives the default priority; smaller is freed sooner.
pub type ItemPriorityFunc = fn(DataId, i32) -> i32;
/// Function to check whether an item could be destroyed.
pub type ItemDestroyableFunc = fn(DataId) -> bool;

// ---------------------------------------------------------------------------
// Global limit controls. In the original these four are declared here only
// when `MEM_CacheLimiter.h` has not already declared them; either way they
// are the same functions, defined in the `.cpp` with a 32 MiB default.
// ---------------------------------------------------------------------------

/// Default global maximum: 32 MiB.
pub const DEFAULT_MAXIMUM: usize = 32 * 1024 * 1024;

static MAXIMUM: AtomicUsize = AtomicUsize::new(DEFAULT_MAXIMUM);
static DISABLED: AtomicBool = AtomicBool::new(false);

/// `MEM_CacheLimiter_set_maximum`.
pub fn mem_cache_limiter_set_maximum(maximum: usize) {
    MAXIMUM.store(maximum, Ordering::Relaxed);
}

/// `MEM_CacheLimiter_get_maximum`.
pub fn mem_cache_limiter_get_maximum() -> usize {
    MAXIMUM.load(Ordering::Relaxed)
}

/// `MEM_CacheLimiter_set_disabled`.
pub fn mem_cache_limiter_set_disabled(disabled: bool) {
    DISABLED.store(disabled, Ordering::Relaxed);
}

/// `MEM_CacheLimiter_is_disabled`.
pub fn mem_cache_limiter_is_disabled() -> bool {
    DISABLED.load(Ordering::Relaxed)
}

/// The operations declared by this header, as a trait for the
/// implementation to provide. Method names and semantics follow the C
/// functions one to one; `This` parameters become `&mut self` / `&self`,
/// and handle parameters are the opaque ids returned by `insert`.
///
/// Contract notes carried over from the header documentation:
/// - deleting a limiter frees the limiter but does not touch managed
///   objects;
/// - unmanaging an object does not delete it;
/// - objects with reference count != 0 are not deleted by enforcement;
/// - `touch` raises priority, putting the object at the tail of the
///   deletion chain.
pub trait CacheLimiterCApi {
    /// `new_MEM_CacheLimiter`: create a limiter whose managed objects are
    /// destructed with `data_destructor` and measured with `data_size`
    /// (`None` measures via the global memory-in-use figure).
    fn new_mem_cache_limiter(
        data_destructor: DestructFunc,
        data_size: Option<DataSizeFunc>,
    ) -> Self
    where
        Self: Sized;

    /// `delete_MEM_CacheLimiter`: free the limiter; managed objects are
    /// left untouched (their destructors are not called).
    fn delete_mem_cache_limiter(self);

    /// `MEM_CacheLimiter_insert`: manage `data`, returning its handle.
    fn insert(&mut self, data: DataId) -> MemCacheLimiterHandleC;

    /// `MEM_CacheLimiter_enforce_limits`: free objects until the memory
    /// constraints are satisfied.
    fn enforce_limits(&mut self);

    /// `MEM_CacheLimiter_unmanage`: stop managing the object; does not
    /// delete it. Returns the data token so the caller can reclaim it.
    fn unmanage(&mut self, handle: MemCacheLimiterHandleC) -> Option<DataId>;

    /// `MEM_CacheLimiter_touch`: raise the object's priority.
    fn touch(&mut self, handle: MemCacheLimiterHandleC);

    /// `MEM_CacheLimiter_ref`: increment the reference counter.
    fn ref_handle(&mut self, handle: MemCacheLimiterHandleC);

    /// `MEM_CacheLimiter_unref`: decrement the reference counter.
    fn unref_handle(&mut self, handle: MemCacheLimiterHandleC);

    /// `MEM_CacheLimiter_get_refcount`.
    fn get_refcount(&self, handle: MemCacheLimiterHandleC) -> i32;

    /// `MEM_CacheLimiter_get`: the managed object behind a handle.
    fn get(&self, handle: MemCacheLimiterHandleC) -> Option<DataId>;

    /// `MEM_CacheLimiter_ItemPriority_Func_set`.
    fn set_item_priority_func(&mut self, func: Option<ItemPriorityFunc>);

    /// `MEM_CacheLimiter_ItemDestroyable_Func_set`.
    fn set_item_destroyable_func(&mut self, func: Option<ItemDestroyableFunc>);

    /// `MEM_CacheLimiter_get_memory_in_use`.
    fn get_memory_in_use(&self) -> usize;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opaque_ids_are_distinct_types() {
        let limiter = MemCacheLimiterC(1);
        let handle = MemCacheLimiterHandleC(1);
        let data = DataId(1);
        assert_eq!(limiter.0, handle.0);
        assert_eq!(data.0, 1);
        assert_ne!(MemCacheLimiterC(1), MemCacheLimiterC(2));
    }

    #[test]
    fn callback_signatures() {
        fn destruct(_: DataId) {}
        fn size(id: DataId) -> usize {
            id.0 as usize
        }
        fn priority(_: DataId, default: i32) -> i32 {
            default
        }
        fn destroyable(_: DataId) -> bool {
            true
        }
        let d: DestructFunc = destruct;
        let s: DataSizeFunc = size;
        let p: ItemPriorityFunc = priority;
        let c: ItemDestroyableFunc = destroyable;
        d(DataId(3));
        assert_eq!(s(DataId(3)), 3);
        assert_eq!(p(DataId(3), -2), -2);
        assert!(c(DataId(3)));
    }

    #[test]
    fn global_controls_roundtrip() {
        // Single test touching the globals; restores defaults afterwards.
        mem_cache_limiter_set_maximum(4096);
        assert_eq!(mem_cache_limiter_get_maximum(), 4096);
        mem_cache_limiter_set_disabled(true);
        assert!(mem_cache_limiter_is_disabled());
        mem_cache_limiter_set_maximum(DEFAULT_MAXIMUM);
        mem_cache_limiter_set_disabled(false);
        assert_eq!(mem_cache_limiter_get_maximum(), 32 * 1024 * 1024);
        assert!(!mem_cache_limiter_is_disabled());
    }
}
