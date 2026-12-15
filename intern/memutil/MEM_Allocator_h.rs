//! Conversion of upstream Blender file `intern/memutil/MEM_Allocator.h`.
//!
//! An STL-style allocator that routes container storage through Blender's
//! guarded allocator (`MEM_new_uninitialized` / `MEM_delete_void`) so STL
//! containers show up in Blender's memory accounting under the label
//! `"STL MEM_Allocator"`.
//!
//! Safe-Rust model: raw uninitialized storage is represented as a vector of
//! `Option<T>` slots (`None` = unconstructed). `allocate` yields empty
//! slots, `construct` fills one (placement new), `destroy` empties one
//! (explicit destructor call), and `deallocate` releases the storage.
//! Byte accounting mirrors what guardedalloc would be told.

use std::marker::PhantomData;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const ORIGINAL_PATH: &str = "intern/memutil/MEM_Allocator.h";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written";

/// Allocation name handed to guardedalloc for every block.
pub const ALLOCATION_NAME: &str = "STL MEM_Allocator";

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static BYTES_ALLOCATED: AtomicUsize = AtomicUsize::new(0);
static BYTES_FREED: AtomicUsize = AtomicUsize::new(0);

/// Snapshot of the guardedalloc stand-in accounting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllocStats {
    pub allocations: usize,
    pub bytes_allocated: usize,
    pub bytes_freed: usize,
}

impl AllocStats {
    /// Bytes currently outstanding (allocated minus freed).
    pub fn bytes_in_use(&self) -> usize {
        self.bytes_allocated.saturating_sub(self.bytes_freed)
    }
}

pub fn alloc_stats() -> AllocStats {
    AllocStats {
        allocations: ALLOCATIONS.load(Ordering::Relaxed),
        bytes_allocated: BYTES_ALLOCATED.load(Ordering::Relaxed),
        bytes_freed: BYTES_FREED.load(Ordering::Relaxed),
    }
}

/// Uninitialized storage for `n` elements of `T`, as returned by
/// [`MemAllocator::allocate`]. Slots start empty (`None`).
#[derive(Debug)]
pub struct Allocation<T> {
    slots: Vec<Option<T>>,
    byte_size: usize,
}

impl<T> Allocation<T> {
    /// Number of element slots (the `n` passed to `allocate`).
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// Bytes requested from guardedalloc: `n * size_of::<T>()`.
    pub fn byte_size(&self) -> usize {
        self.byte_size
    }

    pub fn slots(&self) -> &[Option<T>] {
        &self.slots
    }

    pub fn slots_mut(&mut self) -> &mut [Option<T>] {
        &mut self.slots
    }

    /// Whether slot `index` currently holds a constructed value.
    pub fn is_constructed(&self, index: usize) -> bool {
        matches!(self.slots.get(index), Some(Some(_)))
    }
}

/// The allocator itself. Stateless and freely copyable / rebindable, exactly
/// like the C++ original: every instance is interchangeable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MemAllocator<T> {
    _marker: PhantomData<fn() -> T>,
}

impl<T> Default for MemAllocator<T> {
    fn default() -> Self {
        Self { _marker: PhantomData }
    }
}

