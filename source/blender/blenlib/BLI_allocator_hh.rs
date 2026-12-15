// Rust port of upstream Blender file `source/blender/blenlib/BLI_allocator.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_allocator.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 135;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Allocators used by blenlib containers. The interface is deliberately
// minimal: allocate raw bytes with an alignment, deallocate by pointer.
// Upstream's guarded allocator (`MEM_*`) is represented by the system
// allocator here; the raw allocator keeps its offset-header scheme.

use std::alloc::{alloc, alloc_zeroed, dealloc, Layout};
use std::ptr::NonNull;

/// Common allocator interface (upstream: `allocate`/`allocate_zero`/`deallocate`).
///
/// # Safety
/// Implementors must return memory valid for `size` bytes at `alignment`
/// (a power of two), or abort/panic on failure like `MEM_*` does; pointers
/// passed to `deallocate` must come from this allocator and be freed once.
pub unsafe trait Allocator {
    fn allocate(&self, size: usize, alignment: usize, name: &str) -> NonNull<u8>;
    fn allocate_zero(&self, size: usize, alignment: usize, name: &str) -> NonNull<u8> {
        let ptr = self.allocate(size, alignment, name);
        // SAFETY: ptr is valid for `size` bytes per the trait contract.
        unsafe { std::ptr::write_bytes(ptr.as_ptr(), 0, size) };
        ptr
    }
    /// # Safety: `ptr` must have been returned by this allocator, unfreed.
    unsafe fn deallocate(&self, ptr: NonNull<u8>, size: usize, alignment: usize);
}

fn layout(size: usize, alignment: usize) -> Layout {
    assert!(alignment.is_power_of_two());
    Layout::from_size_align(size.max(1), alignment).expect("invalid allocation layout")
}

/// Blender's guarded allocator. Should be the default choice.
#[derive(Clone, Copy, Debug, Default)]
pub struct GuardedAllocator;
/// Minimum alignment guaranteed by the guarded allocator (`MEM_MIN_CPP_ALIGNMENT`).
pub const MEM_MIN_CPP_ALIGNMENT: usize = 16;

unsafe impl Allocator for GuardedAllocator {
    fn allocate(&self, size: usize, alignment: usize, _name: &str) -> NonNull<u8> {
        // SAFETY: layout is valid; null is turned into an abort like MEM_*.
        let ptr = unsafe { alloc(layout(size, alignment)) };
        NonNull::new(ptr).unwrap_or_else(|| std::alloc::handle_alloc_error(layout(size, alignment)))
    }
    fn allocate_zero(&self, size: usize, alignment: usize, name: &str) -> NonNull<u8> {
        if alignment > MEM_MIN_CPP_ALIGNMENT {
            // No aligned calloc upstream either: allocate, then memset.
            let ptr = self.allocate(size, alignment, name);
            // SAFETY: valid for `size` bytes.
            unsafe { std::ptr::write_bytes(ptr.as_ptr(), 0, size) };
            ptr
        } else {
            // SAFETY: as in `allocate`.
            let ptr = unsafe { alloc_zeroed(layout(size, alignment)) };
            NonNull::new(ptr).unwrap_or_else(|| std::alloc::handle_alloc_error(layout(size, alignment)))
        }
    }
    unsafe fn deallocate(&self, ptr: NonNull<u8>, size: usize, alignment: usize) {
        // SAFETY: caller guarantees ptr came from this allocator with this layout.
        unsafe { dealloc(ptr.as_ptr(), layout(size, alignment)) }
    }
}

/// Like [`GuardedAllocator`], but every allocation has at least `ALIGNMENT`
/// alignment, so one buffer can be reused between differently-aligned types.
#[derive(Clone, Copy, Debug, Default)]
pub struct GuardedAlignedAllocator<const ALIGNMENT: usize = 64>;
impl<const ALIGNMENT: usize> GuardedAlignedAllocator<ALIGNMENT> {
    pub const MIN_ALIGNMENT: usize = ALIGNMENT;
}
unsafe impl<const ALIGNMENT: usize> Allocator for GuardedAlignedAllocator<ALIGNMENT> {
    fn allocate(&self, size: usize, alignment: usize, name: &str) -> NonNull<u8> {
        GuardedAllocator.allocate(size, alignment.max(ALIGNMENT), name)
    }
    fn allocate_zero(&self, size: usize, alignment: usize, name: &str) -> NonNull<u8> {
        GuardedAllocator.allocate_zero(size, alignment.max(ALIGNMENT), name)
    }
    unsafe fn deallocate(&self, ptr: NonNull<u8>, size: usize, alignment: usize) {
        // SAFETY: forwarded with the same effective alignment used to allocate.
        unsafe { GuardedAllocator.deallocate(ptr, size, alignment.max(ALIGNMENT)) }
    }
}

/// Plain malloc/free wrapper for memory that may outlive the guarded
/// allocator (e.g. statics). Alignment is achieved by over-allocating and
/// storing the offset to the real allocation in a header word before the
/// returned pointer, exactly like upstream.
#[derive(Clone, Copy, Debug, Default)]
pub struct RawAllocator;

#[repr(C)]
struct MemHead { offset: i32 }

unsafe impl Allocator for RawAllocator {
    fn allocate(&self, size: usize, alignment: usize, _name: &str) -> NonNull<u8> {
        assert!(alignment.is_power_of_two());
        // The header word before the returned pointer must itself be
        // aligned for MemHead even when `alignment` is 1 or 2, so the
        // effective alignment is at least align_of::<MemHead>().
        let eff_alignment = alignment.max(std::mem::align_of::<MemHead>());
        let total = size + eff_alignment + std::mem::size_of::<MemHead>();
        // SAFETY: total >= 1; the header is written inside the allocation.
        unsafe {
            let base = alloc(layout(total, 1));
            let base = NonNull::new(base)
                .unwrap_or_else(|| std::alloc::handle_alloc_error(layout(total, 1)));
            let raw = base.as_ptr() as usize;
            let used = (raw + std::mem::size_of::<MemHead>() + eff_alignment - 1)
                & !(eff_alignment - 1);
            let offset = (used - raw) as i32;
            debug_assert!(offset as usize >= std::mem::size_of::<MemHead>());
            (used as *mut MemHead).sub(1).write(MemHead { offset });
            NonNull::new_unchecked(used as *mut u8)
        }
    }
    unsafe fn deallocate(&self, ptr: NonNull<u8>, size: usize, alignment: usize) {
        // SAFETY: header word precedes ptr; total matches `allocate`.
        unsafe {
            let head = (ptr.as_ptr() as *mut MemHead).sub(1);
            let offset = (*head).offset as usize;
            let base = ptr.as_ptr().sub(offset);
            let eff_alignment = alignment.max(std::mem::align_of::<MemHead>());
            let total = size + eff_alignment + std::mem::size_of::<MemHead>();
            dealloc(base, layout(total, 1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aligned_allocations() {
        for alignment in [1usize, 8, 64, 256] {
            let p = RawAllocator.allocate(37, alignment, "test");
            assert_eq!(p.as_ptr() as usize % alignment, 0);
            // SAFETY: p came from RawAllocator with these parameters.
            unsafe { RawAllocator.deallocate(p, 37, alignment) };
            let g = GuardedAlignedAllocator::<64>::default().allocate_zero(16, 8, "test");
            assert_eq!(g.as_ptr() as usize % 64, 0);
            // SAFETY: same allocator and parameters.
            unsafe { GuardedAlignedAllocator::<64>::default().deallocate(g, 16, 8) };
        }
    }
}
