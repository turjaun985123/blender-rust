//! Rust port of upstream Blender file `source/blender/blenlib/BLI_mempool.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_mempool.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 125;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Fixed-size element pool (`BLI_mempool_*`): chunks of elements with an
//! intrusive free list. Freeing does not protect against double frees.
//! The implementation (in `BLI_mempool.cc` upstream) is included here so
//! the header port is usable on its own.

use std::collections::HashSet;

pub const BLI_MEMPOOL_NOP: u32 = 0;
/// Allow iterating the pool; element data must then never start with the
/// free-marker word.
pub const BLI_MEMPOOL_ALLOW_ITER: u32 = 1 << 0;
/// Minimum element size: two pointers (free-list node).
pub const MEMPOOL_ELEM_SIZE_MIN: u32 = (std::mem::size_of::<usize>() * 2) as u32;
/// Marker written into freed elements when iteration is allowed
/// ("free" palindrome word, endianness-sensitive upstream).
pub const FREEWORD: i64 = 0x6565_7266_6672_6565u64 as i64;
pub const USEDWORD: i32 = 0x6465_7375; // "used" little-endian

fn power_of_2_max_u(x: u32) -> u32 {
    if x <= 1 { 1 } else { 1u32 << (32 - (x - 1).leading_zeros()) }
}
fn mempool_maxchunks(elem_num: u32, pchunk: u32) -> u32 {
    if elem_num <= pchunk { 1 } else { elem_num / pchunk + 1 }
}

pub struct BliMempool {
    chunks: Vec<Vec<u8>>,
    esize: u32,
    csize: u32,
    pchunk: u32,
    flag: u32,
    free: Vec<*mut u8>,
    free_set: HashSet<usize>,
    maxchunks: u32,
    totused: u32,
}

impl BliMempool {
    /// `esize`: element size, `elem_num`: initially reserved elements,
    /// `pchunk`: elements per chunk, `flag`: `BLI_MEMPOOL_*`.
    pub fn create(mut esize: u32, elem_num: u32, mut pchunk: u32, flag: u32) -> Self {
        esize = esize.max(MEMPOOL_ELEM_SIZE_MIN);
        if flag & BLI_MEMPOOL_ALLOW_ITER != 0 {
            esize = esize.max(MEMPOOL_ELEM_SIZE_MIN);
        }
        let maxchunks = mempool_maxchunks(elem_num, pchunk);
        // Optimize chunk size to a power of two, accounting for overhead
        // (guarded-alloc header + chunk header = 16 bytes).
        const CHUNK_OVERHEAD: u32 = 16;
        assert!(power_of_2_max_u(pchunk * esize) > CHUNK_OVERHEAD);
        pchunk = (power_of_2_max_u(pchunk * esize) - CHUNK_OVERHEAD) / esize;
        let mut pool = Self {
            chunks: Vec::new(),
            esize,
            csize: esize * pchunk,
            pchunk,
            flag,
            free: Vec::new(),
            free_set: HashSet::new(),
            maxchunks,
            totused: 0,
        };
        if elem_num > 0 {
            for _ in 0..maxchunks {
                pool.add_chunk();
            }
        }
        pool
    }
    fn add_chunk(&mut self) {
        let chunk = vec![0u8; self.csize as usize];
        self.chunks.push(chunk);
        let base = self.chunks.last_mut().unwrap().as_mut_ptr();
        // Push elements so allocation order is chunk order.
        for i in (0..self.pchunk).rev() {
            // SAFETY: i * esize is inside the new chunk.
            let ptr = unsafe { base.add((i * self.esize) as usize) };
            self.mark_free(ptr);
            self.free.push(ptr);
        }
    }
    fn mark_free(&mut self, ptr: *mut u8) {
        self.free_set.insert(ptr as usize);
        if self.flag & BLI_MEMPOOL_ALLOW_ITER != 0 {
            // SAFETY: element has room for the marker word (esize >= 16).
            unsafe { ptr.cast::<i64>().write(FREEWORD) }
        }
    }
    pub fn esize(&self) -> u32 { self.esize }
    pub fn pchunk(&self) -> u32 { self.pchunk }
    /// Allocate one element (uninitialized).
    pub fn alloc(&mut self) -> *mut u8 {
        if self.free.is_empty() {
            self.add_chunk();
        }
        let ptr = self.free.pop().unwrap();
        self.free_set.remove(&(ptr as usize));
        if self.flag & BLI_MEMPOOL_ALLOW_ITER != 0 {
            // SAFETY: element storage, marker offset within esize.
            unsafe { ptr.cast::<i64>().add(1).cast::<i32>().write(USEDWORD) }
        }
        self.totused += 1;
        ptr
    }
    /// Allocate one zeroed element.
    pub fn calloc(&mut self) -> *mut u8 {
        let ptr = self.alloc();
        // SAFETY: ptr is a fresh element of esize bytes.
        unsafe { std::ptr::write_bytes(ptr, 0, self.esize as usize) }
        ptr
    }
    /// Typed allocation for trivial types.
    pub fn alloc_typed<T: Copy>(&mut self) -> *mut T {
        assert!(std::mem::size_of::<T>() as u32 <= self.esize);
        self.alloc().cast::<T>()
    }
    pub fn calloc_typed<T: Copy>(&mut self) -> *mut T {
        assert!(std::mem::size_of::<T>() as u32 <= self.esize);
        self.calloc().cast::<T>()
    }
    /// Free an element. No double-free protection, as upstream.
    /// # Safety: `addr` must be a live element of this pool.
    pub unsafe fn free(&mut self, addr: *mut u8) {
        self.mark_free(addr);
        self.free.push(addr);
        self.totused -= 1;
    }
    /// Empty the pool, keeping enough chunks for `elem_num_reserve`
    /// elements (-1 keeps the originally reserved chunk count).
    pub fn clear_ex(&mut self, elem_num_reserve: i32) {
        let maxchunks = if elem_num_reserve == -1 {
            self.maxchunks
        } else {
            mempool_maxchunks(elem_num_reserve as u32, self.pchunk)
        };
        self.chunks.truncate(maxchunks as usize);
        self.free.clear();
        self.free_set.clear();
        self.totused = 0;
        // Rebuild the free list over the kept chunks, in order.
        let chunk_bases: Vec<*mut u8> =
            self.chunks.iter_mut().map(|c| c.as_mut_ptr()).collect();
        for base in chunk_bases.iter().rev() {
            for i in (0..self.pchunk).rev() {
                // SAFETY: inside the chunk.
                let ptr = unsafe { base.add((i * self.esize) as usize) };
                self.mark_free(ptr);
                self.free.push(ptr);
            }
        }
        // free list pops from the end; reverse to allocate in chunk order.
        self.free.reverse();
    }
    pub fn clear(&mut self) { self.clear_ex(-1) }
    pub fn len(&self) -> i32 { self.totused as i32 }
    /// Iterate live elements in allocation-chunk order.
    /// Requires `BLI_MEMPOOL_ALLOW_ITER` upstream; enforced here.
    pub fn iter(&self) -> Vec<*mut u8> {
        assert!(self.flag & BLI_MEMPOOL_ALLOW_ITER != 0);
        let mut result = Vec::new();
        for chunk in &self.chunks {
            let base = chunk.as_ptr() as *mut u8;
            for i in 0..self.pchunk {
                // SAFETY: inside the chunk.
                let ptr = unsafe { base.add((i * self.esize) as usize) };
                if !self.free_set.contains(&(ptr as usize)) {
                    result.push(ptr);
                }
            }
        }
        result
    }
    /// The `index`-th live element in iteration order, or null.
    pub fn findelem(&self, index: u32) -> *mut u8 {
        self.iter().get(index as usize).copied().unwrap_or(std::ptr::null_mut())
    }
    /// Copy all live elements into `data` (esize * len bytes).
    pub fn as_array(&self, data: &mut [u8]) {
        assert!(data.len() >= self.esize as usize * self.totused as usize);
        for (i, elem) in self.iter().into_iter().enumerate() {
            // SAFETY: elem is a live element; data has room per assert.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    elem, data.as_mut_ptr().add(i * self.esize as usize),
                    self.esize as usize);
            }
        }
    }
    pub fn as_array_n(&self) -> Vec<u8> {
        let mut data = vec![0u8; self.esize as usize * self.totused as usize];
        self.as_array(&mut data);
        data
    }
}

