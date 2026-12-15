//! Port of upstream Blender file `intern/guardedalloc/intern/mallocn.cc`.
//!
//! The dispatch layer: every public `MEM_*` entry point is a function
//! pointer initially bound to the lock-free allocator, and
//! `MEM_use_lockfree_allocator` / `MEM_use_guarded_allocator` rebind the
//! whole table (legal only with zero blocks in use). Also `aligned_malloc` /
//! `aligned_free` (OS aligned allocation) and the thin public wrappers
//! (`MEM_delete_void`, `MEM_new_zeroed`, ...) over the internal pointers.
//!
//! Blocks are opaque ids here; the table stores which backend each entry
//! resolves to, which is exactly the state this file owns upstream.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/guardedalloc/intern/mallocn.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 222;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: OS aligned_malloc/aligned_free, jemalloc malloc_conf, PRF profiling hooks";

/// Which allocator implementation an entry point is bound to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocatorKind {
    /// `MEM_lockfree_*`: counted, fast, names untracked.
    LockFree,
    /// `MEM_guarded_*`: named blocks, guard tags, locked list.
    Guarded,
}

/// Destructor tag for free-path checking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestructorType {
    /// Trivial destructor.
    Trivial,
    /// Non-trivial destructor (C++ object).
    NonTrivial,
}

/// `malloc_conf` for jemalloc builds: background purging threads so memory
/// is released even when the allocating thread goes inactive.
pub const JEMALLOC_MALLOC_CONF: &str =
    "background_thread:true,dirty_decay_ms:4000,thp:always,metadata_thp:always";

/// Minimum alignment for `aligned_malloc` (`sizeof(void *)`, required by
/// `posix_memalign`).
pub const ALIGNED_MALLOC_MINIMUM_ALIGNMENT: usize = core::mem::size_of::<usize>();

/// The full dispatch table: one binding per public/internal entry point.
/// Upstream these are individual function-pointer globals; grouping them
/// makes the "keep in sync" rebinding explicit and checkable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllocatorDispatch {
    /// `MEM_allocN_len`.
    pub alloc_n_len: AllocatorKind,
    /// `mem_freeN_ex` (internal).
    pub mem_free_n_ex: AllocatorKind,
    /// `mem_dupallocN` (internal).
    pub mem_dupalloc_n: AllocatorKind,
    /// `mem_callocN` (internal).
    pub mem_calloc_n: AllocatorKind,
    /// `mem_mallocN` (internal).
    pub mem_malloc_n: AllocatorKind,
    /// `mem_malloc_arrayN` (internal).
    pub mem_malloc_array_n: AllocatorKind,
    /// `mem_mallocN_aligned_ex` (internal).
    pub mem_malloc_n_aligned_ex: AllocatorKind,
    /// `MEM_new_array_uninitialized_aligned`.
    pub new_array_uninitialized_aligned: AllocatorKind,
    /// `MEM_new_array_zeroed_aligned`.
    pub new_array_zeroed_aligned: AllocatorKind,
    /// `MEM_printmemlist_pydict`.
    pub printmemlist_pydict: AllocatorKind,
    /// `MEM_printmemlist`.
    pub printmemlist: AllocatorKind,
    /// `MEM_callbackmemlist`.
    pub callbackmemlist: AllocatorKind,
    /// `MEM_printmemlist_stats`.
    pub printmemlist_stats: AllocatorKind,
    /// `MEM_set_error_callback`.
    pub set_error_callback: AllocatorKind,
    /// `MEM_consistency_check`.
    pub consistency_check: AllocatorKind,
    /// `MEM_set_memory_debug`.
    pub set_memory_debug: AllocatorKind,
    /// `MEM_get_memory_in_use`.
    pub get_memory_in_use: AllocatorKind,
    /// `MEM_get_memory_blocks_in_use`.
    pub get_memory_blocks_in_use: AllocatorKind,
    /// `MEM_reset_peak_memory`.
    pub reset_peak_memory: AllocatorKind,
    /// `MEM_get_peak_memory`.
    pub get_peak_memory: AllocatorKind,
    /// `mem_clearmemlist` (internal, exit-time only).
    pub clearmemlist: AllocatorKind,
    /// `MEM_name_ptr` (debug builds).
    pub name_ptr: AllocatorKind,
    /// `MEM_name_ptr_set` (debug builds).
    pub name_ptr_set: AllocatorKind,
}

