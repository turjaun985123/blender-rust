//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_grease_pencil.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Low-level grease-pencil batch-cache callbacks (draw engine hooks).
//! Omissions: GreasePencil is an id handle; callbacks are registered function pointers instead of extern globals.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_grease_pencil.h";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written-partial";

use std::sync::{Mutex, OnceLock};

pub const BKE_GREASEPENCIL_BATCH_DIRTY_ALL: i32 = 0;

pub type GreasePencilId = u64;
pub type BatchCacheDirtyTagCb = fn(GreasePencilId, i32);
pub type BatchCacheFreeCb = fn(GreasePencilId);

#[derive(Default)]
struct Callbacks {
    dirty_tag: Option<BatchCacheDirtyTagCb>,
    free: Option<BatchCacheFreeCb>,
}
fn callbacks() -> &'static Mutex<Callbacks> {
    static CB: OnceLock<Mutex<Callbacks>> = OnceLock::new();
    CB.get_or_init(|| Mutex::new(Callbacks::default()))
}
pub fn set_batch_cache_callbacks(dirty: Option<BatchCacheDirtyTagCb>, free: Option<BatchCacheFreeCb>) {
    let mut cb = callbacks().lock().unwrap();
    cb.dirty_tag = dirty; cb.free = free;
}
pub fn bke_grease_pencil_batch_cache_dirty_tag(grease_pencil: GreasePencilId, mode: i32) {
    if let Some(cb) = callbacks().lock().unwrap().dirty_tag { cb(grease_pencil, mode); }
}
pub fn bke_grease_pencil_batch_cache_free(grease_pencil: GreasePencilId) {
    if let Some(cb) = callbacks().lock().unwrap().free { cb(grease_pencil); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI32, Ordering};
    static SEEN: AtomicI32 = AtomicI32::new(-1);
    fn dirty(_id: GreasePencilId, mode: i32) { SEEN.store(mode, Ordering::SeqCst); }
    #[test]
    fn callback_dispatch() {
        set_batch_cache_callbacks(Some(dirty), None);
        bke_grease_pencil_batch_cache_dirty_tag(1, BKE_GREASEPENCIL_BATCH_DIRTY_ALL);
        assert_eq!(SEEN.load(Ordering::SeqCst), 0);
        set_batch_cache_callbacks(None, None);
    }
}