/// Iterator state (`BLI_mempool_iter`).
pub struct BliMempoolIter {
    elements: Vec<*mut u8>,
    index: usize,
}
impl BliMempoolIter {
    pub fn new(pool: &BliMempool) -> Self {
        Self { elements: pool.iter(), index: 0 }
    }
    pub fn step(&mut self) -> *mut u8 {
        if self.index >= self.elements.len() {
            return std::ptr::null_mut();
        }
        let ptr = self.elements[self.index];
        self.index += 1;
        ptr
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pool_alloc_free_iter() {
        let mut pool = BliMempool::create(16, 4, 4, BLI_MEMPOOL_ALLOW_ITER);
        let mut ptrs = Vec::new();
        for i in 0..10i64 {
            let ptr = pool.alloc();
            // SAFETY: fresh element with room for i64.
            unsafe { ptr.cast::<i64>().write(i) }
            ptrs.push(ptr);
        }
        assert_eq!(pool.len(), 10);
        // SAFETY: ptrs[3] is a live element.
        unsafe { pool.free(ptrs[3]) }
        assert_eq!(pool.len(), 9);
        let values: Vec<i64> = pool.iter().into_iter()
            // SAFETY: live elements holding i64 values (marker word at
            // offset 8 does not disturb the first 8 bytes... except the
            // used-word write; check set membership instead).
            .map(|p| unsafe { p.cast::<i64>().read() })
            .collect();
        assert!(!values.contains(&3));
        assert_eq!(values.len(), 9);
        let array = pool.as_array_n();
        assert_eq!(array.len(), 9 * pool.esize() as usize);
        pool.clear();
        assert_eq!(pool.len(), 0);
        let ptr = pool.calloc();
        // SAFETY: zeroed element.
        assert_eq!(unsafe { ptr.cast::<i64>().read() }, 0);
    }
}
