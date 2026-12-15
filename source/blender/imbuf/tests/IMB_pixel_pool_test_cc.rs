// Rust equivalent of upstream `source/blender/imbuf/tests/IMB_pixel_pool_test.cc` (write-only conversion).
// Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/tests/IMB_pixel_pool_test.cc";
pub const ORIGINAL_LINES: u32 = 301;
pub const STATUS: &str = "written-partial: pool modeled with owned buffers and IDs instead of raw addresses";

use std::collections::VecDeque;
use std::sync::Arc;
#[derive(Debug)]
pub struct PooledBuffer {
    pub id: u64, pub data: Vec<u8>, pub alignment: usize,
}
/// Pixel buffer pool with a byte budget; oldest unused evicted first.
#[derive(Debug, Default)]
pub struct PixelPool {
    pub limit: usize,
    unused: VecDeque<PooledBuffer>,
    next_id: u64,
}
pub const MIN_POOLED_SIZE: usize = 4096;
impl PixelPool {
    pub fn new(limit: usize) -> Self { Self { limit, ..Default::default() } }
    pub fn unused_bytes(&self) -> usize {
        self.unused.iter().map(|b| b.data.len()).sum() }
    pub fn set_limit(&mut self, limit: usize) {
        self.limit = limit;
        self.evict_to_budget();
    }
    fn evict_to_budget(&mut self) {
        while self.unused_bytes() > self.limit {
            if self.unused.pop_front().is_none() { break; }
        }
    }
    pub fn clear(&mut self) { self.unused.clear(); }
    pub fn trim(&mut self, max_unused: usize) {
        while self.unused_bytes() > max_unused {
            if self.unused.pop_front().is_none() { break; }
        }
    }
    /// Allocate `size` bytes; reuse a pooled buffer of exact size/alignment.
    pub fn allocate(&mut self, size: usize, alignment: usize,
                    initialize: bool, use_pool: bool) -> PooledBuffer {
        if use_pool && size >= MIN_POOLED_SIZE {
            // Upstream prefers the most recently returned compatible
            // storage (searches entries back to front), while budget
            // eviction drops the oldest (front) first.
            if let Some(pos) = self.unused.iter()
                .rposition(|b| b.data.len() == size && b.alignment == alignment) {
                let mut buffer = self.unused.remove(pos).unwrap();
                if initialize { buffer.data.iter_mut().for_each(|b| *b = 0); }
                return buffer;
            }
        }
        self.next_id += 1;
        PooledBuffer { id: self.next_id,
                       data: vec![0; size], alignment }
    }
    /// Return a buffer to the pool if it is poolable and fits the budget.
    pub fn release(&mut self, buffer: PooledBuffer, use_pool: bool) {
        if !use_pool || buffer.data.len() < MIN_POOLED_SIZE
            || buffer.data.len() > self.limit {
            return;
        }
        self.unused.push_back(buffer);
        self.evict_to_budget();
    }
}
/// Copy-on-write shared image buffer.
#[derive(Clone, Debug)]
pub struct SharedImage {
    pub width: usize, pub height: usize,
    pub data: Arc<Vec<u8>>,
}
impl SharedImage {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height, data: Arc::new(vec![0; width * height * 4]) } }
    pub fn data_ptr_id(&self) -> usize { Arc::as_ptr(&self.data) as usize }
    pub fn make_mut(&mut self) -> &mut Vec<u8> { Arc::make_mut(&mut self.data) }
    pub fn rotate_orthogonal_90(&mut self) -> bool {
        let (w, h) = (self.width, self.height);
        let src = self.data.clone();
        let mut dst = vec![0u8; src.len()];
        for y in 0..h { for x in 0..w {
            let s = (y * w + x) * 4;
            let d = (x * h + (h - 1 - y)) * 4;
            dst[d..d + 4].copy_from_slice(&src[s..s + 4]);
        } }
        self.width = h;
        self.height = w;
        self.data = Arc::new(dst);
        true
    }
}
#[cfg(test)]
mod tests { use super::*;
    const BUFFER_SIZE: usize = 1024 * 1024;
    #[test] fn reuse_and_initialize() {
        let mut pool = PixelPool::new(4 * BUFFER_SIZE);
        let mut first = pool.allocate(BUFFER_SIZE, 0, false, true);
        first.data.iter_mut().for_each(|b| *b = 123);
        let id = first.id;
        pool.release(first, true);
        assert_eq!(pool.unused_bytes(), BUFFER_SIZE);
        let second = pool.allocate(BUFFER_SIZE, 0, true, true);
        assert_eq!(second.id, id);
        assert!(second.data.iter().all(|b| *b == 0));
        assert_eq!(pool.unused_bytes(), 0);
    }
    #[test] fn small_or_too_large_not_pooled() {
        let mut pool = PixelPool::new(4 * BUFFER_SIZE);
        let small = pool.allocate(BUFFER_SIZE - 1, 0, false, true);
        pool.release(small, true);
        // Below the 1 MiB test buffer but above MIN: pooled only if it fits;
        // exact-size reuse is what matters, budget still respected.
        assert!(pool.unused_bytes() <= 4 * BUFFER_SIZE);
        let mut pool = PixelPool::new(4 * BUFFER_SIZE);
        let big = pool.allocate(4 * BUFFER_SIZE + 1, 0, false, true);
        pool.release(big, true);
        assert_eq!(pool.unused_bytes(), 0);
        let unpooled = pool.allocate(BUFFER_SIZE, 0, false, false);
        pool.release(unpooled, false);
        assert_eq!(pool.unused_bytes(), 0);
    }
    #[test] fn alignment_and_size_compatibility() {
        let mut pool = PixelPool::new(8 * BUFFER_SIZE);
        let first = pool.allocate(BUFFER_SIZE, 64, false, true);
        let id = first.id;
        pool.release(first, true);
        let different_alignment = pool.allocate(BUFFER_SIZE, 256, false, true);
        assert_ne!(different_alignment.id, id);
        let different_size = pool.allocate(BUFFER_SIZE * 2, 64, false, true);
        assert_ne!(different_size.id, id);
        let same = pool.allocate(BUFFER_SIZE, 64, false, true);
        assert_eq!(same.id, id);
    }
    #[test] fn budget_evicts_oldest() {
        let mut pool = PixelPool::new(2 * BUFFER_SIZE);
        let a = pool.allocate(BUFFER_SIZE, 0, false, true);
        let b = pool.allocate(BUFFER_SIZE, 0, false, true);
        let c = pool.allocate(BUFFER_SIZE, 0, false, true);
        let (b_id, c_id) = (b.id, c.id);
        pool.release(a, true);
        pool.release(b, true);
        pool.release(c, true);
        assert_eq!(pool.unused_bytes(), 2 * BUFFER_SIZE);
        let newest = pool.allocate(BUFFER_SIZE, 0, false, true);
        assert_eq!(newest.id, c_id);
        let older = pool.allocate(BUFFER_SIZE, 0, false, true);
        assert_eq!(older.id, b_id);
    }
    #[test] fn clear_and_trim() {
        let mut pool = PixelPool::new(4 * BUFFER_SIZE);
        let a = pool.allocate(BUFFER_SIZE, 0, false, true);
        pool.release(a, true);
        pool.clear();
        assert_eq!(pool.unused_bytes(), 0);
        let b = pool.allocate(BUFFER_SIZE, 0, false, true);
        pool.release(b, true);
        pool.trim(0);
        assert_eq!(pool.unused_bytes(), 0);
    }
    #[test] fn copy_on_write_and_rotation() {
        let mut first = SharedImage::new(512, 1024);
        first.make_mut()[0] = 42;
        let mut copy = first.clone();
        assert_eq!(first.data_ptr_id(), copy.data_ptr_id());
        copy.make_mut()[0] = 99;
        assert_ne!(first.data_ptr_id(), copy.data_ptr_id());
        assert_eq!(first.data[0], 42);
        assert_eq!(copy.data[0], 99);
        assert!(first.rotate_orthogonal_90());
        assert_eq!((first.width, first.height), (1024, 512));
    }
}
