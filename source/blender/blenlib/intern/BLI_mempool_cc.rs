//! Rust port of `source/blender/blenlib/intern/BLI_mempool.cc` (7d892b4e).
//! `BLI_mempool`: chunked pool allocator for many same-sized elements with
//! a free list, optional iteration over live elements
//! (`BLI_MEMPOOL_ALLOW_ITER`). Typed Rust version: elements are `T`, handles
//! are indices (upstream returns raw pointers); chunks of `pchunk` elements
//! are allocated on demand and freed slots are reused LIFO like upstream.
//! Omitted: raw-pointer ABI, ASAN poisoning, debug memset mode
//! (`BLI_mempool_set_memory_debug` is a no-op), thread-safe parallel
//! iterator (`mempool_iter_threadsafe_*`).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_mempool.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 856;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// `BLI_MEMPOOL_NOP`.
pub const BLI_MEMPOOL_NOP: u32 = 0;
/// `BLI_MEMPOOL_ALLOW_ITER`.
pub const BLI_MEMPOOL_ALLOW_ITER: u32 = 1 << 0;

/// Handle to a pool element (upstream: `void *` from `BLI_mempool_alloc`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MempoolHandle(pub usize);

enum Slot<T> {
    Free,
    Occupied(T),
}

/// `blender::BLI_mempool` (typed).
pub struct Mempool<T> {
    chunks: Vec<Vec<Slot<T>>>,
    pchunk: usize,
    free_list: Vec<usize>,
    len: usize,
    flag: u32,
    /// Reserved element count hint from creation (`elem_num`).
    elem_num_reserve: usize,
}

