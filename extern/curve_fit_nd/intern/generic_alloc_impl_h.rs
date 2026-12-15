//! Rust mirror of `extern/curve_fit_nd/intern/generic_alloc_impl.h`.
//! Upstream: Curve-Fit-nD, BSD-3-Clause, Copyright (c) 2016 Blender
//! Foundation. C macro template (`TPOOL_IMPL_PREFIX`/`TPOOL_ALLOC_TYPE`/
//! `TPOOL_STRUCT`) generating a chunked pool allocator; in Rust this is
//! one generic [`ElemPool<T>`]. Elements live in 64 KiB chunks
//! (`TPOOL_CHUNK_SIZE`), freed elements go on a free list and are reused
//! before new chunk space; `pool_clear` keeps only the newest chunk.
//! Handles are indices into the pool (no raw pointers / no unsafe).
pub const ORIGINAL_PATH: &str = "extern/curve_fit_nd/intern/generic_alloc_impl.h";
pub const ORIGINAL_LINES: u32 = 221;
pub const STATUS: &str = "written";
pub const TPOOL_CHUNK_SIZE: usize = 1 << 16; // 64 KiB

/// Elements per chunk for a type of `elem_size` bytes, mirroring
/// `_TPOOL_CHUNK_DEFAULT_NUM` (chunk header approximated by two words).
pub const fn chunk_default_num(elem_size: usize) -> usize {
    let usable = TPOOL_CHUNK_SIZE - 2 * core::mem::size_of::<usize>();
    if elem_size == 0 { usable } else { usable / elem_size }
}
struct TPoolChunk<T> { elems: Vec<Option<T>>, used: usize }
impl<T> TPoolChunk<T> {
    fn new(capacity: usize) -> Self {
        Self { elems: (0..capacity).map(|_| None).collect(), used: 0 } }
}
/// Free-list entry (C: `TPoolChunkElemFree` intrusive next pointer).
#[derive(Debug, Clone, Copy)]
struct TPoolChunkElemFree { chunk: usize, index: usize }

/// Pool struct (C: `TPOOL_STRUCT` with `chunk` + `free` fields).
pub struct ElemPool<T> {
    chunks: Vec<TPoolChunk<T>>,
    free: Vec<TPoolChunkElemFree>,
    chunk_capacity: usize,
    live: usize,
}
/// Stable element handle: (chunk, index).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PoolHandle { pub chunk: usize, pub index: usize }

impl<T> ElemPool<T> {
    /// `pool_create(pool, tot_reserve)`: reserve chunk sized to the
    /// request when > 1, else the default 64 KiB chunk.
    pub fn pool_create(tot_reserve: u32) -> Self {
        let default = chunk_default_num(core::mem::size_of::<T>()).max(1);
        let capacity = if tot_reserve > 1 { tot_reserve as usize } else { default };
        Self { chunks: vec![TPoolChunk::new(capacity)], free: Vec::new(),
               chunk_capacity: default, live: 0 }
    }
    fn pool_alloc_chunk(&mut self, tot_elems: usize) -> usize {
        self.chunks.push(TPoolChunk::new(tot_elems.max(1)));
        self.chunks.len() - 1
    }
    /// `pool_elem_alloc`: reuse free list, else bump-allocate, growing
    /// by a fresh chunk when the current one is exhausted.
    pub fn pool_elem_alloc(&mut self, value: T) -> PoolHandle {
        if let Some(slot) = self.free.pop() {
            self.chunks[slot.chunk].elems[slot.index] = Some(value);
            self.live += 1;
            return PoolHandle { chunk: slot.chunk, index: slot.index };
        }
        let mut ci = self.chunks.len() - 1;
        if self.chunks[ci].used >= self.chunks[ci].elems.len() {
            ci = self.pool_alloc_chunk(self.chunk_capacity);
        }
        let chunk = &mut self.chunks[ci];
        let index = chunk.used;
        chunk.used += 1;
        chunk.elems[index] = Some(value);
        self.live += 1;
        PoolHandle { chunk: ci, index }
    }
    /// `pool_elem_calloc`: zero/default-initialized element.
    pub fn pool_elem_calloc(&mut self) -> PoolHandle where T: Default {
        self.pool_elem_alloc(T::default()) }
    /// `pool_elem_free`: return element to the free list.
    pub fn pool_elem_free(&mut self, handle: PoolHandle) -> Option<T> {
        let taken = self.chunks.get_mut(handle.chunk)?
            .elems.get_mut(handle.index)?.take()?;
        self.free.push(TPoolChunkElemFree { chunk: handle.chunk, index: handle.index });
        self.live -= 1;
        Some(taken)
    }
    pub fn get(&self, handle: PoolHandle) -> Option<&T> {
        self.chunks.get(handle.chunk)?.elems.get(handle.index)?.as_ref() }
    pub fn get_mut(&mut self, handle: PoolHandle) -> Option<&mut T> {
        self.chunks.get_mut(handle.chunk)?.elems.get_mut(handle.index)?.as_mut() }
    /// `pool_clear`: drop all elements and all but the newest chunk,
    /// resetting its bump pointer (C keeps the last chunk allocated).
    pub fn pool_clear(&mut self) {
        if let Some(last) = self.chunks.pop() {
            let cap = last.elems.len();
            self.chunks.clear();
            self.chunks.push(TPoolChunk::new(cap));
        } else {
            self.chunks.push(TPoolChunk::new(self.chunk_capacity));
        }
        self.free.clear();
        self.live = 0;
    }
    /// `pool_destroy`: release everything.
    pub fn pool_destroy(&mut self) {
        self.chunks.clear(); self.free.clear(); self.live = 0; }
    pub fn live_count(&self) -> usize { self.live }
    pub fn chunk_count(&self) -> usize { self.chunks.len() }
    pub fn free_count(&self) -> usize { self.free.len() }
}
impl<T: Default> Default for ElemPool<T> {
    fn default() -> Self { Self::pool_create(0) } }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn alloc_free_reuse_clear() {
        let mut pool: ElemPool<i32> = ElemPool::pool_create(2);
        let a = pool.pool_elem_alloc(10);
        let b = pool.pool_elem_calloc();
        assert_eq!(pool.get(a), Some(&10)); assert_eq!(pool.get(b), Some(&0));
        assert_eq!(pool.pool_elem_free(a), Some(10));
        let c = pool.pool_elem_alloc(30);
        assert_eq!(c, a, "free list slot reused first");
        assert_eq!(pool.live_count(), 2);
        pool.pool_clear();
        assert_eq!(pool.live_count(), 0); assert_eq!(pool.chunk_count(), 1);
        pool.pool_destroy(); assert_eq!(pool.chunk_count(), 0); }
    #[test] fn grows_chunks() {
        let mut pool: ElemPool<u8> = ElemPool::pool_create(2);
        for i in 0..5 { pool.pool_elem_alloc(i); }
        assert!(pool.chunk_count() >= 2); assert_eq!(pool.live_count(), 5); } }