impl<T> MemAllocator<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Rebind to another element type (the C++ `rebind<U>::other` and the
    /// converting constructor). Always succeeds; allocators are stateless.
    pub fn rebind<U>(&self) -> MemAllocator<U> {
        MemAllocator::new()
    }

    /// `address(reference)`: identity on references in safe Rust.
    pub fn address<'a>(&self, value: &'a T) -> &'a T {
        value
    }

    /// Largest element count whose byte size cannot overflow:
    /// `usize::MAX / size_of::<T>()`. For zero-sized `T` the C++ formula
    /// divides by zero; here it saturates to `usize::MAX`.
    pub fn max_size(&self) -> usize {
        let size = std::mem::size_of::<T>();
        if size == 0 {
            usize::MAX
        } else {
            usize::MAX / size
        }
    }

    /// Byte size `allocate(n)` would request, or `None` on overflow
    /// (guardedalloc would abort; the checked form lets callers decide).
    pub fn allocation_bytes(&self, n: usize) -> Option<usize> {
        n.checked_mul(std::mem::size_of::<T>())
    }

    /// Allocate storage for `n` unconstructed elements.
    ///
    /// `n == 0` is permitted and yields an empty allocation without touching
    /// guardedalloc (the C++ original returns `NULL` in that case).
    ///
    /// # Panics
    /// If `n * size_of::<T>()` overflows, mirroring guardedalloc's
    /// abort-on-failure contract.
    pub fn allocate(&self, n: usize) -> Allocation<T> {
        let byte_size = self
            .allocation_bytes(n)
            .expect("MEM_Allocator: allocation size overflow");
        if n > 0 {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            BYTES_ALLOCATED.fetch_add(byte_size, Ordering::Relaxed);
        }
        Allocation {
            slots: (0..n).map(|_| None).collect(),
            byte_size,
        }
    }

    /// Release storage obtained from [`MemAllocator::allocate`]. Any still
    /// constructed values are dropped first; the C++ contract requires the
    /// caller to have destroyed them already, so this is strictly safer.
    /// The element count argument of the C++ `deallocate` is unused there
    /// and therefore absent here.
    pub fn deallocate(&self, allocation: Allocation<T>) {
        if allocation.byte_size > 0 {
            BYTES_FREED.fetch_add(allocation.byte_size, Ordering::Relaxed);
        }
        drop(allocation);
    }

    /// Placement-construct `value` into an empty slot, returning the value
    /// previously there (always `None` under the C++ contract).
    pub fn construct(&self, slot: &mut Option<T>, value: T) -> Option<T> {
        slot.replace(value)
    }

    /// Destroy the value in `slot`, returning it to the caller instead of
    /// dropping it in place (the explicit `__p->~_Tp()` call).
    pub fn destroy(&self, slot: &mut Option<T>) -> Option<T> {
        slot.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_size_matches_cpp_formula() {
        assert_eq!(MemAllocator::<u32>::new().max_size(), usize::MAX / 4);
        assert_eq!(MemAllocator::<u8>::new().max_size(), usize::MAX);
        assert_eq!(MemAllocator::<()>::new().max_size(), usize::MAX);
    }

    #[test]
    fn allocate_zero_is_empty_and_untracked() {
        let alloc = MemAllocator::<u64>::new();
        let block = alloc.allocate(0);
        assert!(block.is_empty());
        assert_eq!(block.byte_size(), 0);
        alloc.deallocate(block);
    }

    #[test]
    fn allocate_construct_destroy_deallocate() {
        let alloc = MemAllocator::<String>::new();
        let mut block = alloc.allocate(3);
        assert_eq!(block.len(), 3);
        assert_eq!(block.byte_size(), 3 * std::mem::size_of::<String>());
        assert!(!block.is_constructed(0));

        assert!(alloc
            .construct(&mut block.slots_mut()[1], "hi".to_string())
            .is_none());
        assert!(block.is_constructed(1));
        assert_eq!(alloc.destroy(&mut block.slots_mut()[1]).as_deref(), Some("hi"));
        assert!(!block.is_constructed(1));

        let before = alloc_stats();
        alloc.deallocate(block);
        let after = alloc_stats();
        // Global counters are shared with parallel tests: at least our
        // block's bytes must have been credited as freed.
        assert!(after.bytes_freed - before.bytes_freed >= 3 * std::mem::size_of::<String>());
    }

    #[test]
    fn overflow_is_reported_by_checked_form() {
        let alloc = MemAllocator::<u64>::new();
        assert_eq!(alloc.allocation_bytes(usize::MAX), None);
        assert_eq!(alloc.allocation_bytes(2), Some(16));
    }

    #[test]
    fn rebind_and_address() {
        let alloc = MemAllocator::<u32>::new();
        let rebound: MemAllocator<u8> = alloc.rebind();
        assert_eq!(rebound.max_size(), usize::MAX);
        let value = 7u32;
        assert_eq!(*alloc.address(&value), 7);
    }
}