impl AllocatorDispatch {
    /// Table with every entry bound to one allocator. Static initialization
    /// upstream binds lock-free, in sync with `MEM_use_lockfree_allocator`.
    pub const fn bound_to(kind: AllocatorKind) -> Self {
        Self {
            alloc_n_len: kind,
            mem_free_n_ex: kind,
            mem_dupalloc_n: kind,
            mem_calloc_n: kind,
            mem_malloc_n: kind,
            mem_malloc_array_n: kind,
            mem_malloc_n_aligned_ex: kind,
            new_array_uninitialized_aligned: kind,
            new_array_zeroed_aligned: kind,
            printmemlist_pydict: kind,
            printmemlist: kind,
            callbackmemlist: kind,
            printmemlist_stats: kind,
            set_error_callback: kind,
            consistency_check: kind,
            set_memory_debug: kind,
            get_memory_in_use: kind,
            get_memory_blocks_in_use: kind,
            reset_peak_memory: kind,
            get_peak_memory: kind,
            clearmemlist: kind,
            name_ptr: kind,
            name_ptr_set: kind,
        }
    }

    /// The allocator currently in effect (all entries agree by construction).
    pub fn active(&self) -> AllocatorKind {
        self.alloc_n_len
    }

    /// Every binding, for sync checks.
    pub fn bindings(&self) -> [AllocatorKind; 23] {
        [
            self.alloc_n_len,
            self.mem_free_n_ex,
            self.mem_dupalloc_n,
            self.mem_calloc_n,
            self.mem_malloc_n,
            self.mem_malloc_array_n,
            self.mem_malloc_n_aligned_ex,
            self.new_array_uninitialized_aligned,
            self.new_array_zeroed_aligned,
            self.printmemlist_pydict,
            self.printmemlist,
            self.callbackmemlist,
            self.printmemlist_stats,
            self.set_error_callback,
            self.consistency_check,
            self.set_memory_debug,
            self.get_memory_in_use,
            self.get_memory_blocks_in_use,
            self.reset_peak_memory,
            self.get_peak_memory,
            self.clearmemlist,
            self.name_ptr,
            self.name_ptr_set,
        ]
    }
}

impl Default for AllocatorDispatch {
    /// Static initialization: lock-free allocator.
    fn default() -> Self {
        Self::bound_to(AllocatorKind::LockFree)
    }
}

/// `assert_for_allocator_change`: switching is only safe with no live
/// blocks (some regression tests switch after freeing everything).
pub fn assert_for_allocator_change(blocks_in_use: u32) {
    assert_eq!(
        blocks_in_use, 0,
        "allocator type change with {blocks_in_use} blocks still in use"
    );
}

/// `MEM_use_lockfree_allocator`: fast mode, less tracking; counts blocks and
/// bytes but not names. Production default.
pub fn mem_use_lockfree_allocator(dispatch: &mut AllocatorDispatch, blocks_in_use: u32) {
    assert_for_allocator_change(blocks_in_use);
    *dispatch = AllocatorDispatch::bound_to(AllocatorKind::LockFree);
}

/// `MEM_use_guarded_allocator`: slow fully-guarded debug mode with the named
/// block list (the `--debug-memory` path).
pub fn mem_use_guarded_allocator(dispatch: &mut AllocatorDispatch, blocks_in_use: u32) {
    assert_for_allocator_change(blocks_in_use);
    *dispatch = AllocatorDispatch::bound_to(AllocatorKind::Guarded);
}

/// An aligned raw allocation stand-in: over-allocated backing plus the
/// aligned payload offset. `aligned_free` is just dropping it (upstream:
/// `_aligned_free` on Windows, `free` elsewhere, after `PRF_memory_free`).
#[derive(Debug, Clone)]
pub struct AlignedRawBlock {
    backing: Vec<u8>,
    offset: usize,
    len: usize,
}

impl AlignedRawBlock {
    /// Payload address; a multiple of the requested alignment.
    pub fn address(&self) -> usize {
        self.backing.as_ptr() as usize + self.offset
    }
    /// Payload bytes.
    pub fn as_slice(&self) -> &[u8] {
        &self.backing[self.offset..self.offset + self.len]
    }
    /// Mutable payload bytes.
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        let (offset, len) = (self.offset, self.len);
        &mut self.backing[offset..offset + len]
    }
}

/// `aligned_malloc(size, alignment)`: OS aligned allocation
/// (`_aligned_malloc` / `posix_memalign` / `memalign` upstream). Asserts
/// the minimum alignment; returns `None` where the OS call would fail.
pub fn aligned_malloc(size: usize, alignment: usize) -> Option<AlignedRawBlock> {
    assert!(
        alignment >= ALIGNED_MALLOC_MINIMUM_ALIGNMENT,
        "alignment below ALIGNED_MALLOC_MINIMUM_ALIGNMENT"
    );
    if !alignment.is_power_of_two() {
        return None;
    }
    let backing = vec![0u8; size.checked_add(alignment)?];
    let base = backing.as_ptr() as usize;
    let aligned = (base + alignment - 1) & !(alignment - 1);
    Some(AlignedRawBlock { backing, offset: aligned - base, len: size })
}

