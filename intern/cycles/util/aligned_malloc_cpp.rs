//! Rust port of upstream Blender file `intern/cycles/util/aligned_malloc.cpp` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/aligned_malloc.cpp";
pub const ORIGINAL_LINES: u32 = 124;
pub const STATUS: &str = "written-partial: platform allocators (memalign/_aligned_malloc/VirtualAlloc2/mmap/guardedalloc) replaced by std::alloc Layout; accounting counters local";

//! Aligned and page-aligned allocation with guarded accounting.
use std::alloc::{alloc, dealloc, Layout};
use std::sync::atomic::{AtomicUsize, Ordering};
static MEM_USED: AtomicUsize = AtomicUsize::new(0);
static MEM_PEAK: AtomicUsize = AtomicUsize::new(0);
fn guarded_alloc(n: usize) {
    let used = MEM_USED.fetch_add(n, Ordering::Relaxed) + n;
    MEM_PEAK.fetch_max(used, Ordering::Relaxed);
}
fn guarded_free(n: usize) {
    let _ = MEM_USED.fetch_update(Ordering::Relaxed, Ordering::Relaxed,
                                  |u| Some(u.saturating_sub(n)));
}
pub fn guarded_mem_used() -> usize { MEM_USED.load(Ordering::Relaxed) }
fn layout(size: usize, alignment: usize) -> Option<Layout> {
    Layout::from_size_align(size.max(1), alignment.max(1)).ok()
}
/// memalign/_aligned_malloc/posix_memalign/MEM_new_uninitialized_aligned
/// upstream, chosen per platform; all return null on failure.
pub fn util_aligned_malloc(size: usize, alignment: i32) -> *mut u8 {
    let mem = match layout(size, alignment as usize) {
        // SAFETY: valid non-zero layout.
        Some(l) => unsafe { alloc(l) },
        None => std::ptr::null_mut(),
    };
    if !mem.is_null() { guarded_alloc(size); }
    mem
}
/// # Safety: ptr from util_aligned_malloc(size, alignment).
pub unsafe fn util_aligned_free(ptr: *mut u8, size: usize, alignment: i32) {
    if ptr.is_null() { return; }
    guarded_free(size);
    if let Some(l) = layout(size, alignment as usize) {
        // SAFETY: caller contract.
        unsafe { dealloc(ptr, l) }
    }
}
pub const PAGE_SIZE: usize = 4096;
/// mmap/VirtualAlloc upstream: whole pages, read-write. Large-page
/// alignment attempt on Windows has no std equivalent.
pub fn util_page_aligned_malloc(size: usize) -> *mut u8 {
    let rounded = size.div_ceil(PAGE_SIZE) * PAGE_SIZE;
    let mem = match layout(rounded, PAGE_SIZE) {
        // SAFETY: valid non-zero layout.
        Some(l) => unsafe { alloc(l) },
        None => std::ptr::null_mut(),
    };
    if !mem.is_null() { guarded_alloc(size); }
    mem
}
/// # Safety: ptr from util_page_aligned_malloc(size).
pub unsafe fn util_page_aligned_free(ptr: *mut u8, size: usize) {
    if ptr.is_null() { return; }
    guarded_free(size);
    let rounded = size.div_ceil(PAGE_SIZE) * PAGE_SIZE;
    if let Some(l) = layout(rounded, PAGE_SIZE) {
        // SAFETY: caller contract.
        unsafe { dealloc(ptr, l) }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn aligned_and_page() {
        let p = util_aligned_malloc(64, 32);
        assert_eq!(p as usize % 32, 0);
        unsafe { util_aligned_free(p, 64, 32) };
        let q = util_page_aligned_malloc(100);
        assert_eq!(q as usize % PAGE_SIZE, 0);
        unsafe { util_page_aligned_free(q, 100) };
    }
}
