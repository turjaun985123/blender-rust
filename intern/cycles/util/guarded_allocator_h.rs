//! Rust port of upstream Blender file `intern/cycles/util/guarded_allocator.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/guarded_allocator.h";
pub const ORIGINAL_LINES: u32 = 165;
pub const STATUS: &str = "written-partial: Blender MEM_guardedalloc and MSVC container-proxy hack omitted; allocation via std::alloc with global accounting";

//! Guarded allocator: every allocation is accounted in global used/peak
//! counters (bodies in the .cpp port share these statics via this module).
use std::alloc::{alloc, dealloc, Layout};
use std::sync::atomic::{AtomicUsize, Ordering};
pub static MEM_USED: AtomicUsize = AtomicUsize::new(0);
pub static MEM_PEAK: AtomicUsize = AtomicUsize::new(0);
pub fn util_guarded_mem_alloc(n: usize) {
    let used = MEM_USED.fetch_add(n, Ordering::Relaxed) + n;
    MEM_PEAK.fetch_max(used, Ordering::Relaxed);
}
pub fn util_guarded_mem_free(n: usize) {
    // Saturating: upstream Stats would underflow on mismatched free.
    let _ = MEM_USED.fetch_update(Ordering::Relaxed, Ordering::Relaxed,
                                  |u| Some(u.saturating_sub(n)));
}
pub fn util_guarded_get_mem_used() -> usize { MEM_USED.load(Ordering::Relaxed) }
pub fn util_guarded_get_mem_peak() -> usize { MEM_PEAK.load(Ordering::Relaxed) }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuardedAllocator<T> { marker: std::marker::PhantomData<T> }
impl<T> GuardedAllocator<T> {
    pub fn new() -> Self { Self { marker: std::marker::PhantomData } }
    pub fn max_size(&self) -> usize { usize::MAX }
    /// Allocate space for `n` values (uninitialized). Null for n == 0.
    pub fn allocate(&self, n: usize) -> *mut T {
        let size = n * std::mem::size_of::<T>();
        util_guarded_mem_alloc(size);
        if n == 0 { return std::ptr::null_mut(); }
        let layout = Layout::array::<T>(n).expect("layout");
        // SAFETY: layout valid, size > 0 for sized T.
        let p = unsafe { alloc(layout) } as *mut T;
        assert!(!p.is_null(), "bad_alloc");
        p
    }
    /// # Safety: `p` from `allocate(n)` with same n, values dropped by caller.
    pub unsafe fn deallocate(&self, p: *mut T, n: usize) {
        util_guarded_mem_free(n * std::mem::size_of::<T>());
        if !p.is_null() && n > 0 {
            let layout = Layout::array::<T>(n).expect("layout");
            // SAFETY: caller contract above.
            unsafe { dealloc(p as *mut u8, layout) }
        }
    }
    pub fn rebind<U>(&self) -> GuardedAllocator<U> { GuardedAllocator::new() }
}
/// MEM_GUARDED_CALL analogue: run, converting a panic (OOM) into an error
/// string for the progress reporter instead of propagating.
pub fn mem_guarded_call<R>(f: impl FnOnce() -> R) -> Result<R, &'static str> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|_| "Out of memory")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn accounting() {
        let before = util_guarded_get_mem_used();
        let a: GuardedAllocator<u32> = GuardedAllocator::new();
        let p = a.allocate(4);
        assert!(!p.is_null());
        assert_eq!(util_guarded_get_mem_used(), before + 16);
        assert!(util_guarded_get_mem_peak() >= before + 16);
        unsafe { a.deallocate(p, 4) };
        assert_eq!(util_guarded_get_mem_used(), before);
        assert_eq!(mem_guarded_call(|| 3).unwrap(), 3);
    }
}