/// `aligned_free(ptr)`: release an [`aligned_malloc`] block.
pub fn aligned_free(_block: AlignedRawBlock) {}

/// Public wrappers over the internal pointers, as a call log so the routing
/// (which internal entry, which destructor tag) is testable without a real
/// allocator behind the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublicCall {
    /// `MEM_delete_void` -> `mem_freeN_ex(ptr, Trivial)`; null is a no-op
    /// handled before dispatch, so it never appears here.
    DeleteVoid,
    /// `MEM_new_zeroed` -> `mem_callocN`.
    NewZeroed { len: usize, name: &'static str },
    /// `MEM_new_uninitialized` -> `mem_mallocN`.
    NewUninitialized { len: usize, name: &'static str },
    /// `MEM_new_array_uninitialized` -> `mem_malloc_arrayN`.
    NewArrayUninitialized { len: usize, size: usize, name: &'static str },
    /// `MEM_new_uninitialized_aligned` -> `mem_mallocN_aligned_ex(.., Trivial)`.
    NewUninitializedAligned { len: usize, alignment: usize, name: &'static str },
}

/// `MEM_delete_void(vmemh)`: null-safe, trivial-destructor free.
pub fn mem_delete_void(is_null: bool) -> Option<PublicCall> {
    if is_null {
        None
    } else {
        Some(PublicCall::DeleteVoid)
    }
}

/// `MEM_new_zeroed(len, str)` routing.
pub fn mem_new_zeroed(len: usize, name: &'static str) -> PublicCall {
    PublicCall::NewZeroed { len, name }
}

/// `MEM_new_uninitialized(len, str)` routing.
pub fn mem_new_uninitialized(len: usize, name: &'static str) -> PublicCall {
    PublicCall::NewUninitialized { len, name }
}

/// `MEM_new_array_uninitialized(len, size, str)` routing.
pub fn mem_new_array_uninitialized(len: usize, size: usize, name: &'static str) -> PublicCall {
    PublicCall::NewArrayUninitialized { len, size, name }
}

/// `MEM_new_uninitialized_aligned(len, alignment, str)` routing.
pub fn mem_new_uninitialized_aligned(
    len: usize,
    alignment: usize,
    name: &'static str,
) -> PublicCall {
    PublicCall::NewUninitializedAligned { len, alignment, name }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_dispatch_is_lockfree_and_in_sync() {
        let dispatch = AllocatorDispatch::default();
        assert_eq!(dispatch.active(), AllocatorKind::LockFree);
        assert!(dispatch.bindings().iter().all(|&k| k == AllocatorKind::LockFree));
    }

    #[test]
    fn switching_rebinds_every_entry() {
        let mut dispatch = AllocatorDispatch::default();
        mem_use_guarded_allocator(&mut dispatch, 0);
        assert!(dispatch.bindings().iter().all(|&k| k == AllocatorKind::Guarded));
        mem_use_lockfree_allocator(&mut dispatch, 0);
        assert!(dispatch.bindings().iter().all(|&k| k == AllocatorKind::LockFree));
    }

    #[test]
    #[should_panic(expected = "blocks still in use")]
    fn switching_with_live_blocks_asserts() {
        let mut dispatch = AllocatorDispatch::default();
        mem_use_guarded_allocator(&mut dispatch, 2);
    }

    #[test]
    fn aligned_malloc_honours_alignment() {
        for alignment in [8usize, 16, 64, 256, 512] {
            let mut block = aligned_malloc(100, alignment).expect("aligned block");
            assert_eq!(block.address() % alignment, 0);
            block.as_mut_slice()[0] = 1;
            assert_eq!(block.as_slice()[0], 1);
            aligned_free(block);
        }
        assert!(aligned_malloc(100, 24).is_none(), "non-power-of-two fails");
    }

    #[test]
    fn public_wrappers_route_correctly() {
        assert_eq!(mem_delete_void(true), None);
        assert_eq!(mem_delete_void(false), Some(PublicCall::DeleteVoid));
        assert_eq!(
            mem_new_zeroed(64, "x"),
            PublicCall::NewZeroed { len: 64, name: "x" }
        );
        assert_eq!(
            mem_new_uninitialized_aligned(64, 32, "x"),
            PublicCall::NewUninitializedAligned { len: 64, alignment: 32, name: "x" }
        );
    }
}
