//! Rust port of upstream Blender file `intern/cycles/util/aligned_malloc.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/aligned_malloc.h";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written-partial: raw-pointer allocation API expressed with std::alloc Layout; page-aligned pair declared in the .cpp port";

//! Aligned allocation declarations and constants.
use std::alloc::{alloc, dealloc, Layout};
pub const MIN_ALIGNMENT_CPU_DATA_TYPES: usize = 16;
pub const MIN_ALIGNMENT_DEVICE_MEMORY: usize = 32;
fn layout(size: usize, alignment: usize) -> Option<Layout> {
    Layout::from_size_align(size.max(1), alignment.max(1)).ok()
}
/// Allocate `size` bytes aligned to `alignment` (power of two).
/// Returns null on failure, mirroring the C API. Caller frees with
/// `util_aligned_free` using the same size/alignment pair; the upstream
/// free takes only size because the platform allocator remembers alignment.
pub fn util_aligned_malloc(size: usize, alignment: i32) -> *mut u8 {
    match layout(size, alignment as usize) {
        // SAFETY: layout is valid and non-zero sized.
        Some(l) => unsafe { alloc(l) },
        None => std::ptr::null_mut(),
    }
}
/// # Safety: `ptr` must come from `util_aligned_malloc(size, alignment)`.
pub unsafe fn util_aligned_free(ptr: *mut u8, size: usize, alignment: i32) {
    if ptr.is_null() { return; }
    if let Some(l) = layout(size, alignment as usize) {
        // SAFETY: caller contract above.
        unsafe { dealloc(ptr, l) }
    }
}
/// Box a value in memory aligned for its type (util_aligned_new analogue;
/// Rust types already carry their alignment, so this is a plain Box).
pub fn util_aligned_new<T>(value: T) -> Box<T> { Box::new(value) }
pub fn util_aligned_delete<T>(value: Box<T>) { drop(value); }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn alignment() {
        for align in [16, 32] {
            let p = util_aligned_malloc(4, align);
            assert!(!p.is_null());
            assert_eq!(p as usize % align as usize, 0);
            unsafe { util_aligned_free(p, 4, align) };
        }
    }
}