impl<T> Mempool<T> {
    /// `BLI_mempool_create(esize, elem_num, pchunk, flag)` — `esize` is
    /// `size_of::<T>()` here.
    pub fn create(elem_num: usize, pchunk: usize, flag: u32) -> Self {
        assert!(pchunk > 0);
        let mut pool = Self {
            chunks: Vec::new(), pchunk, free_list: Vec::new(),
            len: 0, flag, elem_num_reserve: elem_num,
        };
        // Upstream pre-allocates chunks for elem_num elements.
        let chunks_needed = elem_num.div_ceil(pchunk);
        for _ in 0..chunks_needed { pool.add_chunk(); }
        pool
    }
    fn add_chunk(&mut self) {
        let base = self.chunks.len() * self.pchunk;
        // Push in reverse so the free list hands out ascending indices.
        for i in (0..self.pchunk).rev() {
            self.free_list.push(base + i);
        }
        self.chunks.push((0..self.pchunk).map(|_| Slot::Free).collect());
    }
    fn slot_mut(&mut self, index: usize) -> &mut Slot<T> {
        &mut self.chunks[index / self.pchunk][index % self.pchunk]
    }
    fn slot(&self, index: usize) -> &Slot<T> {
        &self.chunks[index / self.pchunk][index % self.pchunk]
    }
    /// `BLI_mempool_alloc`: claim a slot, initialised with `value`.
    pub fn alloc(&mut self, value: T) -> MempoolHandle {
        if self.free_list.is_empty() { self.add_chunk(); }
        let index = self.free_list.pop().expect("chunk added");
        *self.slot_mut(index) = Slot::Occupied(value);
        self.len += 1;
        MempoolHandle(index)
    }
    /// `BLI_mempool_calloc`: zero/default-initialised element.
    pub fn calloc(&mut self) -> MempoolHandle where T: Default {
        self.alloc(T::default())
    }
    /// `BLI_mempool_free`: return element to the free list; yields the value
    /// (upstream just recycles the memory).
    pub fn free(&mut self, handle: MempoolHandle) -> Option<T> {
        match std::mem::replace(self.slot_mut(handle.0), Slot::Free) {
            Slot::Occupied(value) => {
                self.free_list.push(handle.0);
                self.len -= 1;
                Some(value)
            }
            Slot::Free => None,
        }
    }
    pub fn get(&self, handle: MempoolHandle) -> Option<&T> {
        match self.slot(handle.0) {
            Slot::Occupied(v) => Some(v),
            Slot::Free => None,
        }
    }
    pub fn get_mut(&mut self, handle: MempoolHandle) -> Option<&mut T> {
        match self.slot_mut(handle.0) {
            Slot::Occupied(v) => Some(v),
            Slot::Free => None,
        }
    }
    /// `BLI_mempool_len`.
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    pub fn capacity(&self) -> usize { self.chunks.len() * self.pchunk }
    pub fn flag(&self) -> u32 { self.flag }
    pub fn elem_num_reserve(&self) -> usize { self.elem_num_reserve }
    /// `BLI_mempool_findelem`: element by ordinal among live elements
    /// (requires `BLI_MEMPOOL_ALLOW_ITER` upstream).
    pub fn findelem(&self, index: usize) -> Option<MempoolHandle> {
        self.iter_handles().nth(index)
    }
    /// `BLI_mempool_iternew`/`BLI_mempool_iterstep`: iterate live handles.
    pub fn iter_handles(&self) -> impl Iterator<Item = MempoolHandle> + '_ {
        let pchunk = self.pchunk;
        self.chunks.iter().enumerate().flat_map(move |(c, chunk)| {
            chunk.iter().enumerate().filter_map(move |(i, slot)| {
                matches!(slot, Slot::Occupied(_)).then_some(MempoolHandle(c * pchunk + i))
            })
        })
    }
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.chunks.iter().flat_map(|chunk| {
            chunk.iter().filter_map(|slot| match slot {
                Slot::Occupied(v) => Some(v),
                Slot::Free => None,
            })
        })
    }
    /// `BLI_mempool_as_array` / `BLI_mempool_as_arrayN`: copy live elements
    /// into a contiguous array (cloned here).
    pub fn as_array(&self, data: &mut [T]) where T: Clone {
        assert!(data.len() >= self.len);
        for (dst, src) in data.iter_mut().zip(self.iter()) {
            *dst = src.clone();
        }
    }
    pub fn as_array_n(&self) -> Vec<T> where T: Clone {
        self.iter().cloned().collect()
    }
    /// `BLI_mempool_clear` / `BLI_mempool_clear_ex`: drop all elements,
    /// optionally reserving capacity for `elem_num_reserve` elements.
    pub fn clear(&mut self) { self.clear_ex(0); }
    pub fn clear_ex(&mut self, elem_num_reserve: usize) {
        let chunks_keep = elem_num_reserve.div_ceil(self.pchunk);
        self.chunks.truncate(chunks_keep);
        for chunk in &mut self.chunks {
            for slot in chunk.iter_mut() { *slot = Slot::Free; }
        }
        self.free_list.clear();
        for c in (0..self.chunks.len()).rev() {
            for i in (0..self.pchunk).rev() {
                self.free_list.push(c * self.pchunk + i);
            }
        }
        self.len = 0;
    }
    /// `BLI_mempool_destroy` is `Drop` in Rust.
    pub fn destroy(self) {}
}

/// `BLI_mempool_set_memory_debug`: no-op (debug memset omitted).
pub fn mempool_set_memory_debug() {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alloc_free_reuse() {
        let mut pool: Mempool<i32> = Mempool::create(0, 4, BLI_MEMPOOL_ALLOW_ITER);
        let a = pool.alloc(10);
        let b = pool.alloc(20);
        assert_eq!(pool.len(), 2);
        assert_eq!(pool.free(a), Some(10));
        let c = pool.alloc(30);
        assert_eq!(c, a, "freed slot reused");
        assert_eq!(pool.get(b), Some(&20));
        assert_eq!(pool.as_array_n(), vec![30, 20]);
        assert_eq!(pool.findelem(1), Some(b));
    }
    #[test]
    fn growth_and_clear() {
        let mut pool: Mempool<i32> = Mempool::create(2, 2, BLI_MEMPOOL_NOP);
        for i in 0..10 { pool.alloc(i); }
        assert_eq!(pool.len(), 10);
        assert!(pool.capacity() >= 10);
        pool.clear_ex(4);
        assert_eq!(pool.len(), 0);
        assert_eq!(pool.capacity(), 4);
        let h = pool.calloc();
        assert_eq!(pool.get(h), Some(&0));
    }
}
