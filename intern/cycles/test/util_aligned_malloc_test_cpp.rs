//! Rust port of upstream Blender file `intern/cycles/test/util_aligned_malloc_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_aligned_malloc_test.cpp";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written-partial: allocation via std::alloc Layout instead of platform aligned malloc";

//! Aligned allocation alignment checks.
use std::alloc::{alloc, dealloc, Layout};
pub fn util_aligned_malloc(size: usize, alignment: usize) -> *mut u8 {
    let layout = Layout::from_size_align(size.max(1), alignment).unwrap();
    // SAFETY: valid layout.
    unsafe { alloc(layout) }
}
/// # Safety: ptr from util_aligned_malloc(size, alignment).
pub unsafe fn util_aligned_free(ptr: *mut u8, size: usize, alignment: usize) {
    let layout = Layout::from_size_align(size.max(1), alignment).unwrap();
    // SAFETY: caller contract.
    unsafe { dealloc(ptr, layout) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn aligned_malloc_16() {
        let p = util_aligned_malloc(4, 16);
        assert_eq!(p as usize % 16, 0);
        unsafe { util_aligned_free(p, 4, 16) };
    }
    #[test] fn aligned_malloc_32() {
        // Upstream skips this on Apple (16-byte support only there).
        let p = util_aligned_malloc(4, 32);
        assert_eq!(p as usize % 32, 0);
        unsafe { util_aligned_free(p, 4, 32) };
    }
}
