//! Rust port of upstream Blender file `source/blender/blenlib/BLI_asan.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! AddressSanitizer memory poisoning hooks. Upstream they expand to the
//! ASAN runtime calls when built with ASAN, and to checked no-ops otherwise
//! (the no-op still type-checks its arguments).
//! Omission: no FFI to `__asan_poison_memory_region` /
//! `__asan_unpoison_memory_region` is wired up, so in an ASAN-instrumented
//! Rust build (`-Zsanitizer=address`) these remain no-ops rather than
//! actually poisoning. The API and the no-ASAN semantics are complete.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_asan.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 36;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// Whether this build is ASAN-instrumented, mirroring upstream `WITH_ASAN`
/// (defined when `__SANITIZE_ADDRESS__` / `__has_feature(address_sanitizer)`
/// holds, except on MSVC 2019 and below which lacks the headers).
/// Rust exposes no stable cfg for this, so it is `false` until FFI lands.
pub const WITH_ASAN: bool = false;

/// Mark `[addr, addr + size)` as freed/poisoned (`BLI_asan_poison`):
/// under ASAN any access then reports use-after-poison. No-op here;
/// arguments are still consumed/checked as in the upstream fallback macro.
///
/// # Safety
/// `addr`/`size` must describe a region the caller owns; they are not
/// dereferenced by this no-op, but a future ASAN FFI version will hand
/// them to the sanitizer runtime.
pub unsafe fn bli_asan_poison(addr: *const u8, size: usize) {
    let _ = (addr, size);
}

/// Mark `[addr, addr + size)` as usable again (`BLI_asan_unpoison`).
///
/// # Safety
/// Same contract as [`bli_asan_poison`].
pub unsafe fn bli_asan_unpoison(addr: *const u8, size: usize) {
    let _ = (addr, size);
}

/// Safe wrapper: poison a byte slice's storage.
pub fn poison_slice(data: &[u8]) {
    // SAFETY: pointer/length come from a live slice; callee does not deref.
    unsafe { bli_asan_poison(data.as_ptr(), data.len()) }
}
/// Safe wrapper: unpoison a byte slice's storage.
pub fn unpoison_slice(data: &[u8]) {
    // SAFETY: pointer/length come from a live slice; callee does not deref.
    unsafe { bli_asan_unpoison(data.as_ptr(), data.len()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_op_hooks_accept_regions() {
        let buf = [0u8; 8];
        poison_slice(&buf);
        unpoison_slice(&buf);
        // SAFETY: null/empty region, not dereferenced.
        unsafe {
            bli_asan_poison(std::ptr::null(), 0);
            bli_asan_unpoison(std::ptr::null(), 0);
        }
        assert!(!WITH_ASAN);
    }
}
