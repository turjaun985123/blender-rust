//! Port of `intern/guardedalloc/intern/mallocn_intern_function_pointers.hh`.
//!
//! Internal dispatch declarations (`mem_guarded::internal`): the
//! `DestructorType` tag distinguishing trivially-destructible allocations
//! from C++ objects, and the function-pointer table through which the public
//! API reaches whichever allocator (lock-free or guarded) is active. Blocks
//! are modelled by an opaque id; `None` is a null allocation result.
//! `add_memleak_data` stores opaque data whose only job is to outlive leak
//! detection.

use std::any::Any;
use std::sync::Mutex;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "intern/guardedalloc/intern/mallocn_intern_function_pointers.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 76;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Whether an allocation's type needs its destructor run on free.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestructorType {
    /// Allocation has a trivial destructor (`MEM_delete_void` is legal).
    Trivial,
    /// Non-trivial destructor: must be freed via `MEM_delete`, and the
    /// allocators flag C-style frees / duplication of such blocks.
    NonTrivial,
}

/// Opaque handle standing in for a `void *` allocation.
pub type BlockId = u64;

/// `mem_freeN_ex`: internal `MEM_delete_void`, also used by `MEM_delete`.
pub type MemFreeNEx = fn(BlockId, DestructorType);
/// `mem_callocN`: internal zeroed allocation (public name is overloaded).
pub type MemCallocN = fn(len: usize, name: &'static str) -> Option<BlockId>;
/// `mem_mallocN`: internal uninitialized allocation.
pub type MemMallocN = fn(len: usize, name: &'static str) -> Option<BlockId>;
/// `mem_malloc_arrayN`: internal array allocation, overflow-aborting.
pub type MemMallocArrayN = fn(len: usize, size: usize, name: &'static str) -> Option<BlockId>;
/// `mem_mallocN_aligned_ex`: aligned allocation used by `MEM_new`.
pub type MemMallocNAlignedEx =
    fn(len: usize, alignment: usize, name: &'static str, DestructorType) -> Option<BlockId>;
/// `mem_dupallocN`: duplicate a block (null in, null out).
pub type MemDupallocN = fn(Option<BlockId>) -> Option<BlockId>;

/// The internal dispatch table. The allocator-switch functions rebind every
/// entry; defaults here are the inert "no allocator installed" behaviour.
#[derive(Clone, Copy)]
pub struct MemInternalApi {
    /// Free implementation.
    pub mem_free_n_ex: MemFreeNEx,
    /// Zeroed allocation implementation.
    pub mem_calloc_n: MemCallocN,
    /// Uninitialized allocation implementation.
    pub mem_malloc_n: MemMallocN,
    /// Array allocation implementation.
    pub mem_malloc_array_n: MemMallocArrayN,
    /// Aligned allocation implementation.
    pub mem_malloc_n_aligned_ex: MemMallocNAlignedEx,
    /// Duplication implementation.
    pub mem_dupalloc_n: MemDupallocN,
}

fn inert_free(_id: BlockId, _destructor: DestructorType) {}
fn inert_alloc(_len: usize, _name: &'static str) -> Option<BlockId> {
    None
}
fn inert_array(_len: usize, _size: usize, _name: &'static str) -> Option<BlockId> {
    None
}
fn inert_aligned(
    _len: usize,
    _alignment: usize,
    _name: &'static str,
    _destructor: DestructorType,
) -> Option<BlockId> {
    None
}
fn inert_dupalloc(_id: Option<BlockId>) -> Option<BlockId> {
    None
}

impl MemInternalApi {
    /// Table with no allocator installed: allocations return null.
    pub const fn inert() -> Self {
        Self {
            mem_free_n_ex: inert_free,
            mem_calloc_n: inert_alloc,
            mem_malloc_n: inert_alloc,
            mem_malloc_array_n: inert_array,
            mem_malloc_n_aligned_ex: inert_aligned,
            mem_dupalloc_n: inert_dupalloc,
        }
    }
}

impl Default for MemInternalApi {
    fn default() -> Self {
        Self::inert()
    }
}

/// Opaque leak-detection data storage (`add_memleak_data`).
///
/// The stored values are never read back; keeping them alive past leak
/// detection is the whole point, so callers keep their own reference
/// (typically an `Arc`) to the real data. Thread-safe, like the original's
/// mutex-guarded static vector.
pub struct MemleakDataStore {
    data: Mutex<Vec<Box<dyn Any + Send>>>,
}

impl MemleakDataStore {
    /// Empty store.
    pub const fn new() -> Self {
        Self { data: Mutex::new(Vec::new()) }
    }

    /// `add_memleak_data`: take ownership of one opaque value forever.
    pub fn add_memleak_data(&self, data: Box<dyn Any + Send>) {
        self.data.lock().expect("memleak data mutex poisoned").push(data);
    }

    /// How many values are being kept alive.
    pub fn len(&self) -> usize {
        self.data.lock().expect("memleak data mutex poisoned").len()
    }

    /// Whether nothing is stored yet.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Default for MemleakDataStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn inert_table_allocates_nothing() {
        let api = MemInternalApi::inert();
        assert_eq!((api.mem_malloc_n)(64, "test"), None);
        assert_eq!((api.mem_calloc_n)(64, "test"), None);
        assert_eq!((api.mem_malloc_array_n)(4, 16, "test"), None);
        assert_eq!(
            (api.mem_malloc_n_aligned_ex)(64, 32, "test", DestructorType::NonTrivial),
            None
        );
        assert_eq!((api.mem_dupalloc_n)(Some(1)), None);
        (api.mem_free_n_ex)(1, DestructorType::Trivial);
    }

    #[test]
    fn memleak_data_is_kept_alive() {
        let store = MemleakDataStore::new();
        assert!(store.is_empty());
        let shared = Arc::new(42i32);
        store.add_memleak_data(Box::new(Arc::clone(&shared)));
        store.add_memleak_data(Box::new(0i32));
        assert_eq!(store.len(), 2);
        // The store is a co-owner: dropping our handle keeps the value.
        assert_eq!(Arc::strong_count(&shared), 2);
    }

    #[test]
    fn destructor_types_are_distinct() {
        assert_ne!(DestructorType::Trivial, DestructorType::NonTrivial);
    }
}
